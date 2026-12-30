//! Altered Rust implementation of AngelScript 2.32 as_memory.cpp.
//! Copyright Andreas Jonsson. See ../LICENSE for the original notice.
//!
//! Plugin headers and Rust use the same allocator. As in the SDK, changing
//! both function pointers requires exclusive access before creating engines.
//! Release thread-local objects with the *old* pair before replacing either.
use super::{
    NULL, Ptr,
    array::{self, Array},
    as_thread::{as_thread_cleanup, enter, leave},
};

type Block = *mut std::ffi::c_void;
type Alloc = unsafe extern "C" fn(usize) -> Block;
type Free = unsafe extern "C" fn(Block);
use lichenthrope_storage::Callback;

unsafe extern "C" {
    fn malloc(bytes: usize) -> Block;
    fn free(block: Block);
}

// SAFETY: the SDK exports nullable pointers with these exact C signatures.
// Replacing the pair still requires exclusive access and no live allocations.
#[unsafe(export_name = "userAlloc")]
static ALLOC: Callback<Alloc> = unsafe { Callback::new(Some(malloc)) };
#[unsafe(export_name = "userFree")]
static FREE: Callback<Free> = unsafe { Callback::new(Some(free)) };

#[unsafe(export_name = "asSetGlobalMemoryFunctions")]
unsafe extern "C" fn set(alloc: Option<Alloc>, free: Option<Free>) -> i32 {
    unsafe { as_thread_cleanup() };
    ALLOC.store(alloc);
    FREE.store(free);
    0
}

#[unsafe(export_name = "asResetGlobalMemoryFunctions")]
unsafe extern "C" fn reset() -> i32 {
    unsafe { set(Some(malloc), Some(free)) }
}

/// # Safety
/// A script allocator must be installed. Release any successful allocation with
/// the matching deallocator.
#[unsafe(export_name = "asAllocMem")]
pub unsafe extern "C" fn allocate(bytes: u64) -> Ptr {
    unsafe { ALLOC.load().expect("missing script allocator")(bytes as usize).cast() }
}

/// # Safety
/// The pointer must be an outstanding allocation of the current script allocator
/// or null.
#[unsafe(export_name = "asFreeMem")]
pub unsafe extern "C" fn release(block: Ptr) {
    unsafe { FREE.load().expect("missing script deallocator")(block.cast()) }
}

// Checked against asCMemoryMgr, asCScriptNode and asCByteInstruction in abi/memory.cpp.
const LOCK: usize = 0;
const NODES: usize = 40;
const INSTRUCTIONS: usize = 72;
const NODE_BYTES: u64 = 64;
const INSTRUCTION_BYTES: u64 = 56;

type Pool = Array<Ptr>;

unsafe fn drain(pool: Ptr) {
    unsafe {
        let mut i = 0;
        while i < array::get_length(pool) {
            release(Pool::at(pool, i).cast::<Ptr>().read());
            i += 1;
        }
        Pool::allocate(pool, 0, false);
    }
}

unsafe fn take(pool: Ptr) -> Ptr {
    unsafe {
        if array::get_length(pool) == 0 {
            NULL
        } else {
            Pool::pop_last(pool)
        }
    }
}

unsafe fn recycle(pool: Ptr, mut block: Ptr) {
    unsafe {
        if array::get_length(pool) == 0 {
            Pool::allocate(pool, 100, false);
        }
        Pool::push_last(pool, (&raw mut block).cast());
    }
}

// Only the syntax node pool needs a lock. Bytecode construction is serialized
// by the engine. Do not call the user's allocation hook while holding the
// node lock on a cache miss: it is allowed to re-enter script code.
#[cfg_attr(lich_reference_abi, unsafe(export_name = "_ZN12asCMemoryMgr16FreeUnusedMemoryEv"))]
pub(crate) unsafe extern "C" fn free_unused(owner: Ptr) {
    unsafe {
        enter(owner.add(LOCK));
        drain(owner.add(NODES));
        leave(owner.add(LOCK));
        drain(owner.add(INSTRUCTIONS));
    }
}

#[cfg_attr(lich_reference_abi, unsafe(export_name = "_ZN12asCMemoryMgr15AllocScriptNodeEv"))]
pub(crate) unsafe extern "C" fn alloc_node(owner: Ptr) -> Ptr {
    unsafe {
        enter(owner.add(LOCK));
        let node = take(owner.add(NODES));
        leave(owner.add(LOCK));
        if node.is_null() {
            allocate(NODE_BYTES)
        } else {
            node
        }
    }
}

#[cfg_attr(lich_reference_abi, unsafe(export_name = "_ZN12asCMemoryMgr14FreeScriptNodeEPv"))]
pub(crate) unsafe extern "C" fn free_node(owner: Ptr, node: Ptr) {
    unsafe {
        enter(owner.add(LOCK));
        recycle(owner.add(NODES), node);
        leave(owner.add(LOCK));
    }
}

#[cfg_attr(lich_reference_abi, unsafe(export_name = "_ZN12asCMemoryMgr20AllocByteInstructionEv"))]
pub(crate) unsafe extern "C" fn alloc_instruction(owner: Ptr) -> Ptr {
    unsafe {
        let instruction = take(owner.add(INSTRUCTIONS));
        if instruction.is_null() {
            allocate(INSTRUCTION_BYTES)
        } else {
            instruction
        }
    }
}

#[cfg_attr(lich_reference_abi, unsafe(export_name = "_ZN12asCMemoryMgr19FreeByteInstructionEPv"))]
pub(crate) unsafe extern "C" fn free_instruction(owner: Ptr, instruction: Ptr) {
    unsafe { recycle(owner.add(INSTRUCTIONS), instruction) }
}

// The two pointer pools start empty and are constructed after the lock.
// On teardown, return their blocks via the active allocation hooks first.
#[cfg_attr(lich_reference_abi, unsafe(export_name = "_ZN12asCMemoryMgrC1Ev"))]
pub(crate) unsafe extern "C" fn init(owner: Ptr) {
    unsafe {
        super::as_thread::init(owner.add(LOCK));
        array::init(owner.add(NODES));
        array::init(owner.add(INSTRUCTIONS));
    }
}

#[cfg_attr(lich_reference_abi, unsafe(export_name = "_ZN12asCMemoryMgrD1Ev"))]
pub(crate) unsafe extern "C" fn destroy(owner: Ptr) {
    unsafe {
        free_unused(owner);
        Pool::destroy(owner.add(INSTRUCTIONS));
        Pool::destroy(owner.add(NODES));
        super::as_thread::destroy(owner.add(LOCK));
    }
}
