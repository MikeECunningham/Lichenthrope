//! On the cold path, decode the shape once. The shared executable only
//! specializes stack slots and control flow. It loads constants, globals and
//! type handles relative to the calling module's own relocated bytecode.
use super::{SDK_BYTES, x64};
use crate::{Ptr, forms, opcode::Op, sdk};
use memmap2::Mmap;
use std::{
    collections::HashMap,
    sync::{
        Arc, LazyLock, Mutex, OnceLock, Weak,
        atomic::{AtomicU32, Ordering::Relaxed},
    },
};

// Bound the cost of optimizing large mod functions. The interpreter has
// no additional limits. Unmapped code is reclaimed on destruction/reload.
const MAX_WORDS: usize = 32 * 1024;
const MAX_CACHE_ENTRIES: usize = 4096;
// Keep short-lived variants and large mod functions from retaining an
// unbounded number of decoded shapes. Account for page-rounded code too.
const MAX_CACHE_BYTES: usize = 64 * 1024 * 1024;
const WARMUP: u32 = 48;
const NO_ENTRY: u32 = u32::MAX;
const DISABLED: u32 = u32::MAX;

struct Policy {
    warmup: u32,
    trace: bool,
}

static POLICY: LazyLock<Policy> = LazyLock::new(|| Policy {
    warmup: match std::env::var("LICH_AS_NATIVE").as_deref() {
        Ok("off" | "0") => DISABLED,
        Ok("eager") => 0,
        _ => WARMUP,
    },
    trace: std::env::var_os("LICH_AS_TRACE").is_some_and(|v| v == "native"),
});

#[derive(Default)]
pub(super) struct Tier {
    hits: AtomicU32,
    code: OnceLock<Option<Arc<Image>>>,
}

struct Image {
    executable: Mmap,
    // Byte offset within executable, indexed by original bytecode word.
    entries: Box<[u32]>,
}

// The function instance is the only strong owner. The index is an
// optimization across modules, never a reason to keep old code executable.
#[derive(Default)]
struct Cache {
    index: HashMap<Box<[Instruction]>, (Weak<Image>, usize)>,
    bytes: usize,
}

impl Cache {
    fn reserve(&mut self, bytes: usize) -> bool {
        if self.index.len() >= MAX_CACHE_ENTRIES || self.bytes + bytes > MAX_CACHE_BYTES {
            self.index.retain(|_, (image, cost)| {
                if image.strong_count() != 0 {
                    return true;
                }
                self.bytes -= *cost;
                false
            });
        }
        self.index.len() < MAX_CACHE_ENTRIES && self.bytes + bytes <= MAX_CACHE_BYTES
    }
}

static CACHE: LazyLock<Mutex<Cache>> = LazyLock::new(Mutex::default);

// Only the compiler-controlled short operands are translated to address
// displacements. A branch can only name a decoded instruction in this image.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub(super) struct Instruction {
    pub op: Op,
    pub word: u32,
    pub args: [i16; 3],
    pub jump: Option<u32>,
}

unsafe fn decode(start: *const u32, words: usize) -> Option<Box<[Instruction]>> {
    use Op::*;
    let mut instructions = Vec::new();
    let mut word = 0;
    while word < words {
        // Read initialized operands only. In particular, the padding between
        // the opcode and the short operands is not part of an instruction.
        let pc = unsafe { start.add(word) };
        let op = Op::decode(unsafe { pc.cast::<u8>().read() })?;
        if op == JitEntry {
            // Respect explicit third-party compilers, including their probes.
            return None;
        }
        let form = forms::layout(op as usize);
        let end = word + form.words as usize;
        if end > words || end == word {
            return None;
        }
        let n = match form.form {
            1 | 4 | 6 | 7 | 16 => 0,
            8 => 3,
            10 | 13 | 14 | 15 | 19 => 2,
            _ => 1,
        };
        let mut args = [0; 3];
        for (i, arg) in args.iter_mut().take(n).enumerate() {
            *arg = unsafe { pc.cast::<i16>().add(i + 1).read() };
        }
        let jump = match op {
            JMP | JZ | JNZ | JS | JNS | JP | JNP | JLowZ | JLowNZ => {
                let target =
                    end.checked_add_signed(unsafe { pc.add(1).cast::<i32>().read() } as isize)?;
                if target >= words {
                    return None;
                }
                Some(target as u32)
            }
            _ => None,
        };
        instructions.push(Instruction {
            op,
            word: word as u32,
            args,
            jump,
        });
        word = end;
    }
    // An out-of-range or mid-operand branch never enters generated code.
    for target in instructions.iter().filter_map(|i| i.jump) {
        instructions
            .binary_search_by_key(&target, |i| i.word)
            .ok()?;
    }
    Some(instructions.into_boxed_slice())
}

