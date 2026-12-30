// SPDX-License-Identifier: Apache-2.0
//! The engine's two graphics drivers share a Bevy render world. Both own
//! their native swapchain, so we supply the submit pass instead of asking
//! wgpu for a second device and copying the scene between devices.
use super::geometry;
use bevy_app::{App, Plugin};
use bevy_ecs::{prelude::*, schedule::ScheduleLabel};
use bevy_extract::ExtractPlugin;
use bevy_render::{
    ExtractSchedule, Render, RenderApp, RenderSystems,
    renderer::{RenderGraph, RenderGraphSystems},
};
use bevy_tasks::{ComputeTaskPool, Task, block_on, futures_lite::future::yield_now};
use lichenthrope_game::{ProbeBake, RenderFrame, Runtime, Screen, ViewLighting, ViewTemporal};

pub(super) struct GameRenderer;

#[derive(Component, PartialEq)]
struct View(Screen);

#[derive(Component, Default)]
struct Lighting {
    view: ViewLighting,
    bake: Option<Task<ProbeBake>>,
}

/// Each scene edit gets one immutable input. Dropping a superseded task
/// cancels it at its next yield. Never wait on an incomplete job in a frame.
fn irradiance(frame: NonSend<RenderFrame>, mut lights: Query<&mut Lighting>) {
    let Ok(mut light) = lights.single_mut() else {
        return;
    };
    if let Some(mut input) = frame.prepare_irradiance(&mut light.view) {
        light.bake = Some(ComputeTaskPool::get().spawn(async move {
            while !input.advance() {
                yield_now().await;
            }
            input
        }));
    }
    if light.bake.as_ref().is_some_and(Task::is_finished) {
        block_on(light.bake.take().unwrap()).install(&mut light.view);
    }
}

#[derive(Component, Default)]
struct Temporal(ViewTemporal);

#[derive(Resource, Default)]
struct ViewQueue(Vec<(Entity, Screen)>);

/// There can be only one owner of the engine and the graphics context.
/// Hand them off *before* extraction. No raw scene or device pointers are
/// copied into a Send resource or retained in a camera entity.
fn transfer(main: &mut World, render: &mut World) {
    let runtime = main.remove_non_send::<Runtime>().expect("engine owner");
    render.insert_non_send(runtime.begin_frame());
}

/// Reuse view entities across frames; create/despawn only on split changes.
/// Camera sources can change independently on a replay seek or cutscene.
fn extract_views(
    frame: NonSend<RenderFrame>,
    mut views: Query<&mut View>,
    mut slots: Local<Vec<Entity>>,
    mut commands: Commands,
) {
    let mut count = 0;
    for screen in frame.screens() {
        if let Some(&entity) = slots.get(count) {
            views.get_mut(entity).unwrap().set_if_neq(View(screen));
        } else {
            slots.push(
                commands
                    .spawn((View(screen), Lighting::default(), Temporal::default()))
                    .id(),
            );
        }
        count += 1;
    }
    for entity in slots.drain(count..) {
        commands.entity(entity).despawn();
    }
}

fn queue_views(views: Query<(Entity, Ref<View>)>, mut queue: ResMut<ViewQueue>) {
    if views.iter().len() == queue.0.len() && !views.iter().any(|(_, v)| v.is_changed()) {
        return;
    }
    queue.0.clear();
    queue
        .0
        .extend(views.iter().map(|(entity, v)| (entity, v.0)));
    // The first viewport owns the audio listener and some post effects.
    queue.0.sort_unstable_by_key(|(_, v)| v.index);
}

fn scene(
    mut frame: NonSendMut<RenderFrame>,
    queue: Res<ViewQueue>,
    mut lights: Query<(&mut Lighting, &mut Temporal)>,
) {
    for &(entity, screen) in &queue.0 {
        let (mut lighting, mut temporal) = lights.get_mut(entity).expect("queued render view");
        frame.render_view(screen, &mut lighting.view, &mut temporal.0);
    }
}

fn submit(world: &mut World) {
    let frame = world.remove_non_send::<RenderFrame>().expect("open frame");
    let mut engine = frame.finish();
    engine.present();
    world.insert_non_send(engine);
}

fn render_graph(world: &mut World) {
    world.run_schedule(RenderGraph);
}

impl Plugin for GameRenderer {
    fn build(&self, app: &mut App) {
        app.add_plugins(ExtractPlugin::<RenderApp>::new(
            transfer,
            Render::base_schedule,
            Render.intern(),
            RenderSystems::ExtractCommands.intern(),
            RenderSystems::PostCleanup.intern(),
        ));
        let render = app.sub_app_mut(RenderApp);
        render.update_schedule = Some(Render.intern());
        // GPU passes are ordered by their attachments and all borrow the
        // same context. Mesh preparation stays parallel in Render.
        let mut graph = RenderGraph::base_schedule();
        graph.set_executor(bevy_ecs::schedule::SingleThreadedExecutor::new());
        render
            .init_resource::<ViewQueue>()
            .init_resource::<geometry::Geometry>()
            .add_schedule(graph)
            .add_systems(ExtractSchedule, extract_views)
            .add_systems(
                Render,
                (
                    (geometry::gather, geometry::pack)
                        .chain()
                        .in_set(RenderSystems::PrepareMeshes),
                    queue_views.in_set(RenderSystems::Queue),
                    geometry::bind.in_set(RenderSystems::PrepareResources),
                    irradiance.in_set(RenderSystems::PrepareResources),
                    render_graph.in_set(RenderSystems::Render),
                ),
            )
            .add_systems(
                RenderGraph,
                (
                    (
                        |mut frame: NonSendMut<RenderFrame>| frame.reflections(),
                        |mut frame: NonSendMut<RenderFrame>| frame.shadows(),
                        |mut frame: NonSendMut<RenderFrame>| frame.dynamic_probes(),
                        |mut frame: NonSendMut<RenderFrame>| frame.world_debug(),
                        scene,
                        |mut frame: NonSendMut<RenderFrame>| frame.capture_saves(),
                        |mut frame: NonSendMut<RenderFrame>| frame.overlays(),
                        |mut frame: NonSendMut<RenderFrame>| frame.fade(),
                        |mut frame: NonSendMut<RenderFrame>| frame.menu(),
                    )
                        .chain()
                        .in_set(RenderGraphSystems::Render),
                    submit.in_set(RenderGraphSystems::Submit),
                ),
            );
    }
}

/// Don't advance the render world for headless steps, rollback, or if an FPS
/// limited frame is still waiting. GPU work remains on the context thread.
pub(super) fn draw(app: &mut App) {
    let _scope = crate::portable::presentation(true);
    app.update_sub_app_by_label(RenderApp);
    let game = app
        .sub_app_mut(RenderApp)
        .world_mut()
        .remove_non_send::<Runtime>()
        .expect("submitted frame");
    app.world_mut().insert_non_send(game);
}
