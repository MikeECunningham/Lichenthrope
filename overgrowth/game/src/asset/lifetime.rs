//! Shared single-base construction and destruction for game assets.
//! Members are initialized in place before the per-asset constructor
//! body, then released in reverse order after its destructor body.
// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0

macro_rules! release_members {
    ($p:ident; )=>{};
    ($p:ident; $offset:expr => $field:ty, $($rest:tt)*)=>{
        $crate::asset::lifetime::release_members!($p; $($rest)*);
        <$field as $crate::view::nodes::Field>::release($p.add($offset));
    };
}
pub(crate) use release_members;

macro_rules! asset {
    ($id:literal,$base:literal,$size:literal;
     $report:path, $loader:path $(, $virtual:path)*;
     members {$( $offset:expr => $field:ty ),* $(,)? }
     $(initialize $init:path;)?
     $(finish $finish:path;)?
    )=>{
        pub(crate) mod lifetime {
            use $crate::{Ptr,asset::assetbase as base};
            $crate::class::derived_class!($id,$base;
                $report,base::valid,base::name,destroy,delete,$loader
                $(,$virtual)*
            );
            const _:()={
                let end=56usize;
                $(
                    assert!($offset >= end);
                    assert!($offset % align_of::<$field>() == 0);
                    let end=$offset+size_of::<$field>();
                )*
                assert!(end <= $size);
            };
            #[unsafe(export_name=concat!("_ZN",$id,"C1EP12AssetManagerj"))]
            pub(crate) unsafe extern "C" fn construct(p:Ptr,owner:Ptr,id:u32) {
                unsafe{
                    base::initialize(p,owner,id,VIRTUALS,$size);
                    $( <$field as $crate::view::nodes::Field>::init(p.add($offset)); )*
                    $( $init(p,owner,id); )?
                }
            }
            #[unsafe(export_name=concat!("_ZN",$id,"C2EP12AssetManagerj"))]
            unsafe extern "C" fn construct_base(p:Ptr,owner:Ptr,id:u32) {
                unsafe{construct(p,owner,id)}
            }
            #[unsafe(export_name=concat!("_ZN",$id,"D1Ev"))]
            pub(crate) unsafe extern "C" fn destroy(p:Ptr){
                unsafe {
                    p.cast::<*const ()>().write(VIRTUALS);
                    $( $finish(p); )?
                    $crate::asset::lifetime::release_members!(p; $($offset => $field,)*);
                    base::finish(p);
                }
            }
            #[unsafe(export_name=concat!("_ZN",$id,"D2Ev"))]
            unsafe extern "C" fn destroy_base(p:Ptr){unsafe{destroy(p)}}
            #[unsafe(export_name=concat!("_ZN",$id,"D0Ev"))]
            unsafe extern "C" fn delete(p:Ptr){
                unsafe{
                    destroy(p);
                    $crate::view::allocations::delete_scalar::<$size>(p);
                }
            }
        }
    };
}
pub(crate) use asset;

// vec4() starts with an opaque alpha, independent of the texture.
crate::view::nodes::record!(Color,16,{
    rgb:crate::view::nodes::Point,
    alpha:crate::view::nodes::DefaultBits<{1f32.to_bits()}>
});

#[repr(C)]
pub(crate) struct TextList([u64; 3]);
impl crate::view::nodes::Field for TextList {
    const DROP: bool = true;
    unsafe fn init(dst: crate::Ptr) {
        unsafe { crate::view::owners::list(dst) }
    }
    unsafe fn copy(dst: crate::Ptr, src: crate::Ptr) {
        unsafe { crate::view::records::TEXT.list_copy(dst, src) }
    }
    unsafe fn take(dst: crate::Ptr, src: crate::Ptr) {
        unsafe {
            Self::init(dst);
            let mut end = dst;
            crate::view::list::splice(dst, (&raw mut end).cast(), src);
        }
    }
    unsafe fn release(p: crate::Ptr) {
        unsafe { crate::view::records::TEXT.list_clear(p) }
    }
}
