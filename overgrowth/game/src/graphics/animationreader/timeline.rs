// Port of Source/Graphics/animationreader.cpp, Copyright 2022 Wolfire Games LLC.
// Licensed under the Apache License, Version 2.0. See LICENSE.

//! The animation reader runs on the game clock. Keep operations in f32 and
//! preserve their order, including repeated subtraction when a tick spans loops.
//! The engine owns the event strings, active queue, assets and bone storage.

pub(super) struct Event {
    pub(super) time: f32,
    pub(super) anim_id: u32,
}

/// An immutable event table. Reading names and enqueuing a selected event
/// stay lazy, so a normal tick does not allocate or copy every event string.
pub(super) struct Events<F> {
    pub(super) count: usize,
    pub(super) read: F,
}

pub(super) struct Cursor {
    pub(super) next: u32,
    pub(super) time: f32,
}
impl<F: Fn(usize) -> Event> Events<F> {
    fn get(&self, index: u32) -> Option<Event> {
        ((index as usize) < self.count).then(|| (self.read)(index as usize))
    }
    fn wrap(&self, next: u32) -> u32 {
        if next as usize == self.count { 0 } else { next }
    }
    /// Scan [start,end) once. Inactive tracks still consume cursor slots.
    /// Wrap only after the scan so a range never emits a slot twice.
    fn activate(
        &self,
        mut next: u32,
        start: f32,
        end: f32,
        active: i32,
        mut enqueue: impl FnMut(usize),
    ) -> u32 {
        while let Some(event) = self.get(next) {
            if !(start <= event.time && event.time < end) {
                break;
            }
            if event.anim_id as i32 == active {
                enqueue(next as usize);
            }
            next += 1;
        }
        self.wrap(next)
    }
    pub(super) fn attach(&self) -> u32 {
        // Keep the final slot when every event is at zero.
        let mut next = 0;
        while next + 1 < self.count && (self.read)(next).time == 0.0 {
            next += 1;
        }
        next as u32
    }
    pub(super) fn seek(&self, mut next: u32, time: f32) -> u32 {
        // SetTime advances from the current cursor even on backward seeks.
        while self.get(next).is_some_and(|event| event.time < time) {
            next += 1;
        }
        self.wrap(next)
    }
    pub(super) fn advance(
        &self,
        cursor: &mut Cursor,
        dt: f32,
        speed: f32,
        active: i32,
        looping: bool,
        mut enqueue: impl FnMut(usize),
    ) -> bool {
        let mut start = cursor.time;
        cursor.time += dt * speed;
        cursor.next = self.activate(cursor.next, start, cursor.time, active, &mut enqueue);
        if !looping {
            // Completion is an edge for callbacks. Finished() is a level.
            return start < 1.0 && finished(cursor.time);
        }
        while finished(cursor.time) {
            // A zero duration asset or an f32 too large to decrement must
            // never stall the game thread.
            if cursor.time - 1.0 == cursor.time {
                break;
            }
            start -= 1.;
            cursor.time -= 1.;
            cursor.next = self.activate(cursor.next, start, cursor.time, active, &mut enqueue);
        }
        false
    }
    pub(super) fn previous(
        &self,
        next: u32,
        time: f32,
        dt: f32,
        frequency: f32,
        active: i32,
        enqueue: impl FnMut(usize),
    ) -> u32 {
        // GetPrevEvents ignores the speed multiplier and does not loop.
        self.activate(next, time - dt * frequency, time, active, enqueue)
    }
    fn next_named(&self, time: f32, named: impl Fn(usize) -> bool) -> Option<f32> {
        // Look through the complete current clip independently of the
        // active track and cursor. Do not look into the next loop.
        (0..self.count).find_map(|index| {
            let at = (self.read)(index).time;
            (at > time && named(index)).then_some(at - time)
        })
    }
    pub(super) fn until(
        &self,
        time: f32,
        named: impl Fn(usize) -> bool,
        speed_mult: f32,
        absolute_ms: impl FnOnce(f32) -> f32,
    ) -> f32 {
        self.next_named(time, named)
            .map_or(-1., |delta| absolute_ms(delta) / speed_mult * 0.001)
    }
    pub(super) fn event_time(
        &self,
        time: f32,
        named: impl Fn(usize) -> bool,
        frequency: impl FnOnce() -> f32,
    ) -> f32 {
        self.next_named(time, named)
            .map_or(0., |delta| delta / frequency())
    }
}
pub(super) fn speed(frequency: f32, multiplier: f32) -> f32 {
    frequency * multiplier
}
pub(super) fn finished(time: f32) -> bool {
    time >= 1.
}
/// Capture the primary clip's motion before adding the blended pose. A seek
/// suppresses exactly one translation update. Rotation always advances.
pub(super) fn motion(
    center: &[f32; 3],
    rotation: f32,
    skip: &mut bool,
    last: &mut [f32; 3],
    last_rotation: &mut f32,
    delta: &mut [f32; 3],
) -> f32 {
    if !*skip {
        *delta = std::array::from_fn(|i| center[i] - last[i]);
    }
    *skip = false;
    *last = *center;
    let turn = rotation - *last_rotation;
    *last_rotation = rotation;
    turn
}

