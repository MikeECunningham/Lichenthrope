mod bake;
mod bake_io;
pub(crate) mod input_geom;
mod inspector;
pub(crate) mod mesh_loader_obj;
pub(crate) mod navmesh;
pub(crate) mod navmeshparameters;
pub(crate) mod pathfind;
pub(crate) mod recast_dump;
pub(crate) mod sample;
pub(crate) mod sample_interfaces;
pub(crate) mod tilemesh;
pub(crate) mod tilemeshtestertool;
mod voxel_preview;

// DetourStatus.h combines a status bit with optional detail flags.
pub(crate) fn failed(status: u32) -> bool {
    status & (1 << 31) != 0
}
pub(crate) fn succeeded(status: u32) -> bool {
    status & (1 << 30) != 0
}
pub(crate) fn in_progress(status: u32) -> bool {
    status & (1 << 29) != 0
}

#[test]
fn detour_status_preserves_detail_flags() {
    assert!(failed(0x80000040));
    assert!(succeeded(0x40000010));
    assert!(in_progress(0x20000008));
    assert!(!succeeded(0x20000001));
    assert!(!failed(0x40000040));
}
