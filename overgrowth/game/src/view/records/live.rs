//! On-screen diagnostics, device buffers and shared content labels.
use crate::view::{
    element::Ops,
    nodes::{Array, Byte, Int, KeyDepth, On, Ordered, Point, Text, Word, elements, record},
};

record!(Input,104,{
    enabled:On,remote:Byte,
    keys:Ordered<Text,KeyDepth>,held_in_shop:Ordered<Text>,
});
pub(crate) const INPUTS: Ops = elements::<Input>();
pub(crate) const KEYBOARD: Ops = Ops::plain(16);
pub(crate) const JOYSTICK: Ops = Ops::plain(12);
pub(crate) const MOUSE: Ops = Ops::plain(8);

record!(Report,80,{kind:Int,line:Int,column:Int,message:Text,filename:Text});
record!(Variable,24,{name:Word,type_id:Int,ptr:Word});
record!(ProfileZone,104,{name:Text,times:Array<8>,current:Word,parent:Word,children:Array<8>,id:Int});
record!(Notice,112,{id:Int,title:Text,pretext:Text,contents:Text,kind:Int});
pub(crate) const REPORTS: Ops = elements::<Report>();
pub(crate) const VARIABLES: Ops = elements::<Variable>();
pub(crate) const PROFILES: Ops = elements::<ProfileZone>();
pub(crate) const NOTICES: Ops = elements::<Notice>();

record!(FrameZone,72,{path:Text,depth:Int,gpu_ms:Word,cpu_ms:Word,calls:Word,cpu_only:Byte});
pub(crate) const ZONES: Ops = elements::<FrameZone>();
pub(crate) const TOTALS: Ops = Ops::plain(40);
pub(crate) const TIMINGS: Ops = Ops::plain(24);
pub(crate) const FRAME_MARKS: Ops = Ops::plain(24);
pub(crate) const RESOLUTIONS: Ops = Ops::plain(8);

record!(Tint,48,{label:Text,color:Point,channel:Byte});
record!(Viseme,32,{keys:Array<8>,time:Int});
pub(crate) const COLORS: Ops = elements::<Tint>();
pub(crate) const FRAMES: Ops = elements::<Viseme>();
pub(crate) const WEIGHTS: Ops = Ops::plain(8);
pub(crate) const RGB: Ops = Ops::plain(3);
pub(crate) const ENTITY_IDS: Ops = Ops::plain(24);
pub(crate) const CELLS: Ops = Ops::plain(16);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Ptr, text,
        view::{
            nodes::{Field, Pair},
            owners,
            tree::lookup::Key,
        },
    };
    #[test]
    fn growing_the_roster_preserves_only_each_seats_held_controls() {
        unsafe {
            let mut slots = [0u64; 3];
            let mut word = [0u64; 4];
            let mut result = [0u64; 2];
            let v = slots.as_mut_ptr().cast::<u8>();
            let name = word.as_mut_ptr().cast::<u8>();
            owners::vector(v);
            text::from_c(name, c"attack".as_ptr().cast_mut().cast());
            INPUTS.resize(v, 2);
            let first = v.cast::<Ptr>().read();
            let remote = first.add(104);
            assert_eq!(first.read(), 1);
            assert_eq!(remote.add(1).read(), 0);
            remote.add(1).write(1);
            let pressed = Pair::<Text, KeyDepth>::ACCESS.access(Key::Text, remote.add(8), name);
            pressed.cast::<i32>().write(14);
            Pair::<Text>::COPY.insert(
                Key::Text,
                result.as_mut_ptr().cast(),
                first.add(56),
                name,
                std::ptr::null_mut(),
                false,
            );
            INPUTS.resize(v, 17);
            let first = v.cast::<Ptr>().read();
            assert_eq!(first.add(1).read(), 0);
            assert!(Key::Text.pair(first.add(8), name).is_none());
            assert!(Key::Text.pair(first.add(56), name).is_some());
            let remote = first.add(104);
            assert_eq!(remote.add(1).read(), 1);
            assert!(Key::Text.pair(remote.add(56), name).is_none());
            assert_eq!(
                Pair::<Text, KeyDepth>::ACCESS
                    .at(Key::Text, remote.add(8), name)
                    .cast::<i32>()
                    .read(),
                14
            );
            for i in 2..17 {
                let added = first.add(i * 104);
                assert_eq!((added.read(), added.add(1).read()), (1, 0));
                assert!(Key::Text.pair(added.add(8), name).is_none());
                assert!(Key::Text.pair(added.add(56), name).is_none());
            }
            INPUTS.free(v);
            Text::release(name);
        }
    }
}
