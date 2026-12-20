//! Script globals are mod-defined. Inspect the declared type before interpreting
//! storage as a controller flag, hit point count, target or AI state. An integer
//! read from a script handle would otherwise leak a process address into the
//! command stream's checksum. No global addresses survive this sample.
use super::Symbol;
use super::{
    AS_TYPEID_BOOL, AS_TYPEID_DOUBLE, AS_TYPEID_FLOAT, AS_TYPEID_INT32, AS_TYPEID_UINT32, field,
};
use crate::{
    Ptr,
    script_state::{Kind, lich_ck_type},
};

fn integer_type(ty: u32, describe: impl FnOnce() -> Kind) -> bool {
    if ty <= AS_TYPEID_DOUBLE {
        return matches!(ty, AS_TYPEID_INT32 | AS_TYPEID_UINT32);
    }
    // An enum may have a module-specific primitive ID, or be reported as a
    // named enum by the VM. Reject handle flags and arbitrary four-byte PODs.
    if ty & 0x6000_0000 != 0 {
        return false;
    }
    let kind = describe();
    !kind.handle && kind.size == 4 && (kind.enumeration || (kind.name.is_null() && kind.pod))
}

pub(super) unsafe fn integer(ctx: Ptr, module: Ptr, name: Symbol, fallback: i32) -> i32 {
    unsafe {
        if let Some((ty, p)) = field(module, name)
            && integer_type(ty, || lich_ck_type(ctx.cast(), ty as i32))
        {
            return p.cast::<i32>().read_unaligned();
        }
    }
    fallback
}

pub(super) unsafe fn boolean(module: Ptr, name: Symbol) -> bool {
    unsafe { matches!(field(module, name), Some((AS_TYPEID_BOOL, p)) if p.read() != 0) }
}

pub(super) unsafe fn float_bits(module: Ptr, name: Symbol) -> u32 {
    unsafe {
        match field(module, name) {
            Some((AS_TYPEID_FLOAT, p)) => p.cast::<u32>().read_unaligned(),
            _ => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_32_bit_integer_or_enum_fields_are_target_ids() {
        for id in 0..=AS_TYPEID_DOUBLE {
            assert_eq!(integer_type(id, || unreachable!()), matches!(id, 4 | 8));
        }
        let enumeration = || Kind {
            size: 4,
            name: c"AIGoal".as_ptr(),
            enumeration: true,
            ..Kind::default()
        };
        let scalar = || Kind {
            size: 4,
            pod: true,
            ..Kind::default()
        };
        assert!(integer_type(345, enumeration));
        assert!(integer_type(801, scalar));
        assert!(!integer_type(801, || Kind {
            size: 1,
            ..scalar()
        }));
        assert!(!integer_type(345, || Kind {
            handle: true,
            ..enumeration()
        }));
        assert!(!integer_type(345, || Kind {
            name: c"Timer".as_ptr(),
            ..scalar()
        }));
        assert!(!integer_type(0x4000_0000 | 345, || unreachable!()));
        assert!(!integer_type(0x6000_0000 | 345, || unreachable!()));
    }
}
