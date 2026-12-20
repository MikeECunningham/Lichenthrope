//! Pinned Linux object layout for game classes still used by the SDK.
//! The type descriptor and the virtual table share one static address in
//! all translation units. Never serialize these addresses in snapshots.
pub(crate) use lichenthrope_storage::DERIVED;
pub(crate) use lichenthrope_storage::ROOT;
#[repr(transparent)]
pub(crate) struct Words<const N: usize>(pub(crate) [*const (); N]);
// These arrays only reference immutable ABI metadata and code.
unsafe impl<const N: usize> Sync for Words<N> {}

macro_rules! root_class{
    ($id:literal; $($slot:expr),+ $(,)?)=>{
        use $crate::class::Words;
        #[unsafe(export_name=concat!("_ZTS",$id))]
        static NAME:[u8;$id.len()+1]=*concat!($id,"\0").as_bytes().first_chunk().unwrap();
        #[unsafe(export_name=concat!("_ZTI",$id))]
        static INFO:Words<2>=Words([
            (&raw const $crate::class::ROOT).cast::<usize>().wrapping_add(2).cast(),
            NAME.as_ptr().cast()
        ]);
        #[unsafe(export_name=concat!("_ZTV",$id))]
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
    ($id:expr,$base:literal; $($slot:expr),+ $(,)?)=>{
        $crate::class::derived_class!($id, $base; @table {0 $(+{let _=stringify!($slot);1})+},
                                     [$( $slot as *const () ),+]);
    };
    ($id:expr,$base:literal; @table $count:expr, $methods:expr)=>{
        use $crate::class::Words;
        #[unsafe(export_name=concat!("_ZTS",$id))]
        static NAME:[u8;$id.len()+1]=*concat!($id,"\0").as_bytes().first_chunk().unwrap();
        #[unsafe(export_name=concat!("_ZTI",$id))]
        static INFO:Words<3>={
            // Keep the RTTI import private to this initializer. A module
            // using this macro can have its own inherited-field offsets.
            unsafe extern "C" {
                #[link_name=concat!("_ZTI",$base)]
                static BASE_TYPE_INFO:usize;
            }
            Words([
                (&raw const $crate::class::DERIVED).cast::<usize>().wrapping_add(2).cast(),
                NAME.as_ptr().cast(),(&raw const BASE_TYPE_INFO).cast()
            ])
        };
        #[unsafe(export_name=concat!("_ZTV",$id))]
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
        #[unsafe(export_name=concat!("_ZN",$id,"C1Ev"))]
        unsafe extern "C" fn init(object:$crate::Ptr) {
            unsafe{object.cast::<*const ()>().write(VIRTUALS)}
        }
        #[unsafe(export_name=concat!("_ZN",$id,"C2Ev"))]
        unsafe extern "C" fn init_base(object:$crate::Ptr) {unsafe {init(object)}}
        #[unsafe(export_name=concat!("_ZN",$id,"D1Ev"))]
        unsafe extern "C" fn complete(_object:$crate::Ptr) {}
        #[unsafe(export_name=concat!("_ZN",$id,"D2Ev"))]
        unsafe extern "C" fn base(_object:$crate::Ptr) {}
        #[unsafe(export_name=concat!("_ZN",$id,"D0Ev"))]
        unsafe extern "C" fn deleting(object:$crate::Ptr) {
            unsafe { $crate::view::allocations::delete_scalar::<8>(object); }
        }
    }
}
pub(crate) use abstract_interface;
