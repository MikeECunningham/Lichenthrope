use super::*;
use crate::main::steps::action::Bytes;

unsafe fn asset(out: &mut Bytes, reference: Ptr) -> bool {
    unsafe {
        let object = crate::asset::assetref::get(reference);
        out.byte(u8::from(!object.is_null()));
        if !object.is_null() {
            out.string(object.add(ASSET_PATH));
            true
        } else {
            false
        }
    }
}

pub(crate) unsafe fn clip(out: &mut Bytes, reader: Ptr) {
    unsafe {
        let active = asset(out, reader.add(ANIMATION_READER_ANIM));
        asset(out, reader.add(ANIMATION_READER_BLEND_ANIM));
        out.flags(
            reader,
            &[
                ANIMATION_READER_MOBILE,
                ANIMATION_READER_SUPER_MOBILE,
                ANIMATION_READER_MIRRORED,
            ],
        );
        out.words(reader, &[ANIMATION_READER_SPEED_MULT]);
        // clear() only drops the base asset. A reader never bound to a
        // clip has no event cursor, phase or previous root motion yet.
        if active {
            out.words(
                reader,
                &[
                    ANIMATION_READER_NORMALIZED_TIME,
                    ANIMATION_READER_NEXT_EVENT,
                    ANIMATION_READER_LAST_ROTATION,
                ],
            );
            out.words(
                reader.add(ANIMATION_READER_LAST_OFFSET + VEC3_ENTRIES),
                &[0, 4, 8],
            );
            out.flags(reader, &[ANIMATION_READER_SKIP_OFFSET]);
        }
        out.words(
            reader.add(ANIMATION_READER_ANIMATED_ITEM_IDS),
            &[0, 4, 8, 12],
        );
        out.string(reader.add(ANIMATION_READER_CALLBACK_STRING));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::main::steps::action::ActionSamples;

    #[test]
    fn event_and_phase_require_a_bound_clip_and_use_its_path() {
        // The only C++ objects consulted by the visitor are the path and
        // callback strings. Construct both at their final aligned addresses.
        let mut reader = [0usize; 29];
        let mut a = [0usize; 6];
        let mut b = [0usize; 6];
        unsafe {
            let reader: Ptr = reader.as_mut_ptr().cast();
            let callback = reader.add(ANIMATION_READER_CALLBACK_STRING);
            let a: Ptr = a.as_mut_ptr().cast();
            let b: Ptr = b.as_mut_ptr().cast();
            crate::text::empty(callback);
            for object in [a, b] {
                crate::text::from_c(
                    object.add(ASSET_PATH),
                    c"Data/Animations/attack.anm".as_ptr().cast_mut().cast(),
                );
            }
            let snapshot = || {
                let mut records = ActionSamples::default();
                records.reset(true);
                clip(records.start(12).unwrap().0, reader);
                records.records().next().unwrap().1.to_vec()
            };
            let empty = snapshot();
            let phase = reader.add(ANIMATION_READER_NORMALIZED_TIME).cast::<f32>();
            let event = reader.add(ANIMATION_READER_NEXT_EVENT).cast::<u32>();
            phase.write(0.25);
            event.write(1);
            assert_eq!(snapshot(), empty);
            let reference = reader.add(ANIMATION_READER_ANIM + 8).cast::<Ptr>();
            reference.write(a);
            let first = snapshot();
            assert_ne!(first, empty);
            reference.write(b);
            assert_eq!(snapshot(), first);
            event.write(2);
            assert_ne!(snapshot(), first);
            event.write(1);
            phase.write(0.75);
            assert_ne!(snapshot(), first);
            reference.write(std::ptr::null_mut());
            assert_eq!(snapshot(), empty);
            for s in [a.add(ASSET_PATH), b.add(ASSET_PATH), callback] {
                crate::text::destroy(s);
            }
        }
    }
}
