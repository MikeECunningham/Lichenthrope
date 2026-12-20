use super::*;

unsafe fn names(record: Ptr, i: u32) {
    unsafe {
        for (offset, mut bytes) in [
            (
                VAR_STORAGE_NAME,
                [
                    b"mod_".as_slice(),
                    &vec![b'a' + (i % 26) as u8; (i * 17 % 49) as usize],
                ]
                .concat(),
            ),
            (
                VAR_STORAGE_TYPE_NAME,
                vec![(i % 128) as u8; (i * 11 % 64) as usize],
            ),
        ] {
            text::append_n(record.add(offset), bytes.as_mut_ptr(), bytes.len() as u64);
        }
    }
}

#[test]
fn scalar_bits() {
    unsafe {
        for (id, tag, n) in SCALARS {
            for pattern in [0u64, 1, u64::MAX, 1 << 63, 0x7fc0_1234, 0x8000_0000] {
                let mut val = if id == AS_TYPEID_BOOL {
                    pattern & 1
                } else {
                    pattern
                };
                let mut record = [0u64; 10];
                let var = record.as_mut_ptr().cast();
                assert!(primitive(var, id as i32, (&raw mut val).cast()));
                assert_eq!(*var.cast::<u32>(), tag);
                let mut dst = 0u64;
                assert!(restore_primitive(var, (&raw mut dst).cast()));
                assert_eq!(dst, val & (u64::MAX >> ((8 - n) * 8)));
                view::allocations::free_scalar(*var.add(VAR_STORAGE_VAR).cast::<Ptr>(), n);
            }
        }
    }
}

#[test]
fn compare_records() {
    let Some(path) = std::env::var_os("LICH_COMPAT_RECORDS") else {
        return;
    };
    type Push = unsafe extern "C" fn(Ptr, u32, i32, Ptr);
    type Read = unsafe extern "C" fn(Ptr, u32, i32, Ptr, Ptr) -> u32;
    type Drop = unsafe extern "C" fn(Ptr);
    type Inspect = unsafe extern "C" fn(Ptr, u32) -> u32;
    unsafe {
        let lib = libloading::Library::new(path).unwrap();
        let push = lib.get::<Push>(b"record_make").unwrap();
        let read = lib.get::<Read>(b"record_read").unwrap();
        let drop_values = lib.get::<Drop>(b"record_drop").unwrap();
        let inspect = lib.get::<Inspect>(b"handles_read").unwrap();
        let mut fields = [0u64; 3];
        let mut handles = [0u64; 3];
        let list = fields.as_mut_ptr().cast();
        let objects = handles.as_mut_ptr().cast();
        owners::list(list);
        owners::list(objects);
        let mut state = 11u64;
        for i in 0..4096u32 {
            for (id, _, width) in SCALARS {
                state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
                let mut input = if id == AS_TYPEID_BOOL {
                    state & 1
                } else {
                    state
                };
                let src = (&raw mut input).cast();
                if i % 2 == 0 {
                    push(list, i, id as i32, src);
                } else {
                    VALUES.list_emplace(list, |p| {
                        initialize_var_storage_var_storage(p);
                        names(p, i);
                        assert!(primitive(p, id as i32, src));
                    });
                }
                let mut rust = 0u64;
                let mut origin = 0u64;
                assert_eq!(read(list, i, id as i32, src, (&raw mut origin).cast()), 1);
                assert!(restore_primitive(
                    view::list::back(list),
                    (&raw mut rust).cast()
                ));
                assert_eq!(rust, origin);
                assert_eq!(rust, input & (u64::MAX >> ((8 - width) * 8)));
            }
            let mut original = [0u64; 13];
            let raw = original.as_mut_ptr().cast::<u8>();
            let key = i as usize + 1;
            init_instance(raw);
            *raw.cast::<usize>() = key;
            *raw.add(SCRIPT_OBJECT_INSTANCE_FROM_SCRIPT_OBJ_VALUE)
                .cast::<bool>() = i % 2 != 0;
            let v = raw.add(SCRIPT_OBJECT_INSTANCE_VAR);
            *v.cast::<u32>() = VS_SCRIPT_OBJ_HANDLE;
            *v.add(VAR_STORAGE_VAR).cast::<usize>() = key;
            names(v, i);
            INSTANCES.list_push(objects, raw, i % 3 != 0, false);
            release::script_object_instance(raw);
            if i % 32 == 31 {
                drop_values(list);
            }
        }
        assert!(view::list::empty(list));
        assert_eq!(inspect(objects, 4096), 0);
        assert!(view::list::empty(objects));
        println!("Compared 40960 saved scalars and 4096 script handle records against Overdone");
    }
}
