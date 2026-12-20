//! Shader storage is published only after both initial reserves. The
//! graphics thread is still responsible for creating and deleting GL
//! objects. Teardown here touches CPU data only, after the context is gone.
use crate::{
    OnceValue, Ptr,
    internal::path::AssetPath,
    text,
    view::{
        element::Ops,
        flat::Kind::{self, Label, Number, Samples},
        nodes::{Array, Field, Int, Plain, Strings, Text, Word, elements, record},
        owners,
    },
};

record!(Shader,248,{
    object:Int, name:Text, full_name:Text, text:Text, stage:Int, modified:Word,
    flags:Plain<[u8;6]>, blend_and_version:Plain<[u32;4]>,
    definitions:Strings, dependencies:Array<8>, paths:Strings,dump:Text
});
pub(crate) const SHADERS: Ops = elements::<Shader>();
pub(crate) unsafe extern "C" fn drop_shader(p: Ptr) {
    unsafe { Shader::release(p) }
}

const CACHES: [(usize, Kind); 5] = [
    (168, Label),
    (248, Label),
    (280, Number),
    (312, Label),
    (344, Samples),
];
const ARRAYS: [(usize, usize); 6] = [(64, 4), (88, 4), (120, 1), (144, 24), (224, 4), (376, 4)];
pub(crate) unsafe extern "C" fn init_program(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, 400);
        text::empty(dst.add(8));
        for (offset, kind) in CACHES {
            kind.new_cache(dst.add(offset));
        }
        dst.add(200).write(1);
        dst.add(208).cast::<u64>().write(u64::MAX);
    }
}
pub(crate) unsafe extern "C" fn drop_program(dst: Ptr) {
    unsafe {
        for (offset, kind) in CACHES.into_iter().rev() {
            kind.release_cache(dst.add(offset));
        }
        for (offset, width) in ARRAYS.into_iter().rev() {
            Ops::plain(width).free(dst.add(offset));
        }
        text::destroy(dst.add(8));
    }
}

unsafe extern "C" fn take_program(dst: Ptr, src: Ptr) {
    unsafe {
        // Scalar state, vectors and flat tables are relocatable, but the
        // name's short buffer can point inside the original object.
        dst.copy_from_nonoverlapping(src, 8);
        text::move_to(dst.add(8), src.add(8));
        dst.add(40).copy_from_nonoverlapping(src.add(40), 360);
        for (offset, kind) in CACHES {
            kind.new_cache(src.add(offset));
        }
        for (offset, _) in ARRAYS {
            owners::vector(src.add(offset));
        }
    }
}

pub(crate) const PROGRAMS: Ops = Ops::transferred(400, init_program, drop_program, take_program);

unsafe extern "C" fn release(p: Ptr) {
    unsafe {
        Strings::release(p.add(4200));
        text::destroy(p.add(56));
        PROGRAMS.free(p.add(24));
        SHADERS.free(p);
    }
}

pub(crate) unsafe extern "C" fn instance() -> Ptr {
    static STATE: OnceValue<4224> = OnceValue::new(Some(release));
    unsafe {
        STATE.get(|p| {
            p.write_bytes(0, 4224);
            p.add(48).cast::<i32>().write(-1);
            text::empty(p.add(56));
            AssetPath::init(p.add(88));
            PROGRAMS.reserve(p.add(24), 1000);
            SHADERS.reserve(p, 1000);
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::flat::mutation;
    #[test]
    fn moving_program_keeps_all_uniform_caches_and_resets_the_source() {
        let mut a = [0u64; 50];
        let p: Ptr = a.as_mut_ptr().cast();
        let mut b = [0u64; 50];
        let q: Ptr = b.as_mut_ptr().cast();
        unsafe {
            init_program(p);
            assert_eq!(*p.add(200), 1);
            assert_eq!(*p.add(208).cast::<u64>(), u64::MAX);
            let name = p.add(8);
            text::destroy(name);
            text::from_bytes(name, c"shadow".as_ptr().cast_mut().cast(), 6);
            for (i, kind) in CACHES {
                let mut key = 7i32;
                let key_ptr = match kind {
                    Label => name,
                    _ => (&raw mut key).cast(),
                };
                let slot = kind.index(p.add(i), key_ptr, false);
                if matches!(kind, Samples) {
                    Ops::plain(4).reserve(slot, 6);
                } else {
                    slot.cast::<u32>().write(i as u32);
                }
            }
            take_program(q, p);
            drop_program(p);
            assert_eq!(*mutation::label(q.add(168), q.add(8)).cast::<i32>(), 168);
            let mut key = 7i32;
            assert_eq!(
                *mutation::number(q.add(280), (&raw mut key).cast()).cast::<i32>(),
                280
            );
            drop_program(q);
        }
    }
}
