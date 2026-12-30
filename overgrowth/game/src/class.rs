//! Pinned Linux object layout for game classes still used by the SDK.
//! The type descriptor and the virtual table share one static address in
//! all translation units. Never serialize these addresses in snapshots.
pub(crate) use lichenthrope_storage::DERIVED;
pub(crate) use lichenthrope_storage::Metadata as Words;
pub(crate) use lichenthrope_storage::ROOT;

/// Rust-owned class identity. Keep the two ABI header words first so
/// C++ comparison drivers can inspect a vtable. Only derived classes
/// expose a third word to those drivers. Runtime casts follow the typed
/// parent reference instead of guessing the length of a table.
#[repr(C)]
pub(crate) struct Descriptor {
    header: Words<2>,
    parent: Option<&'static Descriptor>,
}

impl Descriptor {
    pub(crate) const fn new(name: &'static [u8], parent: Option<&'static Self>) -> Self {
        let tag = if parent.is_some() {
            &raw const DERIVED
        } else {
            &raw const ROOT
        };
        Self {
            header: Words([
                tag.cast::<usize>().wrapping_add(2).cast(),
                name.as_ptr().cast(),
            ]),
            parent,
        }
    }

    /// The target must occur between the dynamic class and the known base.
    #[inline]
    pub(crate) fn supports(&self, base: &Self, target: &Self) -> bool {
        let mut class = self;
        let mut found = false;
        loop {
            found |= std::ptr::eq(class, target);
            if std::ptr::eq(class, base) {
                return found;
            }
            let Some(parent) = class.parent else {
                return false;
            };
            class = parent;
        }
    }
}

macro_rules! descriptor {
    ($id:expr, $base:expr) => {
        #[cfg_attr(lich_reference_abi, unsafe(export_name=concat!("_ZTS",$id)))]
        static NAME: [u8; $id.len() + 1] = *concat!($id, "\0").as_bytes().first_chunk().unwrap();
        #[cfg_attr(lich_reference_abi, unsafe(export_name=concat!("_ZTI",$id)))]
        pub(crate) static INFO: $crate::class::Descriptor =
            $crate::class::Descriptor::new(&NAME, $base);
    };
}
pub(crate) use descriptor;

macro_rules! root_class{
    ($id:literal; $($slot:expr),+ $(,)?)=>{
        use $crate::class::Words;
        $crate::class::descriptor!($id, None);
        #[cfg_attr(lich_reference_abi, unsafe(export_name=concat!("_ZTV",$id)))]
        static TABLE:Words<{2 $(+{let _=stringify!($slot);1})+}>=Words([
            std::ptr::null(),(&raw const INFO).cast(),$( $slot as *const () ),+
        ]);
        const VIRTUALS:*const ()=TABLE.0.as_ptr().wrapping_add(2).cast();
    }
}
pub(crate) use root_class;

// Single public base, no pointer adjustment. The base class descriptor
// is also used by callers compiled from SDK headers.
macro_rules! derived_class{
    ($id:expr,$base:path; $($slot:expr),+ $(,)?)=>{
        $crate::class::derived_class!($id, $base; @table {0 $(+{let _=stringify!($slot);1})+},
                                     [$( $slot as *const () ),+]);
    };
    ($id:expr,$base:path; @table $count:expr, $methods:expr)=>{
        use $crate::class::Words;
        $crate::class::descriptor!($id, Some(&$base));
        #[cfg_attr(lich_reference_abi, unsafe(export_name=concat!("_ZTV",$id)))]
        static TABLE:Words<{2+$count}> = {
            let methods: [*const ();$count] = $methods;
            let mut entries = [std::ptr::null(); 2+$count];
            entries[1]=(&raw const INFO).cast();
            let mut slot=0;
            while slot < methods.len() {
                entries[2+slot]=methods[slot];
                slot+=1;
            }
            Words(entries)
        };
        pub(crate) const VIRTUALS:*const ()=TABLE.0.as_ptr().wrapping_add(2).cast();
    }
}
pub(crate) use derived_class;

// For an abstract interface whose only data member is the vptr. Callers
// with a concrete object always see the overridden table after construction.
// The names document the order of the pure virtual entries.
macro_rules! abstract_interface {
    ($id:literal; $($method:ident),+ $(,)?)=>{
        $crate::class::root_class!($id; complete, deleting, $({let _=stringify!($method);lichenthrope_storage::abstract_method}),+);
        unsafe extern "C" fn init(object:$crate::Ptr) {
            unsafe{object.cast::<*const ()>().write(VIRTUALS)}
        }
        unsafe extern "C" fn init_base(object:$crate::Ptr) {unsafe {init(object)}}
        unsafe extern "C" fn complete(_object:$crate::Ptr) {}
        unsafe extern "C" fn base(_object:$crate::Ptr) {}
        unsafe extern "C" fn deleting(object:$crate::Ptr) {
            unsafe { $crate::view::allocations::delete_scalar::<8>(object); }
        }
    }
}
pub(crate) use abstract_interface;

#[cfg(test)]
mod tests {
    use super::*;
    static BASE: Descriptor = Descriptor::new(b"base\0", None);
    static CHILD: Descriptor = Descriptor::new(b"child\0", Some(&BASE));
    static LEAF: Descriptor = Descriptor::new(b"leaf\0", Some(&CHILD));
    static OTHER: Descriptor = Descriptor::new(b"other\0", Some(&BASE));

    #[test]
    fn cast_must_follow_the_actual_chain_to_the_declared_base() {
        assert!(LEAF.supports(&BASE, &LEAF));
        assert!(LEAF.supports(&BASE, &CHILD));
        assert!(CHILD.supports(&CHILD, &CHILD));
        assert!(!LEAF.supports(&BASE, &OTHER));
        assert!(!LEAF.supports(&OTHER, &LEAF));
        assert!(!LEAF.supports(&CHILD, &BASE));
        assert!(!BASE.supports(&BASE, &LEAF));
    }
}
