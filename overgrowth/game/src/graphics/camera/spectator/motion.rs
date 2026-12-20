//! Render-space samples only. The camera and a character on screen must
//! agree both on the point in the tick and on how far the eye just moved.
use super::{V, VIEWS};
use crate::ActorSample;

type Matrix = [f32; 16];

#[derive(Default)]
pub(super) struct Tracks {
    frame: Option<u64>,
    last: Vec<(i32, V)>,
    current: Vec<(i32, V)>,
}

fn sample(rows: &[(i32, V)], id: i32) -> Option<V> {
    rows.binary_search_by_key(&id, |(actor, _)| *actor)
        .ok()
        .map(|i| rows[i].1)
}

impl Tracks {
    pub(super) fn observe(&mut self, frame: u64, actors: &[ActorSample]) {
        std::mem::swap(&mut self.current, &mut self.last);
        self.current.clear();
        if self.frame.and_then(|n| n.checked_add(1)) != Some(frame) {
            self.last.clear();
        }
        self.frame = Some(frame);
        for actor in actors {
            if actor.codes[1] == 0 {
                let mut center = std::array::from_fn(|i| f32::from_bits(actor.bits[i]));
                center[1] += 0.35;
                self.current.push((actor.codes[0], center));
            }
        }
        self.current.sort_unstable_by_key(|(id, _)| *id);
    }

    pub(super) fn center(&self, id: i32, live: V, phase: f32) -> V {
        let (Some(a), Some(b)) = (sample(&self.last, id), sample(&self.current, id)) else {
            return live;
        };
        if live != b || !near(a, b) {
            return live;
        }
        std::array::from_fn(|i| a[i] + (b[i] - a[i]) * phase.clamp(0., 1.))
    }
}

fn near(a: V, b: V) -> bool {
    a.into_iter()
        .zip(b)
        .map(|(x, y)| (x - y) * (x - y))
        .sum::<f32>()
        < 4.
}

#[derive(Clone, Copy)]
pub(super) struct Prior {
    view: Matrix,
    center: V,
}

fn shutter(mut current: Matrix, previous: Matrix, shift: V) -> Matrix {
    // World translation follows the center at full speed. Keep the
    // original one-eighth shutter for rotations around it.
    for row in 0..3 {
        current[12 + row] +=
            current[row] * shift[0] + current[4 + row] * shift[1] + current[8 + row] * shift[2];
    }
    std::array::from_fn(|i| current[i] * 0.875 + previous[i] * 0.125)
}

/// The simulation camera is restored before UpdatePreviousViews. Its
/// previous matrix is unrelated to a detached eye. Remember the actual
/// matrix submitted per viewport, including two spectators of one target.
pub(crate) fn blur_view(current: Matrix, previous: Matrix, dt: f32, velocity: V) -> Matrix {
    VIEWS.with_borrow_mut(|audience| {
        let continuous = dt > 0. && dt <= 0.125;
        if let Some(i) = audience.drawing {
            let observer = &mut audience.views[i];
            let center = observer.lens.center;
            if let Some(last) = observer.prior.replace(Prior {
                view: current,
                center,
            }) && continuous
                && near(last.center, center)
            {
                return shutter(
                    current,
                    last.view,
                    std::array::from_fn(|i| center[i] - last.center[i]),
                );
            }
            return current;
        }
        if !continuous {
            return current;
        }
        shutter(current, previous, velocity.map(|v| v * dt))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn view(x: f32) -> Matrix {
        [
            1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., -x, 0., 0., 1.,
        ]
    }
    #[test]
    fn camera_and_running_character_have_zero_relative_motion() {
        let mut tracks = Tracks::default();
        tracks.last.push((2, [5., 0., 0.]));
        tracks.current.push((2, [5.25, 0., 0.]));
        let eye = tracks.center(2, [5.25, 0., 0.], 0.5);
        assert_eq!(eye, [5.125, 0., 0.]);
        assert_eq!(shutter(view(eye[0]), view(5.), [0.125, 0., 0.]), view(5.));
        assert_eq!(tracks.center(2, [33., 0., 0.], 0.1), [33., 0., 0.]);
        tracks.current[0].1 = [33., 0., 0.];
        assert_eq!(tracks.center(2, [33., 0., 0.], 0.1), [33., 0., 0.]);
        tracks.observe(100, &[]);
        assert!(tracks.last.is_empty());
    }
    #[test]
    fn detached_eyes_never_reuse_a_player_or_another_viewports_shutter() {
        super::super::configure(2, Default::default());
        for (i, x, expected) in [(0, 5., 5.), (1, 40., 40.), (0, 5.25, 5.), (1, 40.5, 40.)] {
            VIEWS.with_borrow_mut(|a| {
                a.drawing = Some(i);
                a.views[i].lens.center = [x, 0., 0.];
            });
            assert_eq!(
                blur_view(view(x), view(-99.), 0.01, [0.; 3]),
                view(expected)
            );
        }
        super::super::seek();
        assert_eq!(blur_view(view(42.), view(-99.), 0.01, [0.; 3]), view(42.));
        super::super::configure(0, Default::default());
    }
}
