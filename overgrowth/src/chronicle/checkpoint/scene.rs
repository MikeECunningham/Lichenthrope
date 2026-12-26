//! Traversal of one loaded game scene at a complete tick. Member views
//! borrow storage from the owning engine object. Do not hold them across a
//! script call or an operation that changes scene membership.
use super::{Archive, Handle, LIMIT, Result, Scalar as Field, vm};
use crate::{host_abi::Text, physics::checkpoint::Physics};
use std::mem::size_of;

use lichenthrope_game::rules::scene::SequenceKind;

// A view borrows one live object. Offsets and vector element strides
// are validated at build time in checkpoint_build.rs.
struct Sequence {
    owner: Handle,
    data: Handle,
    len: usize,
    stride: usize,
    kind: SequenceKind,
}
use lichenthrope_game::rules::scene as table;

include!(concat!(env!("OUT_DIR"), "/checkpoint_views.rs"));

use lichenthrope_game::{object_id as id, parameters};

const PARAMETER_BYTES: usize = 1 << 20;

impl parameters::Archive for Archive {
    fn reading(&self) -> bool {
        self.reading
    }
    fn word(&mut self, input: u32) -> Result<u32> {
        self.word(input)
    }
    fn string(&mut self, input: &[u8]) -> Result<&[u8]> {
        let size = self.size(input.len(), PARAMETER_BYTES)?;
        let range = self.range(size)?;
        if !self.reading {
            self.bytes.extend_from_slice(input);
        }
        Ok(&self.bytes[range])
    }
}

// The checksum visits thousands of strings every tick. Specialize the
// same table visitor for output so it can drop the entire restore path.
// Always read live entries, including edits made through a mod's handles.
struct ParameterWriter<'a>(&'a mut Vec<u8>);

impl parameters::Archive for ParameterWriter<'_> {
    fn reading(&self) -> bool {
        false
    }
    #[inline]
    fn word(&mut self, value: u32) -> Result<u32> {
        if self.0.len() > LIMIT - 4 {
            return Err("checkpoint exceeds budget");
        }
        self.0.extend_from_slice(&value.to_le_bytes());
        Ok(value)
    }
    #[inline]
    fn string(&mut self, value: &[u8]) -> Result<&[u8]> {
        if value.len() > PARAMETER_BYTES {
            return Err("invalid container length");
        }
        if self.0.len() > LIMIT - 4 - value.len() {
            return Err("checkpoint exceeds budget");
        }
        self.0
            .extend_from_slice(&(value.len() as u32).to_le_bytes());
        let start = self.0.len();
        if !value.is_empty() {
            self.0.extend_from_slice(value);
        }
        Ok(&self.0[start..])
    }
}

#[test]
fn parameter_witness_matches_the_checkpoint_encoding() {
    use parameters::Archive as _;
    fn visit(a: &mut impl parameters::Archive) -> Result<()> {
        for text in [b"".as_slice(), b"Teams", b"blue\0red", &[0xff; 256]] {
            a.word(0xff00_abcd)?;
            assert_eq!(a.string(text)?, text);
        }
        Ok(())
    }
    let mut regular = Archive::default();
    let mut direct = Vec::new();
    visit(&mut regular).unwrap();
    visit(&mut ParameterWriter(&mut direct)).unwrap();
    assert_eq!(regular.bytes, direct);
    let too_long = vec![0; PARAMETER_BYTES + 1];
    assert_eq!(
        regular.string(&too_long).unwrap_err(),
        ParameterWriter(&mut direct).string(&too_long).unwrap_err()
    );
}

impl Archive {
    pub(super) unsafe fn witness_parameters(&mut self) -> Result<()> {
        debug_assert!(!self.reading && self.cursor == self.bytes.len());
        let result = unsafe {
            lichenthrope_game::SceneReference::observe_parameters(&mut ParameterWriter(
                &mut self.bytes,
            ))
        };
        self.cursor = self.bytes.len();
        result
    }

