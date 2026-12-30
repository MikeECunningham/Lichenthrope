// Altered Rust port of Bullet 2.89 btConvex2dShape.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
//! The child is borrowed and keeps its own virtual support, margin and
//! projection behavior. In particular the wrapper doesn't flatten inputs.
use super::*;
bt_class!("15btConvex2dShape", super::convex::INFO;23,convex::SLOTS;
0=>drop_shape,1=>free,2=>bounds,6=>scale,7=>scaling,8=>inertia,9=>name,
11=>set_margin,12=>margin,16=>support,17=>bare,19=>batch,20=>slow,21=>count,22=>direction);
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN15btConvex2dShapeC1EP13btConvexShape")]
unsafe extern "C" fn init(p: Raw, child: Raw) {
    unsafe {
        store(p, 0, VIRTUALS);
        store(p, 8, 18i32);
        store(p, 16, null_mut::<c_void>());
        store(p, 24, -1i32);
        store(p, 32, child);
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN15btConvex2dShapeC2EP13btConvexShape")]
unsafe extern "C" fn init_base(p: Raw, child: Raw) {
    unsafe { init(p, child) }
}

unsafe extern "C" fn free(p: Raw) {
    unsafe { dispose(p) }
}
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN15btConvex2dShapeD1Ev"))]
extern "C" fn drop_shape(_: Raw) {}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN15btConvex2dShapeD2Ev")]
extern "C" fn drop_base(_: Raw) {}
extern "C" fn name(_: Object) -> Name {
    c"Convex2dShape".as_ptr()
}
macro_rules! forward {
 ($export:literal,$slot:literal,$name:ident($($a:ident:$ty:ty),*) -> $result:ty) => {
    #[unsafe(export_name=$export)]
    unsafe extern "C" fn $name(p:Object,$($a:$ty),*) -> $result{
      unsafe {
        let child=read::<Object>(p,32);
        method::<extern "C" fn(Object,$($ty),*) -> $result>(child,$slot)(child,$($a),*)
      }
    }
 };
}
forward!(
    "_ZN15btConvex2dShape15setLocalScalingERK9btVector3",
    6,
    scale(v: &Vector) -> ()
);
forward!(
    "_ZN15btConvex2dShape9setMarginEf",
    11,
    set_margin(m: f32) -> ()
);
forward!(
    "_ZNK15btConvex2dShape11getAabbSlowERK11btTransformR9btVector3S4_",
    20,
    slow(t: &Transform, a: *mut Vector, b: *mut Vector) -> ()
);
forward!("_ZNK15btConvex2dShape15getLocalScalingEv",7,scaling()->*const Vector);
forward!(
    "_ZNK15btConvex2dShape21calculateLocalInertiaEfR9btVector3",
    8,
    inertia(m: f32, v: *mut Vector) -> ()
);
forward!(
    "_ZNK15btConvex2dShape24localGetSupportingVertexERK9btVector3",
    16,
    support(v: &Vector) -> Vector
);
forward!(
    "_ZNK15btConvex2dShape32getPreferredPenetrationDirectionEiR9btVector3",
    22,
    direction(i: i32, v: *mut Vector) -> ()
);
forward!("_ZNK15btConvex2dShape36getNumPreferredPenetrationDirectionsEv",21,count()->i32);
forward!(
    "_ZNK15btConvex2dShape37localGetSupportingVertexWithoutMarginERK9btVector3",
    17,
    bare(v: &Vector) -> Vector
);
forward!(
    "_ZNK15btConvex2dShape49batchedUnitVectorGetSupportingVertexWithoutMarginEPK9btVector3PS0_i",
    19,
    batch(v: *const Vector, out: *mut Vector, n: i32) -> ()
);
forward!(
    "_ZNK15btConvex2dShape7getAabbERK11btTransformR9btVector3S4_",
    2,
    bounds(t: &Transform, a: *mut Vector, b: *mut Vector) -> ()
);
forward!("_ZNK15btConvex2dShape9getMarginEv",12,margin()->f32);
