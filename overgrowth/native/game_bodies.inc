// Adapted from Overgrowth Source/Physics/bulletworld.cpp. Bullet owns
// object storage and virtual operations. See game_bodies.rs for policy.
namespace {
struct BodySettings {
    float friction,restitution,sleepLinear,sleepAngular;
    short group,mask;
};
struct BoneCapsule {
    mat4 transform;
    vec3 center;
    btVector3 points[2];
    float radii[2];
};
struct SlideJoint {
    btTransform frame;
    btVector3 bounds[4];
    float erp,cfm,target,force;
};
static_assert(sizeof(BodySettings)==20 && sizeof(BoneCapsule)==116 &&
              offsetof(BoneCapsule,points)==76 && sizeof(SlideJoint)==144,
              "Review BulletWorld body and constraint layouts");
static_assert(BW_NO_STATIC_COLLISIONS==1 && BW_NO_DYNAMIC_COLLISIONS==2 &&
    BW_STATIC==8 && BW_DECALS_ONLY==16 && BW_ABSTRACT_ITEM==32 &&
    btBroadphaseProxy::DefaultFilter==1 && btBroadphaseProxy::StaticFilter==2 &&
    btBroadphaseProxy::AllFilter==-1 && DecalsOnlyFilter==64, "Review collision layers");
using JointQueue=std::vector<std::pair<BulletObject*,btTypedConstraint*>>;
struct QueueView {btDiscreteDynamicsWorld* world; JointQueue& entries;};
extern "C" {
bool lich_game_body(float,BWFlags,BodySettings*);
float lich_game_primitive(BWFlags,const float*,btVector3*);
void lich_game_bone_matrix(const float*,const float*,float*);
void lich_game_capsule(const float*,const float*,float,BoneCapsule*);
void lich_game_slide_joint(const btTransform*,const float*,const float*,const float*,SlideJoint*);
size_t lich_game_center_hull(float*,size_t,const unsigned*,size_t,float*);
void lich_game_static_entry(const float*,const float*,size_t,const unsigned*,size_t,unsigned,float*,int*);
void lich_game_constraints(QueueView*,BulletObject*,size_t,BulletObject*(*)(QueueView*,size_t),void(*)(QueueView*,size_t));
bool lich_game_link_joint(btDiscreteDynamicsWorld*,btTypedConstraint*,int,btTypedConstraint*(*)(btDiscreteDynamicsWorld*,int));
}
void releaseJoints(btDiscreteDynamicsWorld* world,JointQueue& entries,BulletObject* owner) {
    QueueView queue{world,entries};
    lich_game_constraints(&queue,owner,entries.size(),
        [](QueueView* q,size_t i){return q->entries[i].first;},
        [](QueueView* q,size_t i){
            auto& joint=q->entries[i].second;
            if (joint) {
                q->world->removeConstraint(joint);
                delete joint;
                joint=nullptr;
            }
        });
}
}

// METHOD BulletWorld::CreateRigidBody
    BodySettings settings;
    const bool dynamic=lich_game_body(mass,flags,&settings);
    btVector3 inertia(0,0,0);
    if (dynamic) shape->calculateLocalInertia(mass,inertia);
    auto* motion=new btDefaultMotionState(btTransform::getIdentity());
    btRigidBody::btRigidBodyConstructionInfo info(mass,motion,shape.get(),inertia);
    auto* body=new btRigidBody(info);
    body->setFriction(settings.friction);
    body->setRestitution(settings.restitution);
    body->setSleepingThresholds(settings.sleepLinear,settings.sleepAngular);
    auto* object=new BulletObject();
    (dynamic?dynamic_objects_:static_objects_).push_back(object);
    object->body=body;
    object->SetShape(shape);
    object->visible=true;
    object->collision_group=settings.group;
    object->collision_flags=settings.mask;
    dynamics_world_->addRigidBody(body,settings.group,settings.mask);
    object->linked=true;
    body->setUserPointer(object);
    return object;

// METHOD GetBoneMat
    mat4 out;
    lich_game_bone_matrix(start.entries,end.entries,out.entries);
    return out;

// METHOD BulletWorld::GetCapsuleTransform
    return GetBoneMat(start,end);

// METHOD BulletWorld::CreateCapsule
    BoneCapsule params;
    lich_game_capsule(start.entries,end.entries,radius,&params);
    SharedShapePtr shape(new btMultiSphereShape(params.points,params.radii,2));
    vec3 offset;
    auto* object=CreateRigidBody(shape,mass,flags,&offset);
    object->SetTransform(params.center,params.transform,vec4(1.f));
    return object;

// METHOD BulletWorld::CreateBox
    btVector3 half;
    float mass=lich_game_primitive(flags,dimensions.entries,&half);
    SharedShapePtr shape(new btBoxShape(half));
    auto* object=CreateRigidBody(shape,mass,flags);
    object->SetPosition(position);
    return object;

// METHOD BulletWorld::CreateSphere
    float mass=lich_game_primitive(flags,nullptr,nullptr);
    SharedShapePtr shape(new btSphereShape(radius));
    auto* object=CreateRigidBody(shape,mass,flags);
    object->SetPosition(position);
    return object;

// METHOD BulletWorld::LinkConstraint
    if (lich_game_link_joint(dynamics_world_,constraint,dynamics_world_->getNumConstraints(),
        [](btDiscreteDynamicsWorld* world,int i){return world->getConstraint(i);}))
        dynamics_world_->addConstraint(constraint,true);

// METHOD BulletWorld::RemoveTempConstraints
    releaseJoints(dynamics_world_,temp_constraints_,nullptr);
    temp_constraints_.clear();

// METHOD BulletWorld::ClearBoneConstraints
    releaseJoints(dynamics_world_,fixed_constraints_,nullptr);
    fixed_constraints_.clear();

// METHOD BulletWorld::CreateSpikeConstraint
    SlideJoint p;
    lich_game_slide_joint(&obj->body->getCenterOfMassTransform(),from.entries,to.entries,pos.entries,&p);
    auto* joint=new btGeneric6DofConstraint(*obj->body,p.frame,true);
    joint->setLinearLowerLimit(p.bounds[0]);
    joint->setLinearUpperLimit(p.bounds[1]);
    joint->setAngularLowerLimit(p.bounds[2]);
    joint->setAngularUpperLimit(p.bounds[3]);
    for (int i=0;i<6;++i) {
        joint->setParam(BT_CONSTRAINT_STOP_ERP,p.erp,i);
        joint->setParam(BT_CONSTRAINT_STOP_CFM,p.cfm,i);
    }
    auto* lin=joint->getTranslationalLimitMotor();
    lin->m_enableMotor[2]=true;
    lin->m_targetVelocity[2]=p.target;
    lin->m_maxMotorForce[2]=p.force;
    auto* ang=joint->getRotationalLimitMotor(2);
    ang->m_enableMotor=true;
    ang->m_targetVelocity=p.target;
    ang->m_maxMotorForce=p.force;
    dynamics_world_->addConstraint(joint);
    fixed_constraints_.emplace_back(obj,joint);

// METHOD CenterAtCOMTri
    const size_t remaining=lich_game_center_hull(mesh.vertices.data(),mesh.vertices.size()/3,
        mesh.faces.data(),mesh.faces.size(),mesh.old_center.entries);
    mesh.vertices.resize(remaining*3);
