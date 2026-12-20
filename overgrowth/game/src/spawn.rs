//! Competitive spawn and map pickup placement (Overdone, Apache-2.0).
//! Candidates, tie ordering and retry windows live here. Only ray, navigation
//! and occupancy queries need access to the live scene.
use lichenthrope_physics::physics::scalar;
use std::ffi::{CStr, CString};

pub(crate) type Point = [f32; 3];

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub(crate) struct Field {
    pos: Point,
    radius: f32,
    friendly: bool,
    base: bool,
    contested: bool,
}
const _: () = assert!(size_of::<Field>() == 20);

// The optional upstream unit-test fixture imports these three query symbols.
#[unsafe(export_name = "lich_horizontal")]
pub(crate) extern "C" fn horizontal(a: &Point, b: &Point) -> f32 {
    libm::hypot(f64::from(a[0] - b[0]), f64::from(a[2] - b[2])) as f32
}

pub(crate) fn distance_sq(a: Point, b: Point) -> f32 {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    d[0] * d[0] + d[1] * d[1] + d[2] * d[2]
}
pub(crate) fn mark(fields: &mut [Field]) {
    for i in 0..fields.len() {
        let ally = fields[i];
        if ally.friendly && !ally.base {
            fields[i].contested = fields.iter().any(|other| {
                !other.friendly
                    && !other.base
                    && horizontal(&ally.pos, &other.pos) <= ally.radius + other.radius
            });
        }
    }
}

pub(crate) fn score(p: Point, origin: Point, fields: &[Field]) -> f32 {
    let mut friendly = 0f32;
    let mut nearest = 40f32;
    for f in fields {
        let d = horizontal(&f.pos, &p);
        if f.contested || !f.friendly {
            if d <= f.radius {
                return f32::NEG_INFINITY;
            }
            if !f.contested {
                nearest = nearest.min(d - f.radius)
            }
        } else {
            if !f.base && scalar::sqrt(distance_sq(p, f.pos)) < 1.4 {
                return f32::NEG_INFINITY;
            }
            let closeness = if f.base { d } else { (d - 3.).abs() };
            let mut attraction = 30. - 0.9 * closeness;
            if d < f.radius {
                attraction += if f.base { 60. } else { 80. };
            }
            friendly = friendly.max(attraction);
        }
    }
    friendly + 0.5 * nearest - 0.09 * horizontal(&origin, &p)
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_contested(ptr: *mut Field, len: usize) {
    if len > 0 {
        // SAFETY: mutable vector belongs to this search, no C++ callbacks.
        mark(unsafe { std::slice::from_raw_parts_mut(ptr, len) });
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_spawn_score(
    point: &Point,
    origin: &Point,
    fields: *const Field,
    n: usize,
) -> f32 {
    // SAFETY: the adapter lends the complete field buffer during scoring.
    let fields = if n == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(fields, n) }
    };
    score(*point, *origin, fields)
}

fn on_ring(p: Point, angle: f32, r: f32) -> Point {
    [
        p[0] + scalar::cos(angle) * r,
        p[1],
        p[2] + scalar::sin(angle) * r,
    ]
}

pub(crate) struct Search<'a> {
    pub(crate) origin: Point,
    pub(crate) anchors: &'a [Point],
    pub(crate) bases: usize,
    pub(crate) fields: &'a [Field],
    pub(crate) seat: i32,
    pub(crate) searches: i32,
}
impl Search<'_> {
    fn valid_height(&self, p: Point) -> bool {
        self.bases == 0
            || self.anchors[..self.bases]
                .iter()
                .any(|a| (p[1] - a[1]).abs() <= 4.)
    }
    #[allow(clippy::approx_constant)] // Preserve the map planner's rounded increments.
    fn ranked(&self) -> Vec<Point> {
        let mut candidates = Vec::with_capacity(self.anchors.len() * 49 + self.fields.len() * 12);
        let mut consider = |p| {
            if !self.valid_height(p) {
                return;
            }
            let s = score(p, self.origin, self.fields);
            if s.is_finite() {
                candidates.push((s, p))
            }
        };
        let phase = (self.searches % 12) as f32 * 0.21 + (self.seat % 5) as f32 * 0.17;
        for &a in self.anchors {
            consider(a);
            for r in [3., 7.5, 12., 20., 32., 48.] {
                for i in 0..8 {
                    consider(on_ring(a, i as f32 * 0.7853982 + phase, r));
                }
            }
        }
        for f in self.fields.iter().filter(|f| !f.friendly) {
            for i in 0..12 {
                consider(on_ring(f.pos, i as f32 * 0.523599 + phase, f.radius + 2.));
            }
        }
        // Equal scores must preserve authored anchor and traversal order.
        candidates.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
        candidates.into_iter().map(|(_, p)| p).collect()
    }
    pub(crate) fn find(
        &self,
        mut project: impl FnMut(Point) -> Option<Point>,
        mut reachable: impl FnMut(Point) -> bool,
    ) -> Option<Point> {
        if self.anchors.is_empty() || self.bases > self.anchors.len() || self.searches < 0 {
            return None;
        }
        let ranked = self.ranked();
        let count = ranked.len().min(96);
        for i in 0..count {
            let index = (self.searches as usize * count + i) % ranked.len();
            let Some(p) = project(ranked[index]) else {
                continue;
            };
            // Physics can slide an apparently safe probe into a contested
            // field, or project a cliff-top point onto the valley below.
            if self.valid_height(p)
                && score(p, self.origin, self.fields).is_finite()
                && reachable(p)
            {
                return Some(p);
            }
        }
        None
    }
}

