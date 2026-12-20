//! ScriptableCampaign registration and dispatch. The engine stores the
//! lifecycle handles before message/resize even though it discovers the
//! three optional functions first. See Source/Game/scriptablecampaign.h.
//! Copyright 2022 Wolfire Games LLC. Apache-2.0.
use crate::Ptr;
use std::ffi::CStr;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Hooks {
    pub init: i32,
    pub update: i32,
    pub dispose: i32,
    pub enter_campaign: i32,
    pub enter_level: i32,
    pub leave_campaign: i32,
    pub leave_level: i32,
    pub message: i32,
    pub resize: i32,
}
const _: () = {
    assert!(size_of::<Hooks>() == 36);
    assert!(std::mem::offset_of!(Hooks, message) == 28);
    assert!(std::mem::offset_of!(Hooks, resize) == 32);
};

pub(super) trait Setup {
    fn bind(&mut self, declaration: &CStr);
    fn register(&mut self, declaration: &CStr, required: bool) -> i32;
    fn publish(&mut self, hooks: Hooks);
    fn docs(&mut self, file: &CStr);
    fn load(&mut self);
    fn init(&mut self, handle: i32);
}

pub(super) fn initialize(ctx: &mut impl Setup) {
    ctx.bind(c"void SendLevelMessage(const string& in msg)");
    let hooks = Hooks {
        init: ctx.register(c"void Init()", false),
        message: ctx.register(c"void ReceiveMessage(string)", false),
        resize: ctx.register(c"void SetWindowDimensions(int width, int height)", false),
        update: ctx.register(c"void Update()", true),
        dispose: ctx.register(c"void Dispose()", true),
        enter_campaign: ctx.register(c"void EnterCampaign()", true),
        enter_level: ctx.register(c"void EnterLevel()", true),
        leave_campaign: ctx.register(c"void LeaveCampaign()", true),
        leave_level: ctx.register(c"void LeaveLevel()", true),
    };
    // Loading can call into the engine, including sending level messages.
    ctx.publish(hooks);
    ctx.docs(c"asscriptable_campaign_docs.h");
    ctx.load();
    ctx.init(hooks.init);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Event {
    Update,
    EnterCampaign,
    EnterLevel,
    LeaveCampaign,
    LeaveLevel,
    Dispose,
    Message(Ptr),
    Resize(i32, i32),
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Call {
    Run(i32),
    Message(i32, Ptr),
    Resize(i32, i32, i32),
    Destroy,
}

impl Hooks {
    pub(super) fn dispatch(self, event: Event, mut send: impl FnMut(Call)) {
        let handle = match event {
            Event::Update => self.update,
            Event::EnterCampaign => self.enter_campaign,
            Event::EnterLevel => self.enter_level,
            Event::LeaveCampaign => self.leave_campaign,
            Event::LeaveLevel => self.leave_level,
            Event::Message(value) => return send(Call::Message(self.message, value)),
            Event::Resize(x, y) => return send(Call::Resize(self.resize, x, y)),
            Event::Dispose => {
                send(Call::Run(self.dispose));
                return send(Call::Destroy);
            }
        };
        send(Call::Run(handle));
    }
}

#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    use super::*;
    crate::diagnostics::suite!(
        "CampaignScripts",
        registration_order_and_mandatory_hooks_match_the_campaign_api,
        dispatch_preserves_argument_order_and_calls_dispose_before_destroying,
    );

    #[derive(Default)]
    struct Recorder {
        signature: Vec<String>,
        required: Vec<bool>,
        hooks: Hooks,
    }

    impl Setup for Recorder {
        fn bind(&mut self, decl: &CStr) {
            self.signature.push(decl.to_string_lossy().into_owned());
        }
        fn register(&mut self, decl: &CStr, required: bool) -> i32 {
            self.bind(decl);
            self.required.push(required);
            self.required.len() as i32
        }
        fn publish(&mut self, hooks: Hooks) {
            self.signature.push("publish".into());
            self.hooks = hooks;
        }
        fn docs(&mut self, file: &CStr) {
            self.bind(file);
        }
        fn load(&mut self) {
            self.signature.push("load".into());
        }
        fn init(&mut self, handle: i32) {
            self.signature.push(format!("init {handle}"));
        }
    }

    #[cfg_attr(test, test)]
    fn registration_order_and_mandatory_hooks_match_the_campaign_api() {
        let mut log = Recorder::default();
        initialize(&mut log);
        assert_eq!(
            log.required,
            [false, false, false, true, true, true, true, true, true]
        );
        assert_eq!(
            log.signature,
            [
                "void SendLevelMessage(const string& in msg)",
                "void Init()",
                "void ReceiveMessage(string)",
                "void SetWindowDimensions(int width, int height)",
                "void Update()",
                "void Dispose()",
                "void EnterCampaign()",
                "void EnterLevel()",
                "void LeaveCampaign()",
                "void LeaveLevel()",
                "publish",
                "asscriptable_campaign_docs.h",
                "load",
                "init 1"
            ]
        );
    }
    #[cfg_attr(test, test)]
    fn dispatch_preserves_argument_order_and_calls_dispose_before_destroying() {
        let mut log = Recorder::default();
        initialize(&mut log);
        let mut calls = Vec::new();
        let mut value = 0u8;
        let text = &raw mut value;
        for event in [
            Event::EnterCampaign,
            Event::EnterLevel,
            Event::Update,
            Event::Message(text),
            Event::Resize(1280, 720),
            Event::LeaveLevel,
            Event::LeaveCampaign,
            Event::Dispose,
        ] {
            log.hooks.dispatch(event, |call| calls.push(call));
        }
        assert_eq!(
            calls,
            [
                Call::Run(6),
                Call::Run(7),
                Call::Run(4),
                Call::Message(2, text),
                Call::Resize(3, 1280, 720),
                Call::Run(9),
                Call::Run(8),
                Call::Run(5),
                Call::Destroy
            ]
        );
    }
}
