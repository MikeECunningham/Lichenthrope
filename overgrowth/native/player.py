"""Keep game-specific input reads and conditional scene queries at the call site."""
GROUPS = {
    "playercontrol.as": ("ab08f0ba5cc272d987ad07131afdbdf1de0057211b61c3520c53469a21a11c60", [
        (94,109,'''LichHold(GetInputDown(this_mo.controller_id,"grab"),ts.step(),ledge_info.on_ledge,
        GetInputDown(this_mo.controller_id,"crouch"),grab_key_time,crouch_pressable_on_ledge,crouch_pressed_on_ledge);'''),
        (124,144,'''if(!GetInputDown(this_mo.controller_id,"drop")) {
        drop_key_state=_dks_nothing;
    } else if(drop_key_state==_dks_nothing) {
        bool pick=LichPickupPossible(weapon_slots[primary_weapon_slot],weapon_slots[secondary_weapon_slot],duck_amount)
            && GetNearestPickupableWeapon(this_mo.position,_pick_up_range)!=-1;
        bool low=!pick && GetInputDown(this_mo.controller_id,"crouch") && duck_amount>0.5f && on_ground && !flip_info.IsFlipping();
        bool no_target=low && GetThrowTarget()==-1;
        drop_key_state=DropKeyState(LichDrop(pick,low,no_target,target_rotation2,GetInputDown(this_mo.controller_id,"grab"),
            tethered==_TETHERED_REARCHOKE));
    }'''),
        (153,161,'''item_key_state=ItemKeyState(LichItem(int(item_key_state),GetInputDown(this_mo.controller_id,"item"),
        label=="spear" || label=="big_sword" || label=="staff",primary_weapon_id,
        weapon_slots[_sheathed_left],weapon_slots[_sheathed_right]));'''),
        (293,297,'''return LichPlayerLedge(GetConfigValueBool("auto_ledge_grab"),crouch_pressed_on_ledge,
        GetInputDown(this_mo.controller_id,"grab"));'''),
        (324,332,'''return LichItemAction(this_mo.controlled,species==_wolf,int(drop_key_state),int(_dks_pick_up));'''),
        (336,344,'''return LichItemAction(this_mo.controlled,species==_wolf,int(drop_key_state),int(_dks_drop));'''),
        (348,352,'''return LichItemAction(this_mo.controlled,species==_wolf,int(drop_key_state),int(_dks_throw));'''),
        (380,398,'''int left_id=weapon_slots[_sheathed_left], right_id=weapon_slots[_sheathed_right];
    bool prefer_left=false;
    if(left_id!=-1 && right_id!=-1) {
        string left_label=ReadItemID(left_id).GetLabel();
        string right_label=ReadItemID(right_id).GetLabel();
        prefer_left=(left_label=="sword" || left_label=="rapier") && right_label=="knife";
    }
    src=LichDraw(left_id!=-1,right_id!=-1,prefer_left,_sheathed_left,_sheathed_right);
    return true;'''),
        (488,514,'''LichTarget(camera.GetFlatFacing(),GetMoveYAxis(this_mo.controller_id),GetMoveXAxis(this_mo.controller_id),
        GetInputDown(this_mo.controller_id,"walk"),kWalkSpeed,trying_to_get_weapon>0,get_weapon_dir,target_velocity);
    return target_velocity;'''),
        (519,533,'''int kind=LichAttackKind(on_ground,on_ground && WantsToCrouch(),front);
    attack_str=kind==0 ? "stationary" : kind==1 ? "moving" : kind==2 ? "low" : "air";'''),
    ])
}
