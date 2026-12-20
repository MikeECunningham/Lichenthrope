"""Stock ledgegrab.as call sites. Preserve script callbacks and input sampling order."""
IK = """vec3[] samples(12);
        samples[0] = this_mo.rigged_object().GetIKTargetPosition("leftarm");
        samples[1] = this_mo.rigged_object().GetIKTargetPosition("rightarm");
        samples[2] = this_mo.rigged_object().GetIKTargetPosition("left_leg");
        samples[3] = this_mo.rigged_object().GetIKTargetPosition("right_leg");
        float[] weights(4);
        for(int i=0; i<2; ++i) {
            samples[4+i] = hand_pos[i].GetPos();
            samples[6+i] = foot_pos[i].GetPos();
            samples[8+i] = hand_pos[i].GetOffset();
            samples[10+i] = foot_pos[i].GetOffset();
            weights[i] = hand_pos[i].GetWeight();
            weights[i+2] = foot_pos[i].GetWeight();
        }
        LichLedgeIK(col, samples, weights, this_mo.position, this_mo.velocity, ledge_dir, lag_vel,
            pls.ledge_grab_origin, pls.leg_ik_mult, pls.ik_mult, pls.height_offset, pls.transition_progress,
            last_grip_pos[0], last_grip_pos[1], old_ik_offset[0], old_ik_offset[1], ik_shift,
            body, left_hand, right_hand, left_foot, right_foot);"""


def steer(pull):
    jump = "if(WantsToJump()) target_velocity = ledge_dir;" if pull else ""
    return f"""float target_height = LichLedgeSpring(this_mo.position, this_mo.velocity, pls.leg_ik_mult, ledge_dir,
            ledge_height, _height_under_ledge, {str(pull).lower()}, playing_animation, ts.step(), ts.frames());
        vec3 target_velocity = GetTargetVelocity();
        {jump}
        LichLedgeSteer(this_mo.velocity, target_velocity, ledge_dir, time_step, ts.step(),
                       _ledge_move_speed, _ledge_move_damping, ts.frames(), playing_animation);"""


FINISH = """disp_ledge_dir = InterpDirections(ledge_dir, disp_ledge_dir, LichLedgeInertia(ledge_dir, disp_ledge_dir, ts.frames()));
        this_mo.SetRotationFromFacing(disp_ledge_dir);
        int finish_mode = LichLedgeFinish(this_mo.position.y, this_mo.velocity.y, target_height, this_mo.controlled, ts.frames());
        if(finish_mode != 0) {
            this_mo.SetRotationFromFacing(ledge_dir);
            if(finish_mode == 2) {"""


GROUPS = {
    "ledgegrab.as": ("a36d9857b2ebae4363662240c00c376748073b2c581bff71bca29d6260f98606", [
        (64,66,"LichGripLead(_pos, this_mo.velocity, end_pos);"),
        (71,82,"""if(LichGripClock(time, speed, ts.step(), end_time)) {
            if(id < 2 && distance(start_pos,end_pos) > 0.1f) {
                if(id == 0) this_mo.MaterialEvent("edge_crawl",this_mo.rigged_object().GetIKTargetPosition("leftarm"));
                else this_mo.MaterialEvent("edge_crawl",this_mo.rigged_object().GetIKTargetPosition("rightarm"));
            }
            start_pos = end_pos;
        }"""),
        (86,94,"return LichGripWeight(time, start_time, end_time, move_time);"),
        (98,106,"vec3 result; LichGripSample(start_pos,end_pos,time,start_time,end_time,move_time,offset,false,result); return result;"),
        (110,111,"vec3 result; LichGripSample(start_pos,end_pos,time,start_time,end_time,move_time,offset,true,result); return result;"),
        (164,173,"""float speed = LichGripSpeed(this_mo.velocity, lag_vel, ts.frames());
        hand_pos[0].SetSpeed(speed);
        hand_pos[1].SetSpeed(speed);
        foot_pos[0].SetSpeed(speed);
        foot_pos[1].SetSpeed(speed);"""),
        (180,293,IK),
        (307,348,"""ledge_dir_info.success = LichLedgeProbe(col, pos, _leg_sphere_size, ledge_dir_info.ledge_dir,
                                            closest_contact, ledge_dir_info.downwards_surface);"""),
        (364,427,"""ledge_height_info.success = LichLedgeHeight(col, pos, ledge_dir, _leg_sphere_size, ledge_height_info.edge_height);"""),
        (439,539,"""int reach = LichLedgeDepth(col, pos, ledge_dir, _leg_sphere_size, ledge_height, vert_vel);
    ledge_grab_info.success = reach > 0;
    ledge_grab_info.can_grab = reach >= 2;
    ledge_grab_info.scramble_grab = reach == 3;"""),
        (931,956,steer(False)),
        (967,975,FINISH),
        (1018,1048,steer(True)),
        (1059,1067,FINISH),
    ]),
}
