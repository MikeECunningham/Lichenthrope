//! XML catalog values and self-contained records retained after a level or
//! mod manifest has been parsed. The context and adapter pointers are
//! borrowed. Destruction of the VM is owned by Level.
use crate::{
    AssetPath,
    asset::assetref::Animation,
    view::{
        element::Ops,
        nodes::{Byte, Int, Ordered, Plain, Strings, Text, Unassigned, Word, elements, record},
    },
};

record!(Asset,80,{id:Plain<[u8;32]>,kind:Int,path:Text,preload:Byte,flags:Int});
record!(Preload,80,{path:Text,level:Text,all:Byte,kind:Int,flags:Int});
record!(Processor,104,{row:Int,pattern:Text,suffix:Text,processor:Text});
record!(Generator,40,{row:Int,name:Text});
record!(Item,112,{row:Int,kind:Text,path:Text,recursive:Byte,suffix:Text});
record!(LobbySetting,280,{
    key:Text,label:Text,description:Text,modes:Text,dependency:Text,placement:Text,
    choices:Strings,count:Word,default_value:Int,even_team:Unassigned,live:Byte,
    path:Text,player_trait:Byte,
});
record!(HookedContext,4280,{
    handles:Plain<[u32;21]>,path:AssetPath,name:Text,context:Word,adapters:Ordered<Text,Word>,
});
record!(Sample,64,{animation:Animation,blend:Int,speed:Int,bounce:Int,label:Text});

pub(crate) const MANIFEST: Ops = elements::<Asset>();
pub(crate) const PRELOAD: Ops = elements::<Preload>();
pub(crate) const ACTIVE_MODS: Ops = Ops::plain(108);
pub(crate) const PROCESSORS: Ops = elements::<Processor>();
pub(crate) const GENERATORS: Ops = elements::<Generator>();
pub(crate) const ITEMS: Ops = elements::<Item>();
pub(crate) const SETTINGS: Ops = elements::<LobbySetting>();
pub(crate) const CONTEXTS: Ops = elements::<HookedContext>();
pub(crate) const SAMPLES: Ops = Ops {
    relocation: 1,
    ..elements::<Sample>()
};

// TextureData is released on the graphics thread by Textures::Dispose.
// Relocating its slot moves the paths and subtexture vector only. Mip
// views, on the other hand, explicitly retain a TextureRef.
use crate::{
    Ptr,
    graphics::textureref as texture,
    view::nodes::{DefaultBits, Entries, Field},
};
#[repr(transparent)]
pub(crate) struct Reference(u32);
impl Field for Reference {
    const DROP: bool = true;
    unsafe fn init(dst: Ptr) {
        unsafe { texture::initialize_texture_ref_texture_ref(dst) }
    }
    unsafe fn copy(dst: Ptr, src: Ptr) {
        unsafe { texture::initialize_texture_ref_texture_ref_3(dst, src) }
    }
    unsafe fn take(dst: Ptr, src: Ptr) {
        unsafe { Self::copy(dst, src) }
    }
    unsafe fn release(dst: Ptr) {
        unsafe { texture::destroy_texture_ref_texture_ref(dst) }
    }
}
record!(Mip,20,{parent:Int,id:Int,level:Int,count:Int,view:Reference});
record!(Digest,56,{name:Text,width:Int,height:Int,layers:Int,format:Int,hash:Word});
record!(Slice,96,{data:Word,name:Text,path:Text,source:Unassigned,mtime:Word,load_time:Word});
type Repeat = DefaultBits<0x2901>;
record!(Sampling,36,{
    min:DefaultBits<0x2702>,mag:DefaultBits<0x2601>,s:Repeat,t:Repeat,r:Repeat,
    mode:Int,compare:DefaultBits<0x203>,bias:Int,anisotropy:DefaultBits<{1f32.to_bits()}>,
});
record!(Texture,184,{
    notify:Byte,name:Text,width:Int,height:Int,depth:Int,size:Int,count:Int,cube:Byte,
    image:Int,buffer:Int,slices:Entries<Slice>,wrap_t:Int,wrap_s:Int,min:Int,mag:Int,
    sampling:Sampling,sampler:Int,scene_sampler:Int,refs:Int,
    fixed_mips:Byte,full_size:Byte,srgb:Byte,no_update:Byte,flags:Byte,
    internal:Int,format:Int,target:Int,
});
/// A GPU texture record is an owner. Scene texture arrays instead hold
/// the two-word handles in assetref::TEXTURES.
pub(crate) const TEXTURE_RECORDS: Ops = elements::<Texture>();
pub(crate) const SLICES: Ops = elements::<Slice>();
pub(crate) const DIGESTS: Ops = elements::<Digest>();
pub(crate) const MIPS: Ops = Ops {
    relocation: 1,
    ..elements::<Mip>()
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::nodes::{allocate, delete};
    #[test]
    fn unbound_texture_uses_gl_sampling_and_unknown_source() {
        unsafe {
            let t = allocate::<Texture>();
            assert_eq!(t.add(112).cast::<u32>().read(), 0x2702);
            assert_eq!(t.add(120).cast::<u32>().read(), 0x2901);
            assert_eq!(t.add(144).cast::<f32>().read(), 1.);
            SLICES.resize(t.add(72), 4);
            let last = t.add(72).cast::<Ptr>().read().add(3 * 96);
            assert_eq!(last.add(72).cast::<i32>().read(), -1);
            delete::<Texture>(t);
        }
    }
}
