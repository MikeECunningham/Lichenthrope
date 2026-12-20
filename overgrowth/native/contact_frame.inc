// Altered Overgrowth code. Native objects are borrowed for each callback.
namespace {
struct FrameHooks {
    void (*step)(BulletWorld*,float,int,float);
    void (*effects)(BulletWorld*);
    void (*transforms)(BulletWorld*);
    void (*cleanup)(BulletWorld*);
};
struct Report {
    void* first;
    void* second;
    int firstId,secondId;
};
struct Effects {
    BulletWorld* world;
    btPersistentManifold* manifold;
};
extern "C" {
    void lich_contact_frame(BulletWorld*,float,const FrameHooks*);
    void lich_contact_report(BulletWorld*,int,Report(*)(BulletWorld*,int),void(*)(BulletWorld*,void*,void*));
    void lich_contact_effects(Effects*,int,int(*)(Effects*,int),int(*)(Effects*,int),void(*)(Effects*,int));
}
}
void BulletWorld::Update(float timestep) {
    if (!dynamics_world_) return;
    static const FrameHooks hooks{
        [](BulletWorld* w,float dt,int limit,float fixed){
            PROFILER_ZONE(g_profiler_ctx,"stepSimulation");
            w->dynamics_world_->stepSimulation(dt,limit,fixed);
        },
        [](BulletWorld* w){
            PROFILER_ZONE(g_profiler_ctx,"Collision effects");
            w->HandleCollisionEffects();
        },
        [](BulletWorld* w){
            PROFILER_ZONE(g_profiler_ctx,"Object transforms");
            w->UpdateBulletObjectTransforms();
        },
        [](BulletWorld* w){w->RemoveTempConstraints();}
    };
    lich_contact_frame(this,timestep,&hooks);
}

void BulletWorld::HandleCollisionEffects() {
    Effects e{this,nullptr};
    lich_contact_effects(&e,collision_dispatcher_->getNumManifolds(),
        [](Effects* e,int i)->int {
            auto* d=e->world->collision_dispatcher_;
            if (i>=d->getNumManifolds()) return 0;
            e->manifold=d->getManifoldByIndexInternal(i);
            return e->manifold->getNumContacts();
        },
        [](Effects* e,int side)->int {
            const auto* body=side ? e->manifold->getBody1() : e->manifold->getBody0();
            auto* obj=static_cast<BulletObject*>(body->getUserPointer());
            return obj && obj->IsActive();
        },
        [](Effects* e,int i){
            auto* m=e->manifold;
            e->world->HandleContactEffect(m->getBody0(),m->getBody1(),m->getContactPoint(i));
        });
}

std::map<void*,std::set<void*>>& BulletWorld::GetCollisions() {
    PROFILER_ZONE(g_profiler_ctx,"BulletWorld::GetCollisions()");
    collision_report_.clear();
    {
        PROFILER_ZONE(g_profiler_ctx,"stepSimulation");
        dynamics_world_->stepSimulation(1,1,0.000001f);
    }
    lich_contact_report(this,collision_dispatcher_->getNumManifolds(),
        [](BulletWorld* w,int i)->Report {
            auto* m=w->collision_dispatcher_->getManifoldByIndexInternal(i);
            if (!m->getNumContacts()) return {};
            auto* a=static_cast<BulletObject*>(m->getBody0()->getUserPointer());
            auto* b=static_cast<BulletObject*>(m->getBody1()->getUserPointer());
            if (!a || !b || !a->owner_object || !b->owner_object) return {};
            return {a->owner_object,b->owner_object,static_cast<int>(a->owner_object->GetID()),
                    static_cast<int>(b->owner_object->GetID())};
        },
        [](BulletWorld* w,void* a,void* b){w->collision_report_[a].insert(b);});
    return collision_report_;
}
