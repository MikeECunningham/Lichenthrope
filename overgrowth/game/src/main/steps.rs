//! Synchronous frame boundary between the Bevy host and the game.
//! Each operation borrows the current frame, including during a map transition.
//! Providers may not move an operation to a different thread or save one.

/// A queued change of level can race with a late player command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transition {
    Advance,
    Wait,
    Cancel,
    Stop,
}

/// # Safety
/// The driver must destroy the supplied EngineFrame before returning or
/// unwinding into its caller. It must preserve the ordering of operations.
/// In particular simulation requires a loaded level, every fixed tick must
/// restore the presentation clock, and queued objects must be removed at most
/// once, after the last consumer of the scene has completed. The game thread may only
/// borrow the output buffers for the duration of one request.
pub unsafe trait Driver {
    /// Confirmed simulation ticks since this map was loaded, or no active timeline.
    fn confirmed_chapter_ticks(&self) -> Option<u64>;
    /// Reconcile pending inputs while the old world is still live.
    fn transition(&mut self, scene: &mut crate::CheckpointScene) -> Transition;
    fn run(&mut self, ui_steps: i32, frame: crate::EngineFrame);
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum EngineOp {
    Sound,
    ShuttingDown,
    StopNetwork,
    Online,
    Receive,
    Loaded,
    Waiting,
    QuietAssets,
    LevelAssets,
    UiInput,
    UiClock,
    MenuActive,
    MenuUpdate,
    MenuClosing,
    DeleteMenu,
    StatePending,
    Popups,
    MenuSound,
    LoadingInputPending,
    HasTip,
    SkipPause,
    NoDialogs,
    Interrupted,
    IsClient,
    MapStart,
    ClearWait,
    Wait,
    StartPaused,
    Pause,
    Playing,
    Paused,
    LinkedPause(bool),
    HasSlowMo,
    AllowCinema,
    CancelSlowMo,
    GameSteps,
    BeginTick(Option<u64>),
    MenuMask,
    SeatCount,
    ReplayChecks,
    TrackSpectators(u64),
    FlushCharacters,
    ResolveGroups,
    EndTick,
    Request(WorldAction),
    ChangeTeam { seat: u32, target: u32, team: u16 },
    Stop,
    Avatar,
    DebugDraw,
    GameClock,
    Controls,
    Flares,
    Camera,
    UiCamera,
    SyncObjects,
    Editor,
    Bake,
    Effects,
    Level,
    PausedCharacters,
    Toggle,
    DeleteCount,
    DeleteAt,
    ClearDeletes,
    Profiles,
    GameSound,
    FinishLevel,
    LocalSessionTick,
    Campaign,
}

/// Single-tick read of a movement object. The generation is only used
/// to reject a replacement object with a recycled ID. Never sort by,
/// dereference, record or hash it.
#[derive(Clone, Copy, Debug)]
pub struct ActorMotion {
    pub id: i32,
    pub generation: usize,
    pub position: [f32; 3],
    pub velocity: [f32; 3],
    pub(crate) posture: Option<super::perception::Posture>,
}

/// Host actions applied at the same fixed step by live and replayed games.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum WorldAction {
    Restart = 1,
    ClearBots = 2,
}

impl WorldAction {
    pub fn from_code(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Restart),
            2 => Some(Self::ClearBots),
            _ => None,
        }
    }
}

/// The game reads the scene into owned, reusable Bevy buffers. A buffer
/// cannot be retained past this call, even by a caller using a custom driver.
pub enum EngineCall<'a> {
    Step(EngineOp, usize),
    Controllers(&'a mut dyn FnMut(u32, &mut crate::Controls)),
    Scene(&'a mut crate::SceneWork, Option<(u32, u64)>),
    SyncMeshes(&'a mut crate::SceneWork),
    ReadActors(&'a mut crate::Perception, &'a mut crate::Reports),
    Observe(&'a mut Measurements),
    ReplayLevel(&'a std::ffi::CStr, &'a [u8]),
}

#[repr(C)]
#[derive(Clone, Copy, serde::Serialize, Default, Debug, bytemuck::NoUninit)]
pub struct ActorSample {
    pub codes: [i32; 9],
    pub bits: [u32; 12],
    pub decisions: [u32; 32],
}
pub type BodySample = [u32; 21];

pub(crate) mod action;

#[derive(Default)]
pub struct Measurements {
    pub actions: action::ActionSamples,
    pub observed: Vec<ActorSample>,
    pub placements: Vec<u32>,
    pub(crate) placement_rows: crate::main::scenegraph::placements::PlacementRows,
    pub bodies: Vec<BodySample>,
    /// Pre-v32 histories omit equipment bodies outside the main world list.
    pub equipment: bool,
    pub fields: std::collections::BTreeMap<String, (i32, u64)>,
    pub inspect: i32,
}

impl Measurements {
    /// For nonempty byte ranges of this observation's placement stream.
    /// Changes anywhere in the range advance its version. Grouped scenes
    /// and the small-map path have no incremental version table.
    #[cfg(target_endian = "little")]
    pub fn placement_versions(&self) -> Option<impl Fn(std::ops::Range<usize>) -> u64 + '_> {
        self.placement_rows.versions(self.placements.len())
    }

    #[cfg(target_endian = "little")]
    pub fn placement_bytes(&self) -> &[u8] {
        bytemuck::cast_slice(&self.placements)
    }

    /// The Linux client is little endian. A cast is valid only because
    /// NoUninit verifies the record has no padding or unused bytes. This
    /// lets BLAKE3 use its multi-block path for whole skeletons at once.
    #[cfg(target_endian = "little")]
    pub fn checksum_bytes(&self) -> (&[u8], &[u8]) {
        (
            bytemuck::cast_slice(&self.observed),
            bytemuck::cast_slice(&self.bodies),
        )
    }
}
