// Game constraints keep their C++ owners, registration and activation.
static_assert(sizeof(btScalar) == 4 && sizeof(vec3) == 12 && sizeof(mat4) == 64, "joint scalar ABI");
static_assert(sizeof(btVector3) == 16 && alignof(btVector3) == 4 &&
              sizeof(btMatrix3x3) == 48 && sizeof(btTransform) == 64, "joint transform ABI");
extern "C" {
float lich_joint_ball(const btTransform*, const btTransform*, const float*, btVector3*, btVector3*);
void lich_joint_hinge(const btTransform*, const float*, const float*, btVector3*, btVector3*);
void lich_joint_hinge_range(float, float, float, float*);
void lich_joint_fixed_update(const float*, btMatrix3x3*);
void lich_joint_frames(const btTransform*, const btTransform*, const float*, const float*, const float*,
                       btTransform*, btTransform*);
void lich_joint_angle_axes(const float*, const float*, float (*)[3]);
void lich_joint_torque(const btMatrix3x3*, const btMatrix3x3*, const float*, float, btVector3*, btVector3*);
void lich_joint_anchor(const btTransform*, const float*, float*);
void lich_joint_limits(const float*, const float*, float (*)[3]);
void lich_joint_twist(float, float, const float*, const float*, float (*)[3]);
void lich_joint_strength(float, float*);
void lich_joint_drag(const btTransform*, const float*, const float*, int, btVector3*, btVector3*, float*);
}

namespace {
void WriteJointLimits(btGeneric6DofConstraint* joint, const float bounds[2][3]) {
    // The Rust setup functions have already run btNormalizeAngle.
    for (int i = 0; i < 3; ++i) {
        auto* motor = joint->getRotationalLimitMotor(i);
        motor->m_loLimit = bounds[0][i];
        motor->m_hiLimit = bounds[1][i];
    }
}

btGeneric6DofConstraint* CreateJointFrames(btRigidBody* a, btRigidBody* b, const vec3& anchor,
                                           const float* axis1, const float* axis2,
                                           float lower, float upper) {
    btTransform frameA, frameB;
    lich_joint_frames(&a->getCenterOfMassTransform(), &b->getCenterOfMassTransform(),
                      anchor.entries, axis1, axis2, &frameA, &frameB);
    auto* joint = new btGeneric6DofConstraint(*a, *b, frameA, frameB, true);
    joint->setLinearLowerLimit(btVector3(0, 0, 0));
    joint->setLinearUpperLimit(btVector3(0, 0, 0));
    float bounds[2][3];
    lich_joint_limits(vec3(lower).entries, vec3(upper).entries, bounds);
    WriteJointLimits(joint, bounds);
    return joint;
}

btPoint2PointConstraint* CreateDragJoint(btRigidBody* body, const vec3& from, const vec3& to,
                                         bool temporary) {
    body->activate();
    btVector3 local, target;
    float settings[2];
    lich_joint_drag(&body->getCenterOfMassTransform(), from.entries, to.entries,
                    temporary, &local, &target, settings);
    auto* joint = new btPoint2PointConstraint(*body, local);
    joint->setPivotB(target);
    joint->m_setting.m_impulseClamp = settings[0];
    if (temporary) joint->m_setting.m_tau = settings[1];
    return joint;
}
}

// METHOD AddBallJoint
    btVector3 a, b;
    lich_joint_ball(&obj_a->body->getWorldTransform(), &obj_b->body->getWorldTransform(),
                    world_point.entries, &a, &b);
    auto* joint = new btPoint2PointConstraint(*obj_a->body, *obj_b->body, a, b);
    dynamics_world_->addConstraint(joint, true);
    return joint;

// METHOD UpdateFixedJoint
    auto* joint = static_cast<btGeneric6DofConstraint*>(_constraint);
    lich_joint_fixed_update(mat_a.entries, &joint->getFrameOffsetA().getBasis());
    lich_joint_fixed_update(mat_b.entries, &joint->getFrameOffsetB().getBasis());

// METHOD AddFixedJoint
    auto* joint = CreateJointFrames(obj_a->body, obj_b->body, _anchor, nullptr, nullptr, 0.f, 0.f);
    dynamics_world_->addConstraint(joint, true);
    return joint;

// METHOD AddNullConstraint
    btVector3 a, b;
    const float clamp = lich_joint_ball(&obj_a->body->getWorldTransform(), &obj_b->body->getWorldTransform(),
                                        nullptr, &a, &b);
    auto* joint = new btPoint2PointConstraint(*obj_a->body, *obj_b->body, a, b);
    joint->m_setting.m_impulseClamp = clamp;
    dynamics_world_->addConstraint(joint, true);
    return joint;