fn shelf(
    p: Point,
    height: f32,
    mut ray: impl FnMut(Point, Point) -> Option<(Point, Point)>,
) -> Option<Point> {
    let (hit, normal) = ray([p[0], p[1] + height, p[2]], [p[0], p[1] - height, p[2]])?;
    if normal[1] < 0.89 {
        return None;
    }
    for (x, z) in [(0.48, 0.), (-0.48, 0.), (0., 0.48), (0., -0.48)] {
        let (test, _) = ray(
            [hit[0] + x, hit[1] + 1.6, hit[2] + z],
            [hit[0] + x, hit[1] - 0.38, hit[2] + z],
        )?;
        if (test[1] - hit[1]).abs() > 0.3 {
            return None;
        }
    }
    Some(hit)
}

fn choose_sites(
    entry: Point,
    mid: Point,
    sites: &[Point],
    mut route: impl FnMut(&Point) -> bool,
) -> Vec<Point> {
    let mut chosen = Vec::with_capacity(5);
    for _ in 0..5 {
        let mut ranked = Vec::new();
        for &p in sites {
            let gap = chosen.iter().map(|a| horizontal(&p, a)).fold(1e6, f32::min);
            if gap < 2. || horizontal(&p, &entry) < 1.5 {
                continue;
            }
            let r = horizontal(&mid, &p);
            let score = if chosen.is_empty() {
                p[1] + 0.01 * r
            } else {
                gap - 0.65 * r
            };
            if score.is_finite() {
                ranked.push((score, p))
            }
        }
        ranked.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
        let Some((_, p)) = ranked.into_iter().find(|(_, p)| route(p)) else {
            break;
        };
        chosen.push(p);
    }
    chosen
}

pub(crate) fn pickup_sites(
    entry: Point,
    mid: Point,
    extent: Point,
    perimeter: &[Point],
    mut ray: impl FnMut(Point, Point) -> Option<(Point, Point)>,
    mut on_navmesh: impl FnMut(Point) -> bool,
    route: impl FnMut(&Point) -> bool,
) -> Vec<Point> {
    let mut sample =
        |p, h| shelf(p, h, &mut ray).filter(|hit| perimeter.is_empty() || on_navmesh(*hit));
    let mut sites = Vec::new();
    for &p in perimeter {
        sites.extend(sample(p, 2.));
        for fraction in [0.25, 0.5, 0.8] {
            let spot = std::array::from_fn(|i| mid[i] + (p[i] - mid[i]) * fraction);
            sites.extend(sample(spot, extent[1] + 6.));
        }
    }
    if sites.len() < 15 {
        for i in 0..20 {
            let angle = i as f32 * std::f32::consts::TAU / 20.;
            for radius in [2., 4., 9., 17., 32., 50.] {
                sites.extend(sample(on_ring(entry, angle, radius), 10. + radius * 0.5));
            }
        }
    }
    choose_sites(entry, mid, &sites, route)
}

/// The active session provider supplies ranked weapon categories. The
/// stable map hash keeps each peer on the same high shelf and approach.
#[derive(Default)]
pub(crate) struct PickupPlan {
    pub sites: usize,
    pools: [Vec<CString>; 3],
}
impl PickupPlan {
    pub fn new(rules: &[(Vec<u8>, f64)]) -> Self {
        let sites = rules
            .iter()
            .find(|(key, _)| key == b"weapon_sites")
            .map_or(0, |(_, n)| (*n as usize).min(5));
        let pools = [b"high_".as_slice(), b"middle_", b"common_"].map(|prefix| {
            let mut pool: Vec<_> = rules
                .iter()
                .filter_map(|(key, rank)| {
                    let id = key.strip_prefix(prefix)?;
                    if id.is_empty() || *rank <= 0. || !rank.is_finite() {
                        return None;
                    }
                    Some((*rank, CString::new(id).ok()?))
                })
                .collect();
            pool.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            pool.into_iter().map(|(_, id)| id).collect()
        });
        Self { sites, pools }
    }

