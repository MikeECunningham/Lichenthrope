//! Publish completed render windows to Bevy. No GPU polling, new timing
//! probes or simulation dependencies are needed for these diagnostics.
#![forbid(unsafe_code)]

use bevy_app::{App, First, Plugin};
use bevy_diagnostic::{
    Diagnostic, DiagnosticMeasurement, DiagnosticPath, DiagnosticsStore, RegisterDiagnostic,
};
use bevy_ecs::prelude::*;
use lichenthrope_game::{FrameMetrics, Runtime};
use std::time::Instant;

pub(super) struct FrameDiagnostics;

const METRICS: [DiagnosticPath; 4] = [
    DiagnosticPath::const_new("lichenthrope/frame_ms"),
    DiagnosticPath::const_new("lichenthrope/frame_max_ms"),
    DiagnosticPath::const_new("lichenthrope/frame_p99_ms"),
    DiagnosticPath::const_new("lichenthrope/worker_busy_ms"),
];

impl Plugin for FrameDiagnostics {
    fn build(&self, app: &mut App) {
        for metric in METRICS {
            app.register_diagnostic(
                Diagnostic::new(metric)
                    .with_suffix(" ms")
                    .with_max_history_length(60),
            );
        }
        app.add_systems(First, collect.after(super::pump));
    }
}

fn collect(_owner: NonSend<Runtime>, mut store: ResMut<DiagnosticsStore>) {
    if let Some(data) = lichenthrope_game::take_frame_metrics() {
        publish(&mut store, data);
    }
}

fn publish(store: &mut DiagnosticsStore, data: FrameMetrics) {
    let time = Instant::now();
    for (path, value) in METRICS.iter().zip([
        data.frame_ms,
        data.frame_ms_max,
        data.frame_ms_p99,
        data.worker_busy_ms,
    ]) {
        if let Some(metric) = store.get_mut(path)
            && metric.is_enabled
        {
            metric.add_measurement(DiagnosticMeasurement { time, value });
        }
    }
}

#[test]
fn a_complete_window_updates_all_registered_metrics_at_once() {
    let mut app = App::new();
    app.add_plugins(FrameDiagnostics);
    let mut store = app.world_mut().resource_mut::<DiagnosticsStore>();
    publish(
        &mut store,
        FrameMetrics {
            frame_ms: 16.,
            frame_ms_max: 34.,
            frame_ms_p99: 28.,
            worker_busy_ms: 4.,
            ..Default::default()
        },
    );
    for (key, expected) in METRICS.iter().zip([16., 34., 28., 4.]) {
        assert_eq!(store.get(key).unwrap().value(), Some(expected));
    }
}
