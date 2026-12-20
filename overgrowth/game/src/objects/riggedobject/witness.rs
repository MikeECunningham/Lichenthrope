use super::*;
use crate::{graphics::animationclient::witness::playback, main::steps::action::Bytes};

pub(crate) unsafe fn motion(out: &mut Bytes, rig: Ptr) {
    unsafe {
        out.byte(u8::from(!rig.is_null()));
        if !rig.is_null() {
            out.flags(rig, &[RIGGED_OBJECT_ANIMATED]);
            out.words(
                rig,
                &[
                    RIGGED_OBJECT_PRIMARY_WEAPON_ID,
                    RIGGED_OBJECT_ANIM_UPDATE_PERIOD,
                    RIGGED_OBJECT_MAX_TIME_UNTIL_NEXT_ANIM_UPDATE,
                    RIGGED_OBJECT_TIME_UNTIL_NEXT_ANIM_UPDATE,
                    RIGGED_OBJECT_CURR_ANIM_UPDATE_TIME,
                    RIGGED_OBJECT_PREV_ANIM_UPDATE_TIME,
                ],
            );
            playback(out, rig.add(RIGGED_OBJECT_ANIM_CLIENT));
        }
    }
}
