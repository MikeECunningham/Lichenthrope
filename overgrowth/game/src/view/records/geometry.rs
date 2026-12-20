//! Storage shared between the mesh pipeline, skeletal pose and collision
//! queries. A borrowed body or half-edge pointer is a link, not ownership.
use super::online::Identity;
use crate::view::{
    element::Ops,
    nodes::{
        Array, Byte, DefaultBits, Int, On, Plain, Point, Text, Unassigned, Word, elements, record,
    },
};
type One = DefaultBits<{ 1f32.to_bits() }>;
record!(Quaternion,16,{xyz:Point,w:One});
record!(Bone,112,{
    index:Int,body:Word,collision_body:Word,scale:One,
    position:Point,rotation:Identity,mass:Int,
});
record!(Joint,112,{
    kind:Int,joint:Word,fixed:Word,fixed_enabled:On,bodies:Plain<[u64;2]>,
    stops:Plain<[u32;6]>,angle:Int,axis_a:Point,axis_b:Point,anchor:Point,
});
record!(NetworkBone,64,{
    scale:Int,t0:Point,t1:Point,q0:Quaternion,q1:Quaternion,model_scale:Int,
});
record!(Effect,72,{label:Text,location:Point,scale:Point,rotation:Quaternion});
record!(Ribbon,32,{position:Point,color:Quaternion,width:Int});
record!(Collision,48,{hit:Byte,object:Word,part:Unassigned,normal:Point,at:Point});
record!(Walker,40,{edge:Unassigned,triangle:Int,last_triangle:Int,position:Point,amount:Int,delay:Int,drip:Byte,kind:Int});
record!(WeaponLine,96,{material:Text,start:Text,end:Text});
record!(Uniform,72,{kind:Int,name:Text,data:Array<4>,individual:Byte});
record!(Event,40,{bone:Int,name:Text});
record!(Morph,40,{label:Text,steps:Int});
record!(MorphRange,56,{label:Text,start:Point,end:Point});
pub(crate) const BONES: Ops = elements::<Bone>();
pub(crate) const JOINTS: Ops = elements::<Joint>();
pub(crate) const POSES: Ops = elements::<NetworkBone>();
pub(crate) const EFFECTS: Ops = elements::<Effect>();
pub(crate) const RIBBON: Ops = elements::<Ribbon>();
pub(crate) const COLLISIONS: Ops = elements::<Collision>();
pub(crate) const WALKERS: Ops = elements::<Walker>();
pub(crate) const WEAPON_LINES: Ops = elements::<WeaponLine>();
pub(crate) const UNIFORMS: Ops = elements::<Uniform>();
pub(crate) const EVENTS: Ops = elements::<Event>();
pub(crate) const MORPHS: Ops = elements::<Morph>();
pub(crate) const MORPH_RANGES: Ops = elements::<MorphRange>();

// These aggregate types own no allocations. The engine header checks
// the stride beside each use. Pointers inside these values are borrowed.
pub(crate) const BATCH_VERTEX: Ops = Ops::plain(64);
pub(crate) const BLOOD_SURFACE_CUT_LINE: Ops = Ops::plain(16);
pub(crate) const BONE: Ops = Ops::plain(24);
pub(crate) const BONE_INFO: Ops = Ops::plain(8);
pub(crate) const CHARACTER_INFO: Ops = Ops::plain(36);
pub(crate) const COLLISION_SORTABLE: Ops = Ops::plain(8);
pub(crate) const DETAIL_INSTANCE: Ops = Ops::plain(16);
pub(crate) const DETAIL_OBJECT_SURFACE_DRAW_CALL: Ops = Ops::plain(24);
pub(crate) const DISTANCE_SORTER: Ops = Ops::plain(8);
pub(crate) const DYNAMIC_LIGHT: Ops = Ops::plain(32);
pub(crate) const EDGE_SORTABLE: Ops = Ops::plain(12);
pub(crate) const HALF_EDGE: Ops = Ops::plain(64);
pub(crate) const LABELED_EDGE: Ops = Ops::plain(48);
pub(crate) const LICH_PARTICLE_DRAW: Ops = Ops::plain(24);
pub(crate) const LIGHT_PROBE: Ops = Ops::plain(164);
pub(crate) const LIGHT_PROBE_UPDATE_ENTRY: Ops = Ops::plain(8);
pub(crate) const MERGE_DIST: Ops = Ops::plain(16);
pub(crate) const MOVEMENT_OBJECT_OCCLUSION_QUERY: Ops = Ops::plain(12);
pub(crate) const MOVEMENT_OBJECT_OCCLUSION_STATE: Ops = Ops::plain(8);
pub(crate) const NAV_MESH_CONNECTION_DATA: Ops = Ops::plain(12);
pub(crate) const OCC_QUERY: Ops = Ops::plain(8);
pub(crate) const PATH_CONNECTION: Ops = Ops::plain(8);
pub(crate) const SHADOW_CACHE_OBJECT_LIGHT_BOUNDS: Ops = Ops::plain(20);
pub(crate) const TEX_SORT: Ops = Ops::plain(16);
pub(crate) const TRI_INTERSECT_INFO: Ops = Ops::plain(80);
pub(crate) const TRIANGLE_EDGE: Ops = Ops::plain(12);
pub(crate) const TRIANGLE_POINT: Ops = Ops::plain(104);
pub(crate) const TRIANGLE_POINT_SIDE: Ops = Ops::plain(4);
pub(crate) const VERT_SORT: Ops = Ops::plain(20);
pub(crate) const VERT_SORTABLE: Ops = Ops::plain(16);
pub(crate) const VERT_SORTER: Ops = Ops::plain(32);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::nodes::Field;
    #[test]
    fn growing_a_rig_starts_with_identity_basis_and_enabled_fixed_constraint() {
        unsafe {
            let mut dst = [0u64; 14];
            let p = dst.as_mut_ptr().cast::<u8>();
            Bone::init(p);
            assert_eq!(p.add(24).cast::<f32>().read(), 1.);
            for i in 0..16 {
                assert_eq!(
                    p.add(40 + i * 4).cast::<f32>().read(),
                    if i % 5 == 0 { 1. } else { 0. }
                );
            }
            Joint::init(p);
            assert_eq!(p.add(24).read(), 1);
            assert!(p.add(16).cast::<crate::Ptr>().read().is_null());
            NetworkBone::init(p);
            for start in [28, 44] {
                let q = p.add(start).cast::<[f32; 4]>().read();
                assert_eq!(q, [0., 0., 0., 1.]);
            }
        }
    }
}