    fn ok(&self) -> Result<()> {
        self.failure.map_or(Ok(()), Err)
    }
    fn blob(&mut self, bytes: &[u8]) -> Result<Vec<u8>> {
        let n = self.size(bytes.len(), 1 << 20)?;
        let range = self.range(n)?;
        if self.loading() {
            Ok(self.bytes[range].to_vec())
        } else {
            self.bytes.extend_from_slice(bytes);
            Ok(vec![])
        }
    }
    fn fields(&mut self, fields: &[Field]) -> Result<()> {
        self.ok()?;
        for field in fields {
            unsafe {
                self.field(field.ptr, field.bytes)?;
            }
        }
        Ok(())
    }
}
macro_rules! read {
    ($arc:ident,$o:ident,$($name:ident),+$(,)?)=>{{$arc.fields(&[$($o.$name),+])?}}
}
mod animation;
mod pending;
pub(super) use pending::{attack, coop, nav};
impl Field {
    fn flag(&self) -> Result<bool> {
        if self.bytes != 1 || self.ptr.is_null() {
            return Err("field is not a flag");
        }
        match unsafe { self.ptr.cast::<u8>().read() } {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err("invalid game flag"),
        }
    }
}
impl Sequence {
    unsafe fn get(owner: Handle, stride: usize, kind: SequenceKind) -> Self {
        let (data, len) = unsafe { kind.borrow(owner, stride) };
        Self {
            owner,
            data,
            len,
            stride,
            kind,
        }
    }
    fn check(&self, n: usize) -> Result<()> {
        if self.stride == 0
            || n > 1 << 20
            || n > LIMIT / self.stride
            || n != 0 && self.data.is_null()
        {
            return Err("invalid game sequence");
        }
        Ok(())
    }
    fn visit(&self, mut f: impl FnMut(Handle) -> Result<()>) -> Result<()> {
        self.check(self.len)?;
        for i in 0..self.len {
            f(unsafe { self.data.byte_add(i * self.stride) })?;
        }
        Ok(())
    }
    fn pointers(&self, mut f: impl FnMut(Handle) -> Result<()>) -> Result<()> {
        if self.stride != size_of::<Handle>() {
            return Err("unexpected pointer width");
        }
        self.visit(|p| {
            let object = unsafe { p.cast::<Handle>().read() };
            if object.is_null() {
                return Err("missing object");
            }
            f(object)
        })
    }
    fn flat(mut self, arc: &mut Archive) -> Result<()> {
        self.resize(arc)?;
        if self.len == 0 {
            return Ok(());
        }
        unsafe { arc.field(self.data, self.len * self.stride) }
    }
    fn resize(&mut self, arc: &mut Archive) -> Result<()> {
        let n = arc.size(self.len, (1 << 20).min(LIMIT / self.stride.max(1)))?;
        if n != self.len {
            self.data = unsafe { self.kind.resize(self.owner, self.stride, n)? };
            self.len = n;
        }
        self.check(n)
    }
    fn list(
        mut self,
        arc: &mut Archive,
        mut f: impl FnMut(&mut Archive, Handle) -> Result<()>,
    ) -> Result<()> {
        self.resize(arc)?;
        self.visit(|p| f(arc, p))
    }
}

// Stable timeline order, independent of Timer's storage. Apply only a
// complete clock. In particular a truncated effect cannot advance a cue.
fn clock(a: &mut Archive) -> Result<()> {
    let mut state = lichenthrope_game::ClockState::capture();
    clock_record(a, &mut state)?;
    if a.loading() {
        state.apply();
    }
    Ok(())
}
fn clock_record(a: &mut Archive, t: &mut lichenthrope_game::ClockState) -> Result<()> {
    for field in [&mut t.target, &mut t.scale, &mut t.timestep, &mut t.time] {
        *field = f32::from_bits(a.word(field.to_bits())?);
    }
    t.frequency = a.word(t.frequency as u32)? as i32;
    let n = a.size(t.layers.len(), (1 << 20).min(LIMIT / 12))?;
    if a.loading() {
        t.layers.resize(
            n,
            lichenthrope_game::SlowMotionLayer {
                start: 0,
                end: 0,
                scale: 0.,
            },
        );
    }
    for cue in &mut t.layers {
        cue.start = a.word(cue.start)?;
        cue.end = a.word(cue.end)?;
        cue.scale = f32::from_bits(a.word(cue.scale.to_bits())?);
    }
    Ok(())
}

fn camera(a: &mut Archive, p: Handle) -> Result<()> {
    if p.is_null() {
        return Err("missing camera");
    }
    let c = unsafe { CameraState::get(p) };
    read!(
        a,
        c,
        facing,
        flat_facing,
        target_horz_fov,
        chase_distance,
        old_chase_distance,
        interp_chase_distance,
        velocity,
        up,
        pos,
        old_pos,
        interp_pos,
        y_rotation,
        x_rotation,
        z_rotation,
        old_y_rotation,
        old_x_rotation,
        old_z_rotation,
        interp_steps,
        interp_progress,
        auto_camera,
        tint,
        vignette_tint
    );
    Ok(())
}

fn scripts(a: &mut Archive, scene: &Scene, level: &LevelState) -> Result<()> {
    for_each_script(scene, level, |owner, index, script| {
        unsafe { vm::lich_ck_vm(a, owner, index, script) }
        a.ok()
    })
}

