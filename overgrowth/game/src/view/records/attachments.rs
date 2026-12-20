//! Runtime inventory links. The item owns its registration list. The reader
//! calls Detach before releasing its attachment asset and before the list
//! node can be reused. A reader's address is stable for its entire lifetime.
use crate::{
    Ptr,
    asset::assetref::{Attachment, Texture},
    objects::itemobjectscriptreader::{
        destroy_item_object_script_reader_item_object_script_reader as detach,
        initialize_item_object_script_reader_item_object_script_reader as initialize,
    },
    view::{
        element::Ops,
        nodes::{Byte, DefaultBits, Field, Int, Plain, Point, Text, Two, Word, elements, record},
        records::{assets::Reference, online::Identity},
    },
};

#[repr(transparent)]
pub(crate) struct Reader([u64; 18]);
impl Reader {
    unsafe fn set_table(p: Ptr) {
        unsafe {
            p.cast::<*const ()>()
                .write(crate::objects::itemobjectscriptreader::ADDRESS);
        }
    }
}
impl Field for Reader {
    const DROP: bool = true;
    unsafe fn init(dst: Ptr) {
        unsafe {
            dst.write_bytes(0, 144);
            Self::set_table(dst);
            Identity::init(dst.add(24));
            Attachment::init(dst.add(104));
            initialize(dst);
        }
    }
    unsafe fn copy(dst: Ptr, src: Ptr) {
        unsafe {
            Self::set_table(dst);
            dst.add(8).copy_from_nonoverlapping(src.add(8), 96);
            Attachment::copy(dst.add(104), src.add(104));
            dst.add(120).copy_from_nonoverlapping(src.add(120), 24);
        }
    }
    unsafe fn take(dst: Ptr, src: Ptr) {
        unsafe { Self::copy(dst, src) }
    }
    unsafe fn release(p: Ptr) {
        unsafe {
            Self::set_table(p);
            detach(p);
            Attachment::release(p.add(104));
        }
    }
}
record!(Equipped,224,{constraint:Word,reader:Reader,bone:Int,relative:Identity});
record!(Socket,40,{position:Point,kind:Int,attachment:Attachment,mirror:Byte});
pub(crate) const READERS: Ops = elements::<Reader>();
pub(crate) const EQUIPPED: Ops = elements::<Equipped>();
pub(crate) const SOCKETS: Ops = elements::<Socket>();

record!(Image,88,{
    texture:Reference,asset:Texture,position:Point,scale:Point,uv_scale:Two,offset:Two,
    color:Point,opacity:DefaultBits<{1f32.to_bits()}>,text:Byte,flipped:Byte,
});
pub(crate) const IMAGES: Ops = Ops {
    relocation: 1,
    ..elements::<Image>()
};

record!(Emitter,104,{
    path:Text,sources:Plain<[u64;3]>,directions:Plain<[u32;9]>,volume:Point,
});
pub(crate) const AMBIENT: Ops = elements::<Emitter>();
