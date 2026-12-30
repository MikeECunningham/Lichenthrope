// Adapt the reference C++ constructors and hidden string return pointer
// here. The client passes pointers to Rust functions directly.
use super::*;

unsafe extern "C" {
    #[link_name = "pcg32_random_r"]
    pub(super) fn draw(seed: Ptr) -> u32;
}
#[unsafe(export_name = "_ZN13SoundPlayInfoC1Ev")]
unsafe extern "C" fn make(dst: Ptr) {
    unsafe { sound(dst) }
}
#[unsafe(export_name = "_ZN13SoundPlayInfoC2Ev")]
unsafe extern "C" fn base(dst: Ptr) {
    unsafe { sound(dst) }
}
#[unsafe(export_name = "_ZN18SoundGroupPlayInfoC1ERK10SoundGroupRK4vec3")]
unsafe extern "C" fn make_group(dst: Ptr, asset: Ptr, pos: Ptr) {
    unsafe { group(dst, asset, pos) }
}
#[unsafe(export_name = "_ZN18SoundGroupPlayInfoC2ERK10SoundGroupRK4vec3")]
unsafe extern "C" fn base_group(dst: Ptr, asset: Ptr, pos: Ptr) {
    unsafe { group(dst, asset, pos) }
}
#[unsafe(export_name = "_ZN18SoundGroupPlayInfo14SetNumVariantsEi")]
extern "C" fn set_count(s: &mut Group, n: i32) {
    s.variants = n;
}
#[unsafe(export_name = "_ZNK18SoundGroupPlayInfo7GetPathB5cxx11Ev")]
unsafe extern "C" fn get(s: Ptr) -> Ptr {
    unsafe { get_path(s) }
}
#[unsafe(export_name = "_ZN18SoundGroupPlayInfo26GetARandomOrderedSoundPathB5cxx11EP19pcg_state_setseq_64")]
unsafe extern "C" fn pick(dst: Ptr, group: Ptr, seed: Ptr) -> Ptr {
    unsafe { choose_path(dst, group, seed) }
    dst
}
