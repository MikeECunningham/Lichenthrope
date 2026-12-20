//! AngelScript 2.32 uses conservative upper bounds for powers, including
//! some bases below the mathematical overflow threshold. Keep the compiler
//! and interpreter in agreement. Adapted from as_context.cpp, see LICENSE.
pub(super) const UNSIGNED64: [u64; 64] = [
    0, 0, 3037000499, 2097152, 55108, 6208, 1448, 511, 234, 128, 78, 52, 38, 28, 22, 18, 15, 13,
    11, 9, 8, 8, 7, 6, 6, 5, 5, 5, 4, 4, 4, 4, 3, 3, 3, 3, 3, 3, 3, 3, 2, 2, 2, 2, 2, 2, 2, 2, 2,
    2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
];
pub(super) const SIGNED64: [u64; 64] = [
    0, 0, 2147483647, 1664510, 46340, 5404, 1290, 463, 215, 118, 73, 49, 35, 27, 21, 17, 14, 12,
    10, 9, 8, 7, 7, 6, 5, 5, 5, 4, 4, 4, 4, 4, 3, 3, 3, 3, 3, 3, 3, 3, 2, 2, 2, 2, 2, 2, 2, 2, 2,
    2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1,
];
pub(super) const UNSIGNED32: [u64; 32] = [
    0, 0, 65535, 1625, 255, 84, 40, 23, 15, 11, 9, 7, 6, 5, 4, 4, 3, 3, 3, 3, 3, 2, 2, 2, 2, 2, 2,
    2, 2, 2, 2, 2,
];
pub(super) const SIGNED32: [u64; 32] = [
    0, 0, 46340, 1290, 215, 73, 35, 21, 14, 10, 8, 7, 5, 5, 4, 4, 3, 3, 3, 3, 2, 2, 2, 2, 2, 2, 2,
    2, 2, 2, 2, 1,
];
