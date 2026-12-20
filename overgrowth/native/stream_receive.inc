// Source/Online/online.cpp. Copyright 2022 Wolfire Games LLC.
// Modified by Overgrowth Online (crxhvrd). SPDX-License-Identifier: Apache-2.0
namespace {
struct LichDestination {
    PlayerID owner;
    uint32_t skeleton, slots_ms;
    bool local, proxy;
};
struct LichLinks {
    const CharSnapshot::BoneLink* links;
    const int* order;
    size_t count;
};
struct LichReceive {
    Online* online;
    SceneGraph* graph;
    double now;
    PeerID from;
    MovementObject* actor;
    CharSnapshot::Frame frame;

    MovementObject* find(CommonObjectID id) const {
        if (graph != Engine::Instance()->GetSceneGraph()) return nullptr;
        Object* object=graph->GetObjectFromID(online->GetObjectID(id));
        if (!object || object->GetType()!=_movement_object) return nullptr;
        auto* mo=static_cast<MovementObject*>(object);
        return mo->rigged_object() ? mo : nullptr;
    }
};
enum class LichRecordIssue : int { OtherSkeleton, Nonfinite };
struct LichReceiveOps {
    bool (*lookup)(LichReceive*, CommonObjectID, LichDestination*);
    LichLinks (*links)(LichReceive*);
    void (*issue)(LichReceive*, LichRecordIssue);
    void (*accept)(LichReceive*, const void*, bool, bool, const uint8_t*, size_t, uint64_t);
};
static_assert(sizeof(LichDestination)==16 && sizeof(LichLinks)==24 && CharSnapshot::kContentOffset==8,
              "Check snapshot.rs incoming record layout");
extern "C" {
    void lich_snapshot_copy(CharSnapshot::Frame*, const void*);
    bool lich_receive_snapshots(LichReceive*,const LichReceiveOps*,bool,PeerID,const uint8_t*,size_t);
}
}  // namespace

void Online::ReceiveSnapshots(PeerID from, const uint8_t* data, size_t size) {
    auto* graph=Engine::Instance()->GetSceneGraph();
    if (!graph || !host_started_level) return;
    LichReceive scene{this,graph,OnlineClockMs(),from,nullptr,CharSnapshot::Frame()};
    static const LichReceiveOps ops{
        [](LichReceive* ctx, CommonObjectID id, LichDestination* out) {
            auto* actor=ctx->actor=ctx->find(id);
            if (!actor) return false;
            const auto local=actor->GetID();
            *out={ctx->online->GetAvatarOwner(local),actor->rigged_object()->network_skeleton_id,
                  actor->net_slots_src_ms,ctx->online->IsLocalAvatar(local),actor->network_proxy};
            return true;
        },
        [](LichReceive* ctx) {
            const auto& rig=ctx->actor->rigged_object()->NetworkRig();
            return LichLinks{rig.links.data(),rig.order.data(),rig.Matches(rig.links.size()) ? rig.links.size() : 0};
        },
        [](LichReceive* ctx,LichRecordIssue issue) {
            if (issue==LichRecordIssue::OtherSkeleton) {
                if (ctx->online->snapshot_other_skeleton++ % 100 == 0)
                    LOGW << "Overgrowth Online: alternate skeleton for character " << ctx->actor->GetID() << std::endl;
            } else if (ctx->online->snapshot_non_finite++ % 100 == 0) {
                LOGW << "Overgrowth Online: non-finite character pose from peer " << int(ctx->from) << std::endl;
            }
        },
        [](LichReceive* ctx,const void* view,bool show,bool reconcile,const uint8_t* wire,size_t bytes,uint64_t hash) {
            auto& frame=ctx->frame;
            lich_snapshot_copy(&frame,view);
            auto* actor=ctx->actor;
            if (show) {
                actor->net_buffer.Push(frame,ctx->now);
                if (reconcile && actor->NetworkVitalsSupported()) {
                    actor->net_slots_src_ms=frame.src_ms;
                    actor->ReconcileNetworkItems(frame.vitals);
                    if (ctx->find(frame.id)!=actor) return;
                    if (!actor->enabled_) {
                        // Disabled campaign actors skip playback. Start with the
                        // owner's confirmed placement when the actor reappears.
                        actor->net_buffer.Clear();
                        actor->net_buffer.Push(frame,ctx->now);
                        actor->ApplyNetworkPose(frame);
                        actor->ApplyNetworkVitals(frame.vitals);
                        if (ctx->find(frame.id)!=actor) return;
                    }
                }
                ++ctx->online->snapshot_records_in;
                auto* rig=actor->rigged_object();
                for (const auto& morph : frame.morphs) {
                    if (morph.index >= rig->morph_targets.size()) continue;
                    const auto& name=rig->morph_targets[morph.index].name;
                    auto& m=rig->incoming_network_morphs[name];
                    m.name=name;
                    m.disp_weight=morph.disp_weight;
                    m.mod_weight=morph.mod_weight;
                    m.dirty=false;
                }
            }
            if (bytes) {
                auto& record=ctx->online->stream_latest[frame.id];
                record.bytes.assign(wire,wire+bytes);
                record.src_ms=frame.src_ms;
                record.hash=hash;
                record.position=frame.position;
                record.owner=ctx->from;
                record.player=ctx->online->IsPlayerCharacter(actor->GetID());
                record.lite.clear();
                if (frame.vitals.valid) {
                    record.target=frame.vitals.target_id;
                    record.attacker=frame.vitals.attacked_by;
                }
            }
        }
    };
    if (!lich_receive_snapshots(&scene,&ops,IsHosting(),from,data,size))
        LOGW << "Malformed character snapshot from peer " << int(from) << std::endl;
}
