// Adapted from Source/Game/level.cpp. Copyright 2022 Wolfire Games LLC.
// Changes by Overgrowth Online (crxhvrd). SPDX-License-Identifier: Apache-2.0
#include <Objects/itemobject.h>

namespace {
struct LevelTick {
    std::vector<Level::HookedASContext>& hooks;
    ASArglist args, empty;
    AngelScriptUpdate payload;
    Online* online = nullptr;
    explicit LevelTick(Level& level) : hooks(level.as_contexts_) {}
};

struct TickOps {
    LevelTick* context;
    size_t (*count)(LevelTick*);
    bool (*run)(LevelTick*, size_t, bool);
    bool (*active)(LevelTick*);
    bool (*fetch)(LevelTick*, bool);
    bool (*deliver)(LevelTick*, size_t);
    void (*advance)(LevelTick*, bool);
};

struct LevelMessage {
    Level* level;
    Online* online;
    const std::string& text;
};
struct MessageOps {
    LevelMessage* context;
    void (*sky)(LevelMessage*);
    bool (*local)(LevelMessage*);
    bool (*allow_reset)(LevelMessage*);
    bool (*hosting)(LevelMessage*);
    void (*checkpoint)(LevelMessage*, int);
    void (*send)(LevelMessage*);
    bool (*request)(LevelMessage*);
    void (*reset)(LevelMessage*);
    void (*refresh)(LevelMessage*);
};

using HotspotQueue = std::vector<std::pair<Hotspot*, MovementObject*>>;
struct ObjectPair {
    Object *first, *second;
};

// Iterate map<void*, set<void*>> without copying or exposing its STL layout.
struct ContactCursor {
    Level::CollisionPtrMap::const_iterator row, end;
    Level::CollisionPtrSet::const_iterator column;

    explicit ContactCursor(const Level::CollisionPtrMap& map) : row(map.begin()), end(map.end()) {
        if (row != end) column = row->second.begin();
    }
    static ObjectPair next(ContactCursor* it) {
        while (it->row != it->end) {
            if (it->column != it->row->second.end()) {
                return {static_cast<Object*>(it->row->first), static_cast<Object*>(*it->column++)};
            }
            ++it->row;
            if (it->row != it->end) it->column = it->row->second.begin();
        }
        return {nullptr, nullptr};
    }
};
struct ContactOps {
    ContactCursor *current, *other;
    HotspotQueue* queue;
    ObjectPair (*next)(ContactCursor*);
    int (*id)(Object*);
    int (*kind)(Object*);
    void (*collide)(Object*, Object*);
    void (*item)(Object*, Object*, bool);
    void (*enqueue)(HotspotQueue*, Object*, Object*);
};

static_assert(_movement_object == 21 && _hotspot_object == 26 && _item_object == 32,
              "Update EntityType values in level.rs");
struct LevelField { size_t offset, len; };
}  // namespace

extern "C" {
    void lich_level_update(const TickOps&, bool);
    bool lich_level_route(const char*, size_t, const MessageOps&);
    void lich_level_contacts(const ContactOps&, bool);
    void lich_level_hotspots(Level*, size_t, size_t, void (*)(Level*, bool, size_t));
    size_t lich_level_unsubscribe(int*, size_t, int);
    int lich_level_field_count(const char*, size_t);
    LevelField lich_level_field(const char*, size_t, int);
}

void Level::Update(bool paused) {
    LevelTick tick(*this);
    tick.args.Add(paused ? 1 : 0);
    PROFILER_ENTER(g_profiler_ctx, "Level script Update()");
    lich_level_update({
        &tick,
        [](LevelTick* t) { return t->hooks.size(); },
        [](LevelTick* t, size_t i, bool legacy) {
            auto& hook = t->hooks[i];
            return hook.ctx->CallScriptFunction(legacy ? hook.as_funcs.update_deprecated : hook.as_funcs.update,
                                                legacy ? &t->empty : &t->args);
        },
        [](LevelTick* t) {
            t->online = Online::Instance();
            return t->online->IsActive();
        },
        [](LevelTick* t, bool state) {
            if (state) {
                if (!t->online->GetIfPendingAngelScriptStates()) return false;
                t->payload = t->online->GetAngelScriptStates();
            } else {
                if (!t->online->GetIfPendingAngelScriptUpdates()) return false;
                t->payload = t->online->GetAngelScriptUpdate();
            }
            return true;
        },
        [](LevelTick* t, size_t i) {
            return t->hooks[i].ctx->CallMPCallBack(t->payload.state, t->payload.data);
        },
        [](LevelTick* t, bool state) {
            if (state) t->online->MoveAngelStateQueueForward();
            else t->online->MoveAngelScriptQueueForward();
        }
    }, paused);
    PROFILER_LEAVE(g_profiler_ctx);
}

static void DispatchContacts(const Level::CollisionPtrMap& source,
                             const Level::CollisionPtrMap& comparison,
                             HotspotQueue& queue, bool entering) {
    ContactCursor a(source), b(comparison);
    lich_level_contacts({
        &a, &b, &queue, ContactCursor::next,
        [](Object* obj) {return static_cast<int>(obj->GetID());},
        [](Object* obj) { return static_cast<int>(obj->GetType()); },
        [](Object* x, Object* y) {
            static_cast<MovementObject*>(x)->CollideWith(static_cast<MovementObject*>(y));
        },
        [](Object* spot, Object* obj, bool enter) {
            static_cast<Hotspot*>(spot)->HandleEventItem(enter ? "enter" : "exit", static_cast<ItemObject*>(obj));
        },
        [](HotspotQueue* q, Object* spot, Object* obj) {
            q->emplace_back(static_cast<Hotspot*>(spot), static_cast<MovementObject*>(obj));
        }
    }, entering);
}
