"""Match complete branches from stock aschar.as, leaving controller callbacks in the VM."""
GROUPS = {
    "aschar.as": ("2ebf8601e3bdc6f3294f21ccde1859775489dc702d0ef6a04c7960243b9c4c67", [
        (4439,4441,"LichTilt(on_ground,ts.frames(),tilt,target_tilt);"),
        (4931,4942,'''LichFlinch(time,active_block_time,in_plant,length(this_mo.velocity),
        block_flinch_spring.stiffness,block_flinch_spring.target_value,block_flinch_spring.damping);'''),
        (4968,4984,'''return LichCanBlock(knocked_out==_awake,knife_layer_id,state,hit_reaction_thrown,block_stunned,
        on_ground,flip_info.IsFlipping());'''),
        (4990,5012,'''bool can_block=CanBlock();
    bool wants=WantsToStartActiveBlock(ts);
    float duration=0.0f;
    if(wants && can_block && active_block_recharge<=0.0f) duration=HowLongDoesActiveBlockLast();
    LichBlockTick(can_block,wants,time,ts.step(),duration,active_blocking,active_block_time,
        active_block_duration,active_block_recharge);'''),
        (5016,5029,'''bool moving=state==_movement_state;
    bool grounded=on_ground, flipping=flip_info.IsFlipping(), free_to_move=tethered==_TETHERED_FREE;
    bool wants=WantsToDodge(ts);
    if(LichDodgeTick(moving,grounded,flipping,free_to_move,wants,active_dodge_recharge_time,time)) {
        active_dodge_time=time;
        dodge_dir=GetDodgeDirection();
    }
    if(WantsToDodge(ts)) active_dodge_recharge_time=time;'''),
        (5594,5600,'''vec3 adjusted; LichOrientHit(impact_dir,dir,adjusted); return adjusted;'''),
    ])
}