/// A null parent table means the caller supplied a flat pose. A partial
/// table can only establish roots for the entries it actually contains.
pub(super) fn roots(count: usize, parents: Option<&[i32]>) -> impl Iterator<Item = usize> {
    (0..count).filter(move |&i| parents.is_none_or(|ids| ids.get(i) == Some(&-1)))
}

/// Move the post-blend offset into the root and IK tracks. The caller
/// supplies distinct origins, never child bones or a parent ID array.
pub(super) fn offsets<'a>(
    mobile: bool,
    super_mobile: bool,
    center: &mut [f32; 3],
    delta: &mut [f32; 3],
    origins: impl Iterator<Item = &'a mut [f32; 3]>,
) {
    if super_mobile {
        return;
    }
    for point in origins {
        point[1] += center[1];
        if !mobile {
            point[0] += center[0];
            point[2] += center[2];
        }
    }
    center[1] = 0.;
    delta[1] = 0.;
    if !mobile {
        center[0] = 0.;
        center[2] = 0.;
        delta[0] = 0.;
        delta[2] = 0.;
    }
}

#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "Animation",
        attach_and_seek_respect_the_existing_cursor,
        multi_loop_tick_consumes_inactive_tracks_and_excludes_end,
        end_callback_fires_once_and_only_on_non_looping_clips,
        event_queries_use_distinct_conversions_and_missing_values,
        seek_skips_only_one_translation_sample,
        root_and_ik_offsets_follow_both_mobility_flags,
        partial_parent_tables_do_not_create_roots,
        invalid_infinite_speed_does_not_hang_or_repeat_events,
    );
    use super::*;

    // The third field models the name of an event independently of its track.
    type Marker = (f32, u32, u8);
    const MARKERS: &[Marker] = &[
        (0.0, 1, 0),
        (0.125, 0, 1),
        (0.25, 1, 1),
        (0.25, 3, 0),
        (0.5, 1, 0),
        (0.75, 1, 1),
    ];

    fn clip(markers: &[Marker]) -> Events<impl Fn(usize) -> Event + '_> {
        Events {
            count: markers.len(),
            read: move |i: usize| Event {
                time: markers[i].0,
                anim_id: markers[i].1,
            },
        }
    }
    #[cfg_attr(test, test)]
    fn attach_and_seek_respect_the_existing_cursor() {
        let events = clip(MARKERS);
        assert_eq!(clip(&[]).attach(), 0);
        assert_eq!(clip(&[(0.0, 0, 0); 3]).attach(), 2);
        assert_eq!(events.attach(), 1);
        assert_eq!(events.seek(1, 0.25), 2);
        assert_eq!(events.seek(4, 0.0), 4);
        assert_eq!(events.seek(4, 0.76), 0);
    }

    #[cfg_attr(test, test)]
    fn multi_loop_tick_consumes_inactive_tracks_and_excludes_end() {
        let events = clip(MARKERS);
        let mut queue = Vec::<usize>::new();

        let mut cursor = Cursor {
            time: 0.75,
            next: 5,
        };
        assert!(
            !events.advance(&mut cursor, 0.75, speed(4., 0.5), 1, true, |i| queue
                .push(i))
        );
        assert_eq!((cursor.time, cursor.next), (0.25, 2));
        assert_eq!(queue, [5, 0, 2, 4, 5, 0]);
        queue.clear();
        let next = events.previous(cursor.next, 0.5, 0.125, 2., 1, |i| queue.push(i));
        assert_eq!(next, 4);
        assert_eq!(queue, [2]);
    }

    #[cfg_attr(test, test)]
    fn end_callback_fires_once_and_only_on_non_looping_clips() {
        let events = clip(&[]);

        let mut cursor = Cursor {
            time: 0.875,
            next: 0,
        };
        for (looping, expected) in [(false, true), (false, false), (true, false)] {
            assert_eq!(
                events.advance(&mut cursor, 0.125, 1., 0, looping, |_| panic!("empty clip")),
                expected
            );
            assert_eq!(finished(cursor.time), !looping);
        }
        assert_eq!(cursor.time, 0.25);
    }
    #[cfg_attr(test, test)]
    fn event_queries_use_distinct_conversions_and_missing_values() {
        let events = clip(MARKERS);
        let named = |i: usize| MARKERS[i].2 == 1;
        for (at, until, event_time) in [(0.25, 0.5, 0.125), (0.75, -1., 0.)] {
            assert_eq!(events.until(at, named, 2., |dt| dt * 2000.), until);
            assert_eq!(events.event_time(at, named, || 4.), event_time);
        }
    }
    #[cfg_attr(test, test)]
    fn seek_skips_only_one_translation_sample() {
        let (mut last, mut rotation, mut skip) = ([0.0; 3], 0.25, true);
        let mut delta = [-1.0; 3];
        let turn = motion(
            &[3.0; 3],
            0.5,
            &mut skip,
            &mut last,
            &mut rotation,
            &mut delta,
        );
        assert_eq!(turn, 0.25);
        assert_eq!(delta, [-1.0; 3]);
        assert!(!skip);
        let turn = motion(
            &[4.0; 3],
            0.125,
            &mut skip,
            &mut last,
            &mut rotation,
            &mut delta,
        );
        assert_eq!(turn, -0.375);
        assert_eq!(delta, [1.0; 3]);
        assert_eq!(last, [4.0; 3]);
    }

    #[cfg_attr(test, test)]
    fn partial_parent_tables_do_not_create_roots() {
        assert_eq!(roots(4, None).collect::<Vec<_>>(), [0, 1, 2, 3]);
        assert_eq!(roots(4, Some(&[])).count(), 0);
        assert_eq!(roots(4, Some(&[-1, 0])).collect::<Vec<_>>(), [0]);
        assert_eq!(roots(2, Some(&[1, -1, -1])).collect::<Vec<_>>(), [1]);
    }
    #[cfg_attr(test, test)]
    fn invalid_infinite_speed_does_not_hang_or_repeat_events() {
        let mut cursor = Cursor { next: 0, time: 0. };
        let mut out = Vec::new();
        assert!(!clip(MARKERS).advance(&mut cursor, 1., f32::INFINITY, 1, true, |i| out.push(i)));
        assert_eq!(out, [0, 2, 4, 5]);
    }

    #[cfg_attr(test, test)]
    fn root_and_ik_offsets_follow_both_mobility_flags() {
        for (mobile, super_mobile, offset, residual) in [
            (false, false, [1.0, 2.0, 3.0], [0.0; 3]),
            (true, false, [0.0, 2.0, 0.0], [1.0, 0.0, 3.0]),
            (false, true, [0.0; 3], [1.0, 2.0, 3.0]),
        ] {
            let mut pose = [[0.0_f32; 3]; 3];
            let mut center = [1.0, 2.0, 3.0];
            let mut delta = center;
            offsets(
                mobile,
                super_mobile,
                &mut center,
                &mut delta,
                pose.iter_mut().step_by(2),
            );
            assert_eq!(pose, [offset, [0.0; 3], offset]);
            assert_eq!(center, residual);
            assert_eq!(delta, residual);
        }
    }
}