// METHOD AddHingeJoint
    const btTransform& a = obj_a->body->getWorldTransform();
    const btTransform& b = obj_b->body->getWorldTransform();
    btVector3 pointA, pointB, axisA, axisB;
    lich_joint_hinge(&a, anchor.entries, axis.entries, &pointA, &axisA);
    lich_joint_hinge(&b, anchor.entries, axis.entries, &pointB, &axisB);
    auto* joint = new btHingeConstraint(*obj_a->body, *obj_b->body, pointA, pointB, axisA, axisB);
    const float angle = joint->getHingeAngle(a, b);
    float range[2];
    lich_joint_hinge_range(angle, low_limit, high_limit, range);
    joint->setLimit(range[0], range[1]);
    if (initial_angle_ptr) *initial_angle_ptr = angle;
    dynamics_world_->addConstraint(joint, true);
    return joint;

// METHOD AddAngularStop
    auto* joint = CreateJointFrames(obj_a->body, obj_b->body, _anchor, axis1.entries, axis2.entries,
                                    low_stop, high_stop);
    dynamics_world_->addConstraint(joint, true);
    return joint;

// METHOD AddAngleConstraints
    btTransform display;
    obj_a->GetDisplayTransform(&display);
    float axes[3][3];
    lich_joint_angle_axes(&display.getOrigin()[0], anchor.entries, axes);
    auto axis = [&](int i) { return vec3(axes[i][0], axes[i][1], axes[i][2]); };
    return AddAngularStop(obj_a, obj_b, anchor, axis(0), axis(1), axis(2), -limit, limit);

// METHOD ApplyD6Torque
    auto* joint = static_cast<btGeneric6DofConstraint*>(constraint);
    auto& a = joint->getRigidBodyA();
    auto& b = joint->getRigidBodyB();
    const auto axis = joint->getAxis(0);
    btVector3 torqueA, torqueB;
    lich_joint_torque(&a.getWorldTransform().getBasis(), &b.getWorldTransform().getBasis(),
                      &axis[0], axis_0_torque, &torqueA, &torqueB);
    a.applyTorque(torqueA);
    b.applyTorque(torqueB);
    a.activate();
    b.activate();

// METHOD CreateD6TempTwist
    auto* existing = static_cast<btGeneric6DofConstraint*>(constraint);
    auto& a = existing->getRigidBodyA();
    auto& b = existing->getRigidBodyB();
    auto* joint = new btGeneric6DofConstraint(a, b, existing->getFrameOffsetA(),
                                              existing->getFrameOffsetB(), true);
    joint->setLinearLowerLimit(btVector3(0, 0, 0));
    joint->setLinearUpperLimit(btVector3(0, 0, 0));
    btVector3 low, high;
    existing->getAngularLowerLimit(low);
    existing->getAngularUpperLimit(high);
    float bounds[2][3];
    lich_joint_twist(existing->getAngle(0), how_much, &low[0], &high[0], bounds);
    WriteJointLimits(joint, bounds);
    a.activate();
    b.activate();
    dynamics_world_->addConstraint(joint, false);
    temp_constraints_.emplace_back(nullptr, joint);

// METHOD GetConstraintAnchor
    const btTransform* frame = nullptr;
    if (joint->getConstraintType() == HINGE_CONSTRAINT_TYPE) {
        frame = &static_cast<btHingeConstraint*>(joint)->getAFrame();
    } else if (joint->getConstraintType() == D6_CONSTRAINT_TYPE) {
        frame = &static_cast<btGeneric6DofConstraint*>(joint)->getFrameOffsetA();
    } else {
        LOG_ASSERT(NULL);
        return vec3(0.0f);
    }
    vec3 point;
    lich_joint_anchor(&joint->getRigidBodyA().getWorldTransform(), &frame->getOrigin()[0], point.entries);
    return point;

// METHOD SetD6Limits
    LOG_ASSERT(joint->getConstraintType() == D6_CONSTRAINT_TYPE);
    auto* d6 = static_cast<btGeneric6DofConstraint*>(joint);
    float bounds[2][3];
    lich_joint_limits(low.entries, high.entries, bounds);
    WriteJointLimits(d6, bounds);
    d6->getRigidBodyA().activate();
    d6->getRigidBodyB().activate();

// METHOD SetJointStrength
    if (joint->getConstraintType() != D6_CONSTRAINT_TYPE) return;
    float params[2];
    lich_joint_strength(strength, params);
    for (int i = 3; i < 6; ++i) {
        joint->setParam(BT_CONSTRAINT_STOP_ERP, params[0], i);
        joint->setParam(BT_CONSTRAINT_STOP_CFM, params[1], i);
        joint->setParam(BT_CONSTRAINT_CFM, params[1], i);
    }

// METHOD CreateTempDragConstraint
    auto* joint = CreateDragJoint(obj->body, from, to, true);
    dynamics_world_->addConstraint(joint);
    temp_constraints_.emplace_back(obj, joint);

// METHOD CreateBoneConstraint
    auto* joint = CreateDragJoint(obj->body, from, to, false);
    dynamics_world_->addConstraint(joint);
    fixed_constraints_.emplace_back(obj, joint);
