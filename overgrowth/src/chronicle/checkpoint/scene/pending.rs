//! Jobs and scene queries that survive a fixed tick. Restore only gameplay
//! fields. Device handles, connected peers and sockets stay with the session.
use super::{Archive, AttackBinding, Coop, Handle, QueryWorld, Result, Route, table};
use std::collections::BTreeMap;

// Local presentation must rewind without entering the cross-peer rule hash.
pub(super) fn spectator(a: &mut Archive) -> Result<()> {
    unsafe {
        let ptr = lichenthrope_game::online_service();
        if ptr.is_null() {
            return Err("missing spectator state");
        }
        let o = Coop::get(ptr);
        // Spectating sets the camera twice, smoothing from the previous
        // follow position. Restoring only the camera would pull a future
        // centre into the next tick, even with exactly the same target.
        a.text(&mut *o.spectate_name)?;
        read!(
            a,
            o,
            spectate_target,
            spectate_next,
            spectate_previous,
            spectate_center,
            spectate_distance
        );
        Ok(())
    }
}

pub(in super::super) fn coop(a: &mut Archive) -> Result<()> {
    // The predicted run may already have drained every queue.
    unsafe {
        let ptr = lichenthrope_game::online_service();
        if ptr.is_null() {
            return Err("missing cooperative state");
        }
        let o = Coop::get(ptr);
        table::revives(o.pending_revives, a)?;
        read!(
            a,
            o,
            coop_all_down_ms,
            coop_restart_avatar,
            coop_restart_peer,
            coop_lost_since_ms,
            coop_regroup_pending,
            coop_regroup_ready,
            coop_regroup_anchor,
            coop_regroup_next_ms,
            coop_cutscene,
            coop_campaign,
            last_safe_ground_ms
        );
        a.text(&mut *o.coop_campaign_for)?;
        o.coop_hidden.flat(a)?;
        table::regroup(o.coop_regroup_waiting, a)?;
        table::safe_ground(o.last_safe_ground, a)?;
        table::cutscene(o.coop_cutscene_players, a)
    }
}

pub(in super::super) unsafe fn nav(a: &mut Archive, p: Handle) -> Result<()> {
    let route = unsafe { Route::get(p) };
    route.waypoints.flat(a)?;
    route.flags.flat(a)?;
    read!(a, route, success);
    Ok(())
}
pub(in super::super) unsafe fn attack(a: &mut Archive, p: Handle) -> Result<()> {
    unsafe {
        let binding = AttackBinding::get(p);
        // The script key includes the mirror suffix. Rebind through the
        // actual loader rather than serializing a cached asset address.
        let key = a.blob((*binding.path).bytes())?;
        if a.loading() {
            table::rebind_attack(p, binding.asset, &key)?;
            if key.is_empty() {
                (*binding.path).set(&[]);
                if binding.mirror.bytes != 1 {
                    return Err("wrong reflection flag size");
                }
                binding.mirror.ptr.cast::<u8>().write(0);
            }
        }
        Ok(())
    }
}

const SIGHT: &[u8] = b"CharacterFOVHull";
const MAX_POINTS: usize = 1 << 20;
type Points = Vec<[f32; 3]>;
fn read_hulls(a: &mut Archive) -> Result<BTreeMap<Vec<u8>, Points>> {
    let n = a.size(0, 1 << 16)?;
    let mut hulls = BTreeMap::new();
    for _ in 0..n {
        let key = a.blob(&[])?;
        if !key.starts_with(SIGHT) || hulls.last_key_value().is_some_and(|(k, _)| k >= &key) {
            return Err("invalid sight hull key");
        }
        let count = a.size(0, MAX_POINTS)?;
        let mut points = vec![[0f32; 3]; count];
        if count > 0 {
            unsafe { a.field(points.as_mut_ptr().cast(), count * size_of::<[f32; 3]>())? };
            if points.iter().flatten().any(|v| !v.is_finite()) {
                return Err("invalid sight hull vertex");
            }
        }
        hulls.insert(key, points);
    }
    Ok(hulls)
}
pub(super) unsafe fn hulls(a: &mut Archive, world: Handle) -> Result<()> {
    // Only transient sight queries belong to the timeline. Do not touch
    // cached static shapes used by installed bodies in the same world.
    unsafe {
        let current = table::hulls(QueryWorld::get(world).hulls, SIGHT)?;
        if a.loading() {
            let restored = read_hulls(a)?;
            for (key, shape) in current {
                if !restored.contains_key(&key) {
                    table::remove_hull(world, &key, shape);
                }
            }
            for (key, points) in restored {
                table::create_hull(world, &key, &points);
            }
        } else {
            a.size(current.len(), 1 << 16)?;
            for (key, shape) in current {
                a.blob(&key)?;
                let (data, n) = crate::physics::game::unscaled_hull_points(shape.cast());
                if n < 0 || (n > 0 && data.is_null()) {
                    return Err("missing sight hull points");
                }
                a.size(n as usize, MAX_POINTS)?;
                // Bullet aligns these vectors to 16 bytes. Only xyz matters.
                for i in 0..n as usize {
                    for v in data.add(i).cast::<[f32; 3]>().read() {
                        a.data(&mut v.to_le_bytes())?;
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn encoded(names: &[&[u8]], z: f32) -> Archive {
        let mut a = Archive::default();
        a.word(names.len() as u32).unwrap();
        for name in names {
            a.blob(name).unwrap();
            a.word(1).unwrap();
            for v in [1.0f32, -3.25, z] {
                a.data(&mut v.to_le_bytes()).unwrap()
            }
        }
        a.reading = true;
        a.cursor = 0;
        a
    }

    #[test]
    fn sight_points_are_xyz_and_not_padded_bullet_vectors() {
        let name = b"CharacterFOVHull1";
        let mut a = encoded(&[name], 0.25);
        assert_eq!(read_hulls(&mut a).unwrap()[&name[..]], [[1., -3.25, 0.25]]);
        assert_eq!(a.cursor, a.bytes.len());
    }
    #[test]
    fn restore_cannot_replace_authored_physics_shapes() {
        let mut a = encoded(&[b"level-cache"], 0.);
        assert!(read_hulls(&mut a).is_err());
        assert!(read_hulls(&mut encoded(&[SIGHT, SIGHT], 1.)).is_err());
        assert!(read_hulls(&mut encoded(&[SIGHT], f32::NAN)).is_err());
        let mut a = encoded(&[SIGHT], 1.);
        a.bytes.pop();
        assert!(read_hulls(&mut a).is_err());
    }
}