fn executable(bytes: &[u8]) -> Option<Mmap> {
    let mut memory = memmap2::MmapMut::map_anon(bytes.len()).ok()?;
    memory.copy_from_slice(bytes);
    let memory = memory.make_exec().ok()?;
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::{
            Diagnostics::Debug::FlushInstructionCache, Threading::GetCurrentProcess,
        };
        // SAFETY: these are the exact bytes of the new RX mapping, which
        // is privately owned and has not been published to other threads.
        if unsafe {
            FlushInstructionCache(GetCurrentProcess(), memory.as_ptr().cast(), memory.len())
        } == 0
        {
            return None;
        }
    }
    Some(memory)
}

#[cold]
unsafe fn prepare(data: Ptr) -> Option<Arc<Image>> {
    let (base, length) = unsafe { sdk::array(data, sdk::CODE) };
    let words = length as usize;
    if !(6..=MAX_WORDS).contains(&words) || !unsafe { sdk::field::<Ptr>(data, sdk::JIT) }.is_null()
    {
        return None;
    }
    let shape = unsafe { decode(base.cast(), words) }?;
    let mut cache = CACHE.lock().unwrap_or_else(|err| err.into_inner());
    if let Some((previous, _)) = cache.index.get(&shape) {
        if let Some(image) = previous.upgrade() {
            return Some(image);
        }
        if let Some((_, cost)) = cache.index.remove(&shape) {
            cache.bytes -= cost;
        }
    }
    // No global lock is held on the execution path. Even when two engines
    // warm up at once, each shape consumes at most one executable mapping.
    let mut entries = vec![NO_ENTRY; words].into_boxed_slice();
    let bytes = x64::compile(&shape, &mut entries)?;
    let cost = size_of_val(&*shape) + size_of_val(&*entries) + bytes.len().next_multiple_of(4096);
    if !cache.reserve(cost) {
        return None;
    }
    let image = Arc::new(Image {
        executable: executable(&bytes)?,
        entries,
    });
    if POLICY.trace {
        eprintln!(
            "AngelScript native mapped {} words, {} bytes, {} entries",
            words,
            bytes.len(),
            image.entries.iter().filter(|&&p| p != NO_ENTRY).count()
        );
    }
    cache.bytes += cost;
    cache.index.insert(shape, (Arc::downgrade(&image), cost));
    Some(image)
}

impl Tier {
    #[cold]
    unsafe fn warm(&self, data: Ptr) -> Option<&Arc<Image>> {
        let threshold = POLICY.warmup;
        if threshold == DISABLED {
            self.code.get_or_init(|| None);
            return None;
        }
        if self.hits.fetch_add(1, Relaxed) < threshold {
            return None;
        }
        self.code.get_or_init(|| unsafe { prepare(data) }).as_ref()
    }
}

/// Execute an eligible span. A miss leaves the VM untouched. A hit writes
/// the new stack pointer and returns the exact instruction to interpret.
///
/// # Safety
/// Called only at a line cue of a live SDK-compiled function after relocation,
/// before dispatching that cue. The data, stack, frame and registers must
/// belong to the running context. Only its dispatch flag may change concurrently.
#[inline(always)]
pub unsafe fn enter(
    data: Ptr,
    pc: *mut u32,
    fp: *mut u32,
    sp: *mut u32,
    regs: Ptr,
) -> Option<*mut u32> {
    // Native instructions are emitted after the verification build's
    // arithmetic conversion. An environment variable must not bypass it.
    if cfg!(lich_verify_arithmetic) {
        return None;
    }
    let tier = unsafe { &*data.add(SDK_BYTES).cast::<Tier>() };
    let image = match tier.code.get() {
        Some(code) => code.as_ref()?,
        None => unsafe { tier.warm(data) }?,
    };
    let base = unsafe { sdk::field::<*mut u32>(data, sdk::CODE + sdk::DATA) };
    let word = unsafe { pc.offset_from_unsigned(base) };
    let offset = *image.entries.get(word)?;
    if offset == NO_ENTRY {
        return None;
    }
    let entry = image.executable.get(offset as usize..)?.as_ptr();
    // SAFETY: only x64::compile supplies offsets. The mapping stays RX
    // and live until this function's storage is released. Native spans
    // cannot call out or cause the underlying function to be unloaded.
    Some(unsafe { x64::execute(entry, fp, regs, sp, base) })
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