// A level script can duplicate a player after the initial seat assignment.
// Until the next control pass the copy still has its NPC script globals.
pub(super) unsafe fn awaiting_control(graph: Handle) -> Result<bool> {
    let mut pending = false;
    unsafe { Scene::get(graph) }.actors.pointers(|actor| {
        let avatar = unsafe { Avatar::get(actor) };
        pending |= avatar.is_player.flag()? && !avatar.controlled.flag()?;
        Ok(())
    })?;
    Ok(pending)
}

pub(super) unsafe fn loaded_scripts(
    visit: impl FnMut(i32, i32, Handle) -> Result<()>,
) -> Result<()> {
    unsafe {
        let Ok(graph) = lichenthrope_game::SceneReference::graph() else {
            return Ok(());
        };
        let scene = Scene::get(graph.cast());
        if scene.level.is_null() {
            return Ok(());
        }
        for_each_script(&scene, &LevelState::get(scene.level), visit)
    }
}

fn for_each_script(
    scene: &Scene,
    level: &LevelState,
    mut visit: impl FnMut(i32, i32, Handle) -> Result<()>,
) -> Result<()> {
    let mut contexts = Vec::<Handle>::new();
    level.scripts.visit(|p| {
        let entry = unsafe { LevelScript::get(p) };
        if !entry.ctx.is_null() {
            contexts.push(entry.ctx)
        }
        unsafe { table::adapters(entry.adapters, &mut contexts) }
        Ok(())
    })?;
    for (index, script) in contexts.into_iter().enumerate() {
        visit(-1, index as i32, script)?;
    }
    let mut context = |p, script: Handle, slot| {
        if script.is_null() {
            return Ok(());
        }
        visit(unsafe { id(p) }, slot, script)
    };
    scene
        .hotspots
        .pointers(|p| context(p, unsafe { Trigger::get(p) }.context, 0))?;
    scene
        .actors
        .pointers(|p| context(p, unsafe { Avatar::get(p) }.context, 1))
}
fn transform(a: &mut Archive, obj: Handle) -> Result<()> {
    let o = unsafe { ObjectState::get(obj) };
    pose(a, o)
}
fn pose(a: &mut Archive, o: ObjectState) -> Result<()> {
    read!(
        a,
        o,
        enabled,
        permission_flags,
        exclude_from_undo,
        exclude_from_save,
        online_local,
        transform,
        rotation_mat,
        scale,
        translation,
        rotation,
        rotation_updated
    );
    Ok(())
}

fn actor(a: &mut Archive, physics: &mut Physics, p: Handle, query_world: Handle) -> Result<()> {
    unsafe {
        let o = Avatar::get(p);
        a.matches(id(p) as u32)?;
        a.matches(u32::from(o.controlled.flag()?))?;
        // The live actor exclusively owns this member between ticks.
        let history = &mut *o.history.cast::<lichenthrope_game::combat::AttackHistory>();
        a.bounded_value(history, 1 << 20)?;
        transform(a, p)?;
        // Restore the physical effect of SetEnabled without issuing script
        // callbacks, changing the update order or emitting a network action.
        physics.link(a, o.sphere, query_world)?;
        read!(
            a,
            o,
            mp_time,
            tick_rate,
            angle_script_ready,
            was_controlled,
            visible,
            static_char,
            update_script_counter,
            update_script_period,
            controller_id,
            camera_id,
            no_grab,
            focused_character,
            position,
            velocity,
            facing,
            reset_time,
            net_local_since_ms,
            net_revive_grace_ms,
            net_drop_order_ms,
            net_restore_phase,
            net_restore_pending,
            net_restore_succeeded,
            net_restore_fraction,
            net_has_wound,
            net_unaware
        );
        a.text(&mut *o.profile_outfit)?;
        physics.object(a, o.sphere)?;
        a.matches(u32::from(!o.rig.is_null()))?;
        if !o.rig.is_null() {
            animation::rig(a, physics, o.rig)?;
        }
        a.ok()
    }
}
fn item(a: &mut Archive, physics: &mut Physics, p: Handle, dynamic: Handle) -> Result<()> {
    unsafe {
        let o = Item::get(p);
        a.matches(id(p) as u32)?;
        transform(a, p)?;
        read!(
            a,
            o,
            last_held_char_id_,
            state_,
            thrown_,
            active_time_,
            impact_sound_delay_,
            whoosh_sound_delay_,
            using_physics_,
            phys_offset_,
            display_phys_offset_,
            interp_count_,
            interp_period_,
            old_transform_,
            old_lin_vel_,
            old_ang_vel_,
            stuck_in_environment_,
            sticking_collision_occured_,
            char_impact_delay_
        );
        if o.stuck_in_environment_.flag()? {
            read!(a, o, stuck_pos_, stuck_vert_, stuck_transform_);
        }
        // Loose items use a convex margin based on the preceding velocity.
        // Recalculating it from this tick's motion would be one step early.
        a.matches(u32::from(!o.body.is_null()))?;
        if !o.body.is_null() {
            table::margin(o.body, a)?;
        }
        physics.object(a, o.body)?;
        physics.object(a, o.proxy)?;
        physics.link(a, o.body, dynamic)
    }
}