    pub fn choose(&self, bytes: &[u8], i: usize) -> Option<&CStr> {
        if i >= self.sites {
            return None;
        }
        let pool = &self.pools[i.min(2)];
        if pool.is_empty() {
            return None;
        }
        let seed = bytes.iter().fold(2166136261u32, |h, &b| {
            (h ^ u32::from(b)).wrapping_mul(16777619)
        }) as usize;
        let index = if i < 2 { seed } else { i + (seed >> 8) };
        Some(&pool[index % pool.len()])
    }
}

#[test]
fn weapon_pools_are_owned_by_the_session_provider() {
    assert_eq!(PickupPlan::default().choose(b"hill", 0), None);
    let mut rules = vec![
        (b"weapon_sites".to_vec(), 3.),
        (b"high_long".to_vec(), 2.),
        (b"high_short".to_vec(), 1.),
        (b"middle_mid".to_vec(), 1.),
        (b"common_leaf".to_vec(), 2.),
        (b"common_unused".to_vec(), 0.),
    ];
    let a = PickupPlan::new(&rules);
    rules.reverse();
    let b = PickupPlan::new(&rules);
    assert_eq!(a.choose(b"hill", 0), b.choose(b"hill", 0));
    assert_eq!(a.choose(b"hill", 1), Some(c"mid"));
    assert_eq!(a.choose(b"hill", 2), Some(c"leaf"));
    assert_eq!(a.choose(b"hill", 3), None);
}

pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "CompetitiveSpawn",
        projections_cannot_return_a_ledge_bottom_or_hostile_bubble,
        retries_rotate_and_keep_a_strict_probe_budget,
        every_landing_shelf_needs_support_on_all_four_sides,
        pickups_favor_highest_reachable_shelf_and_different_approaches,
    );
    use super::*;
    const HOME: Point = [0.; 3];
    #[cfg_attr(test, test)]
    fn projections_cannot_return_a_ledge_bottom_or_hostile_bubble() {
        let fields = [Field {
            pos: [8., 0., 3.],
            radius: 7.,
            friendly: false,
            base: false,
            contested: false,
        }];
        let search = Search {
            origin: HOME,
            anchors: &[HOME],
            bases: 1,
            fields: &fields,
            seat: 0,
            searches: 0,
        };
        let mut probe = 0;
        let mut routes = 0;
        let point = search.find(
            |_| {
                probe += 1;
                Some(match probe {
                    1 => [0., -9., 0.],
                    2 => [7., 0., 4.],
                    3 => [0., 3., 0.],
                    _ => [0., 4., 0.],
                })
            },
            |_| {
                routes += 1;
                routes == 2
            },
        );
        assert_eq!(point, Some([0., 4., 0.]));
        assert_eq!((probe, routes), (4, 2));
    }
    #[cfg_attr(test, test)]
    fn retries_rotate_and_keep_a_strict_probe_budget() {
        let mut search = Search {
            origin: HOME,
            anchors: &[HOME, [20., 0., 0.]],
            bases: 0,
            fields: &[],
            seat: 1,
            searches: 0,
        };
        let mut checked = Vec::new();
        assert_eq!(
            search.find(
                |p| {
                    checked.push(p);
                    None
                },
                |_| panic!()
            ),
            None
        );
        assert_eq!(checked.len(), 96);
        assert_eq!(checked[0], HOME);
        search.searches = 1;
        assert_eq!(search.find(Some, |_| true), Some(search.ranked()[96]));
    }
    #[cfg_attr(test, test)]
    fn every_landing_shelf_needs_support_on_all_four_sides() {
        let mut rays = 0;
        assert_eq!(
            shelf(HOME, 5., |_, _| {
                rays += 1;
                (rays < 5).then_some((HOME, [0., 1., 0.]))
            }),
            None
        );
        assert_eq!(rays, 5);
        assert_eq!(shelf(HOME, 1., |_, _| Some((HOME, [0., 0.88, 0.]))), None);
        assert_eq!(
            shelf(HOME, 1., |_, _| Some((HOME, [0., 0.89, 0.]))),
            Some(HOME)
        );
    }
    #[cfg_attr(test, test)]
    fn pickups_favor_highest_reachable_shelf_and_different_approaches() {
        let sites = [
            [0., 40., 0.],
            [12., 6., 0.],
            [5., 4., 0.],
            [5., 2., 1.],
            [-7., 0., 0.],
            [0., 3., 8.],
        ];
        let chosen = choose_sites(HOME, HOME, &sites, |p| p[1] < 6.);
        assert_eq!(chosen, [sites[2], sites[4], sites[5]]);
    }
}
