//! C++ method names for the standalone comparison only.
//! The shipping game registers the Rust callbacks directly.
use crate::{EngineText as Text, Ptr, movement::Vec3};
#[path = "../../src/attack_script.rs"]
mod getter;
use getter::Getter;

unsafe extern "C" {
    #[link_name = "lich_attack_reference"]
    fn reference(r: Ptr);
    fn lich_attack_load(r: Ptr, data: *const u8, n: usize);
    #[link_name = "lich_attack_delete"]
    fn delete(p: Ptr);
    fn lich_attack_new() -> Ptr;
    fn lich_register_attack(ctx: Ptr);
}
unsafe fn open(r: Ptr, bytes: &[u8]) {
    unsafe { lich_attack_load(r, bytes.as_ptr(), bytes.len()) }
}
// The reference implementation owns assignment and destruction.
fn release_asset(_: Ptr) {
    unreachable!()
}
fn assign_asset(_: Ptr, _: Ptr) {
    unreachable!()
}

#[unsafe(export_name = "_ZN18AttackScriptGetterC1Ev")]
unsafe extern "C" fn init(out: Ptr) {
    unsafe { getter::init(out) }
}
#[unsafe(export_name = "_ZN18AttackScriptGetterC2Ev")]
unsafe extern "C" fn base(out: Ptr) {
    unsafe { getter::init(out) }
}
#[unsafe(export_name = "_Z26AttackScriptGetter_Factoryv")]
unsafe extern "C" fn new_getter() -> Ptr {
    unsafe { lich_attack_new() }
}
#[unsafe(export_name = "_Z24AttachAttackScriptGetterP9ASContext")]
unsafe extern "C" fn register(ctx: Ptr) {
    unsafe { lich_register_attack(ctx) }
}
#[unsafe(export_name = "_ZN18AttackScriptGetter6AddRefEv")]
extern "C" fn retain(this: &mut Getter) {
    getter::retain(this)
}
#[unsafe(export_name = "_ZN18AttackScriptGetter10ReleaseRefEv")]
unsafe extern "C" fn release(this: *mut Getter) {
    unsafe { getter::release(this) }
}
#[unsafe(export_name = "_ZN18AttackScriptGetter4LoadENSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE")]
unsafe extern "C" fn load(out: Ptr, path: &Text) -> bool {
    unsafe { getter::load(out, path.bytes()) }
}
#[unsafe(export_name = "_ZN18AttackScriptGetter7GetPathB5cxx11Ev")]
unsafe extern "C" fn path(out: *mut crate::text::ScriptText, this: &Getter) -> *mut crate::text::ScriptText {
    unsafe { getter::path(out, this) }
}
#[unsafe(export_name = "_ZN18AttackScriptGetter15GetReactionPathB5cxx11Ev")]
unsafe extern "C" fn reaction(out: *mut crate::text::ScriptText, this: &Getter) -> *mut crate::text::ScriptText {
    unsafe { getter::reaction(out, this) }
}
#[unsafe(export_name = "_ZN18AttackScriptGetter12GetImpactDirEv")]
extern "C" fn impact(this: &Getter) -> Vec3 {
    getter::impact(this)
}
#[unsafe(export_name = "_ZN18AttackScriptGetter7IsThrowEv")]
extern "C" fn is_throw(this: &Getter) -> i32 {
    getter::is_throw(this)
}
#[unsafe(export_name = "_ZN18AttackScriptGetter11GetMirroredEv")]
extern "C" fn mirrored(this: &Getter) -> i32 {
    getter::mirrored(this)
}
#[unsafe(export_name = "_ZN18AttackScriptGetter20GetUnblockedAnimPathB5cxx11Ev")]
unsafe extern "C" fn unblocked(out: *mut crate::text::ScriptText, this: &Getter) -> *mut crate::text::ScriptText {
    unsafe { getter::unblocked(out, this) }
}
#[unsafe(export_name = "_ZN18AttackScriptGetter18GetBlockedAnimPathB5cxx11Ev")]
unsafe extern "C" fn blocked(out: *mut crate::text::ScriptText, this: &Getter) -> *mut crate::text::ScriptText {
    unsafe { getter::blocked(out, this) }
}
#[unsafe(export_name = "_ZN18AttackScriptGetter16GetThrowAnimPathB5cxx11Ev")]
unsafe extern "C" fn throw(out: *mut crate::text::ScriptText, this: &Getter) -> *mut crate::text::ScriptText {
    unsafe { getter::throw(out, this) }
}
#[unsafe(export_name = "_ZN18AttackScriptGetter17GetThrownAnimPathB5cxx11Ev")]
unsafe extern "C" fn thrown(out: *mut crate::text::ScriptText, this: &Getter) -> *mut crate::text::ScriptText {
    unsafe { getter::thrown(out, this) }
}
#[unsafe(export_name = "_ZN18AttackScriptGetter24GetThrownCounterAnimPathB5cxx11Ev")]
unsafe extern "C" fn counter(out: *mut crate::text::ScriptText, this: &Getter) -> *mut crate::text::ScriptText {
    unsafe { getter::counter(out, this) }
}
#[unsafe(export_name = "_ZN18AttackScriptGetter10GetSpecialB5cxx11Ev")]
unsafe extern "C" fn special(out: *mut crate::text::ScriptText, this: &Getter) -> *mut crate::text::ScriptText {
    unsafe { getter::special(out, this) }
}
#[unsafe(export_name = "_ZN18AttackScriptGetter12GetAlternateB5cxx11Ev")]
unsafe extern "C" fn alternate(out: *mut crate::text::ScriptText, this: &Getter) -> *mut crate::text::ScriptText {
    unsafe { getter::alternate(out, this) }
}
#[unsafe(export_name = "_ZN18AttackScriptGetter16GetMaterialEventB5cxx11Ev")]
unsafe extern "C" fn material(out: *mut crate::text::ScriptText, this: &Getter) -> *mut crate::text::ScriptText {
    unsafe { getter::material(out, this) }
}
#[unsafe(export_name = "_ZN18AttackScriptGetter9GetHeightEv")]
extern "C" fn height(this: &Getter) -> i32 {
    getter::height(this)
}
#[unsafe(export_name = "_ZN18AttackScriptGetter12GetDirectionEv")]
extern "C" fn direction(this: &Getter) -> i32 {
    getter::direction(this)
}
#[unsafe(export_name = "_ZN18AttackScriptGetter13GetSwapStanceEv")]
extern "C" fn swap(this: &Getter) -> i32 {
    getter::swap(this)
}
#[unsafe(export_name = "_ZN18AttackScriptGetter20GetSwapStanceBlockedEv")]
extern "C" fn blocked_swap(this: &Getter) -> i32 {
    getter::blocked_swap(this)
}
#[unsafe(export_name = "_ZN18AttackScriptGetter14GetUnblockableEv")]
extern "C" fn unblockable(this: &Getter) -> i32 {
    getter::unblockable(this)
}
#[unsafe(export_name = "_ZN18AttackScriptGetter19GetFleshUnblockableEv")]
extern "C" fn flesh(this: &Getter) -> i32 {
    getter::flesh(this)
}
#[unsafe(export_name = "_ZN18AttackScriptGetter9GetMobileEv")]
extern "C" fn mobile(this: &Getter) -> i32 {
    getter::mobile(this)
}
#[unsafe(export_name = "_ZN18AttackScriptGetter10GetAsLayerEv")]
extern "C" fn layer(this: &Getter) -> i32 {
    getter::layer(this)
}
#[unsafe(export_name = "_ZN18AttackScriptGetter15GetCutPlaneTypeEv")]
extern "C" fn cut_type(this: &Getter) -> i32 {
    getter::cut_type(this)
}
#[unsafe(export_name = "_ZN18AttackScriptGetter14GetStabDirTypeEv")]
extern "C" fn stab_type(this: &Getter) -> i32 {
    getter::stab_type(this)
}
#[unsafe(export_name = "_ZN18AttackScriptGetter11GetCutPlaneEv")]
extern "C" fn cut(this: &Getter) -> Vec3 {
    getter::cut(this)
}
#[unsafe(export_name = "_ZN18AttackScriptGetter10GetStabDirEv")]
extern "C" fn stab(this: &Getter) -> Vec3 {
    getter::stab(this)
}
#[unsafe(export_name = "_ZN18AttackScriptGetter11HasCutPlaneEv")]
extern "C" fn has_cut(this: &Getter) -> bool {
    getter::has_cut(this)
}
#[unsafe(export_name = "_ZN18AttackScriptGetter10HasStabDirEv")]
extern "C" fn has_stab(this: &Getter) -> bool {
    getter::has_stab(this)
}
#[unsafe(export_name = "_ZN18AttackScriptGetter14GetBlockDamageEv")]
extern "C" fn block(this: &Getter) -> f32 {
    getter::block(this)
}
#[unsafe(export_name = "_ZN18AttackScriptGetter14GetSharpDamageEv")]
extern "C" fn sharp(this: &Getter) -> f32 {
    getter::sharp(this)
}
#[unsafe(export_name = "_ZN18AttackScriptGetter9GetDamageEv")]
extern "C" fn damage(this: &Getter) -> f32 {
    getter::damage(this)
}
#[unsafe(export_name = "_ZN18AttackScriptGetter8GetForceEv")]
extern "C" fn force(this: &Getter) -> f32 {
    getter::force(this)
}
