//! Port of Utility/pcg_basic.cpp (Melissa O'Neill, 2014, Apache-2.0)
//! and Threading/rand.cpp (Wolfire Games LLC, 2022, Apache-2.0).
//! Reproduce the output of Overdone's Linux release, including its
//! narrowing of the previous state before the multiply. That also means
//! only five output bits survive. A canonical PCG changes sound selection.
use std::sync::Mutex;
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Stream {
    state: u64,
    inc: u64,
}
#[cfg(not(lich_client))]
static GLOBAL: Mutex<Stream> = Mutex::new(Stream {
    state: 0x853c49e6748fea9b,
    inc: 0xda3e39cb94b95bdb,
});
static WORKER: Mutex<Stream> = Mutex::new(Stream { state: 0, inc: 0 });
impl Stream {
    pub(crate) fn seeded(seed: u64, seq: u64) -> Self {
        let mut stream = Self::default();
        stream.seed(seed, seq);
        stream
    }
    pub(crate) fn next(&mut self) -> u32 {
        let old = self.state as u32;
        self.state = u64::from(old)
            .wrapping_mul(6364136223846793005)
            .wrapping_add(self.inc);
        ((old >> 18) ^ old) >> 27
    }
    fn seed(&mut self, seed: u64, seq: u64) {
        self.state = 0;
        self.inc = (seq << 1) | 1;
        self.next();
        self.state = self.state.wrapping_add(seed);
        self.next();
    }
    fn bounded(&mut self, bound: u32) -> u32 {
        if bound == 0 {
            return 0;
        }
        let threshold = bound.wrapping_neg() % bound;
        // The native loop cannot terminate when its threshold exceeds 31.
        // No core caller uses that case. Consume one draw instead of hanging.
        loop {
            let word = self.next();
            if word >= threshold || threshold > 31 {
                return word % bound;
            }
        }
    }
}
fn lock(m: &Mutex<Stream>) -> std::sync::MutexGuard<'_, Stream> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
#[cfg(not(lich_client))]
#[unsafe(no_mangle)]
extern "C" fn pcg32_srandom_r(s: &mut Stream, seed: u64, seq: u64) {
    s.seed(seed, seq)
}
#[cfg(not(lich_client))]
#[unsafe(no_mangle)]
extern "C" fn pcg32_srandom(seed: u64, seq: u64) {
    lock(&GLOBAL).seed(seed, seq)
}
#[cfg(not(lich_client))]
#[unsafe(no_mangle)]
extern "C" fn pcg32_random_r(s: &mut Stream) -> u32 {
    s.next()
}
#[cfg(not(lich_client))]
#[unsafe(no_mangle)]
extern "C" fn pcg32_random() -> u32 {
    lock(&GLOBAL).next()
}
#[cfg(not(lich_client))]
#[unsafe(no_mangle)]
extern "C" fn pcg32_boundedrand_r(s: &mut Stream, bound: u32) -> u32 {
    s.bounded(bound)
}
#[cfg(not(lich_client))]
#[unsafe(no_mangle)]
extern "C" fn pcg32_boundedrand(bound: u32) -> u32 {
    lock(&GLOBAL).bounded(bound)
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z12rand_ts_seedj"))]
pub(crate) extern "C" fn seed_thread(seed: u32) {
    lock(&WORKER).seed(seed.into(), seed.into())
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z7rand_tsv"))]
extern "C" fn thread_draw() -> u32 {
    lock(&WORKER).next()
}

#[test]
fn pcg_bounds_include_previously_impossible_thresholds() {
    let mut s = Stream::default();
    s.seed(0xdeadbeef, 0xfacefeed);
    for bound in [0, 1, 11, 16, 17, 97, 1000, u32::MAX] {
        for _ in 0..100 {
            assert!(s.bounded(bound) < bound.max(1))
        }
    }
}
