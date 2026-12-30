// SPDX-License-Identifier: Apache-2.0
//! Scene subclasses keep the base prefix at offset zero. Build the tables
//! at compile time so inherited operations have exactly the same address.
//! Each type supplies its own member setup and reverse-order cleanup.

macro_rules! scene_class {
    ($id:literal, $size:expr, $kind:literal; $($index:literal => $method:expr),* $(,)?) => {
        $crate::objects::prototype::scene_class!(
            $id, $size, $kind, $crate::objects::object::lifetime, 76, 76;
            $($index => $method),*
        );
    };
    ($id:literal, $size:expr, $kind:literal,
     $module:path, $inherited:literal, $count:literal;
     $($index:literal => $method:expr),* $(,)?) => {
        use $module as parent;
        const OBJECT_SIZE: usize = $size;
        $crate::class::derived_class!($id, parent::INFO; @table $count, {
            let mut methods = [std::ptr::null(); $count];
            let mut slot = 0;
            while slot < $inherited {
                methods[slot] = parent::entry(slot);
                slot += 1;
            }
            methods[6] = entity_type as *const ();
            methods[7] = release as *const ();
            methods[8] = deleting as *const ();
            $(methods[$index] = $method as *const ();)*
            methods
        });
        pub(in crate::objects) const fn entry(index: usize) -> *const () {
            TABLE.0[index + 2]
        }
        unsafe extern "C" fn entity_type(_: $crate::Ptr) -> u32 { $kind }

        unsafe extern "C" fn deleting(this: $crate::Ptr) {
            unsafe {
                release(this);
                $crate::view::allocations::delete_scalar::<OBJECT_SIZE>(this);
            }
        }

        pub(in crate::objects) unsafe extern "C" fn release(this: $crate::Ptr) {
            unsafe {
                this.cast::<*const ()>().write(VIRTUALS);
                cleanup(this);
                parent::release(this);
            }
        }
    }
}
pub(super) use scene_class;

macro_rules! default_object {
    ($id:literal, $size:expr, $kind:literal; $($index:literal => $method:expr),* $(,)?) => {
        $crate::objects::prototype::scene_class!($id, $size, $kind; $($index => $method),*);
        $crate::objects::prototype::constructor!();
    }
}
pub(super) use default_object;

// setup initializes members after the base constructor returns. It can
// issue virtual calls only after its own table has been installed.
macro_rules! constructor {
    () => {
        pub(crate) unsafe fn create() -> $crate::Ptr {
            let p = lichenthrope_storage::allocate(OBJECT_SIZE);
            unsafe { init(p, $crate::NULL) }
            p
        }
        pub(in crate::objects) unsafe fn init(this: $crate::Ptr, scene: $crate::Ptr) {
            unsafe {
                parent::init(this, scene);
                this.cast::<*const ()>().write(VIRTUALS);
                setup(this);
            }
        }
    };
}
pub(super) use constructor;
