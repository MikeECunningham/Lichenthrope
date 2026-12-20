//! Model construction and destruction. ModelData moves its display name,
//! but even a move of the contained mesh uses Model's custom copy. A fresh
//! copy never takes over the source's graphics resources.
use super::{
    destroy_model_model as destroy, initialize_model_model as create,
    initialize_model_model_2 as duplicate,
};
use crate::{
    Ptr,
    graphics::vbocontainer::{
        destroy_vbo_container_vbo_container as release_buffer,
        initialize_vbo_container_vbo_container as buffer,
    },
    text,
    view::{allocations::delete_scalar, element::Ops, owners},
};

crate::class::root_class!("5Model";destroy,deleting);

const VECTORS: [usize; 13] = [4, 4, 4, 4, 12, 4, 4, 4, 4, 16, 16, 8, 12];
pub(super) unsafe fn setup(p: Ptr, copy: bool) {
    unsafe {
        p.write_bytes(0, 704);
        p.cast::<*const ()>().write(VIRTUALS);
        owners::tree(p.add(320));
        for i in 0..8 {
            buffer(p.add(408 + 20 * i));
        }
        if copy {
            text::empty(p.add(664));
        } else {
            text::from_bytes(p.add(664), c"DEFAULT".as_ptr().cast_mut().cast(), 7);
        }
        p.add(696).cast::<i32>().write(-1);
    }
}

// Model::Dispose has already cleared the sampler tree and vector elements.
// The backing allocations and the eight VBO members still need releasing.
pub(super) unsafe fn finish(p: Ptr) {
    unsafe {
        text::destroy(p.add(664));
        Ops::plain(4).free(p.add(592));
        Ops::plain(4).free(p.add(568));
        for i in (0..8).rev() {
            release_buffer(p.add(408 + 20 * i));
        }
        for (index, width) in VECTORS.into_iter().enumerate().rev() {
            Ops::plain(width).free(p.add(8 + index * 24));
        }
    }
}

unsafe extern "C" fn deleting(p: Ptr) {
    unsafe {
        destroy(p);
        delete_scalar::<704>(p);
    }
}

pub(crate) unsafe extern "C" fn init_model_data(p: Ptr) {
    unsafe {
        create(p);
        text::empty(p.add(704));
    }
}
unsafe extern "C" fn copy_data(p: Ptr, src: Ptr) {
    unsafe {
        duplicate(p, src);
        text::copy(p.add(704), src.add(704));
    }
}
unsafe extern "C" fn move_data(p: Ptr, src: Ptr) {
    unsafe {
        duplicate(p, src);
        text::move_to(p.add(704), src.add(704));
    }
}
pub(crate) unsafe extern "C" fn drop_model_data(p: Ptr) {
    unsafe {
        text::destroy(p.add(704));
        destroy(p);
    }
}
pub(crate) const MODELS: Ops = Ops::copying(704, create, destroy, duplicate);
pub(crate) const DATA: Ops =
    Ops::owned(736, init_model_data, drop_model_data, copy_data, move_data);