pub(super) unsafe fn level_parameters(graph: Handle) -> Result<Handle> {
    let s = unsafe { Scene::get(graph) };
    if s.level.is_null() {
        return Err("missing loaded level");
    }
    Ok(unsafe { LevelState::get(s.level) }.parameters)
}

pub(super) unsafe fn physics() -> Physics {
    unsafe {
        Physics::new(
            lichenthrope_game::resize_transform_history,
            lichenthrope_game::resize_joint_pairs,
            lichenthrope_game::restore_membership,
        )
    }
}

pub(super) unsafe fn visit(
    a: &mut Archive,
    graph: Handle,
    sample: &mut super::timing::Sample,
    capture: &mut super::pages::Capture,
) -> Result<()> {
    if graph.is_null() {
        return Err("no game scene");
    }
    unsafe {
        let s = Scene::get(graph);
        if s.level.is_null() {
            return Err("no game level");
        }
        let level = LevelState::get(s.level);
        let cameras = table::camera_count();
        if !(0..=256).contains(&cameras) {
            return Err("invalid camera count");
        }
        for n in [s.actors.len, s.items.len, s.hotspots.len, cameras as usize] {
            a.matches(n as u32)?;
        }
        clock(a)?;
        coop(a)?;
        let mut companions = lichenthrope_game::timeline::companions();
        a.value(&mut companions)?;
        if a.loading() {
            lichenthrope_game::timeline::restore_companions(companions)?;
        }
        a.ok()?;
        pending::spectator(a)?;
        table::camera_focus(a)?;
        for i in 0..cameras {
            camera(a, table::camera(i))?;
        }
        let virtuals = table::virtual_count();
        a.matches(virtuals as u32)?;
        for i in 0..virtuals {
            camera(a, table::virtual_camera(i))?;
        }
        read!(a, level, showing_results);
        parameters::transfer(level.parameters, a)?;
        lichenthrope_game::SceneReference::parameters(graph, a)?;
        lichenthrope_game::contacts::transfer(level.contacts, a.loading(), |word| a.word(word))?;
        a.ok()?;
        sample.mark("world");
        scripts(a, &s, &level)?;
        sample.mark("scripts");
        let mut physics = physics();
        s.actors
            .pointers(|p| actor(a, &mut physics, p, s.abstract_world))?;
        s.items.pointers(|p| item(a, &mut physics, p, s.world))?;
        s.actors.pointers(|p| {
            let embedded = lichenthrope_game::embedded_joints(p);
            a.matches(embedded.len() as u32)?;
            for joint in embedded {
                physics.constraint(a, joint)?;
            }
            Ok(())
        })?;
        if s.abstract_world.is_null() {
            return Err("missing query world");
        }
        pending::hulls(a, s.abstract_world)?;
        a.ok()?;
        sample.mark("actors");
        capture.environment(a, graph, s.world, &mut physics, sample)?;
        capture.section(a, super::pages::QUERIES, |part, _| {
            physics.scene(part, s.abstract_world)
        })
    }
}

#[cfg(test)]
mod clock_tests {
    use super::*;
    use lichenthrope_game::{ClockState, SlowMotionLayer};

    #[test]
    fn checkpoint_words_preserve_cue_order_and_float_bits() {
        let mut clock = ClockState {
            target: 1.,
            scale: 0.2,
            timestep: 1. / 120.,
            time: -0.,
            frequency: 120,
            layers: vec![SlowMotionLayer {
                start: 3,
                end: 97,
                scale: 0.4,
            }],
        };
        let expected = [
            1f32.to_bits(),
            0.2f32.to_bits(),
            (1f32 / 120.).to_bits(),
            (-0f32).to_bits(),
            120,
            1,
            3,
            97,
            0.4f32.to_bits(),
        ]
        .map(u32::to_le_bytes)
        .concat();
        let mut archive = Archive::default();
        clock_record(&mut archive, &mut clock).unwrap();
        assert_eq!(archive.bytes, expected);
        clock.layers.clear();
        clock.time = 77.;
        archive.reading = true;
        archive.cursor = 0;
        clock_record(&mut archive, &mut clock).unwrap();
        assert_eq!(clock.time.to_bits(), (-0f32).to_bits());
        assert_eq!(
            clock.layers,
            [SlowMotionLayer {
                start: 3,
                end: 97,
                scale: 0.4
            }]
        );
        assert_eq!(archive.cursor, expected.len());
        for size in 0..expected.len() {
            archive.cursor = 0;
            archive.bytes = expected[..size].to_vec();
            assert!(clock_record(&mut archive, &mut clock).is_err());
        }
    }
}
