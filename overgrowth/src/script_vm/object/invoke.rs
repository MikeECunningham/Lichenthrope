//! Nested constructors, assignment and destruction. Altered from AngelScript
//! 2.32 as_scriptobject.cpp, copyright (c) 2003–2017 Andreas Jonsson. See ../LICENSE.
use super::{
    context::{ABORTED, EXCEPTION, FINISHED, SUSPENDED},
    *,
};

unsafe extern "C-unwind" {
    #[link_name = "_ZN15asCScriptEngine14RequestContextEv"]
    fn request(engine: Ptr) -> Ptr;
    #[link_name = "_ZN15asCScriptEngine13ReturnContextEP16asIScriptContext"]
    fn give_back(engine: Ptr, ctx: Ptr);
}

pub(super) unsafe fn function(engine: Ptr, id: i32) -> Ptr {
    unsafe {
        let (table, len) = array(engine, FUNCTIONS);
        if (id as u32) < len {
            table.cast::<Ptr>().add(id as usize).read()
        } else {
            NULL
        }
    }
}

struct Call {
    engine: Ptr,
    ctx: Ptr,
    nested: bool,
    propagate: i32,
}

impl Call {
    unsafe fn get(engine: Ptr) -> Option<Self> {
        unsafe {
            let mut ctx = active::current();
            let nested = !ctx.is_null()
                && field::<Ptr>(ctx, ENGINE) == engine
                && frames::lich_as_push_state(ctx) == 0;
            if !nested {
                ctx = request(engine);
            }
            (!ctx.is_null()).then_some(Self {
                engine,
                ctx,
                nested,
                propagate: FINISHED,
            })
        }
    }
    unsafe fn run(&self) -> i32 {
        loop {
            let status = unsafe { context::lich_as_execute(self.ctx) };
            if status != SUSPENDED {
                return status;
            }
        }
    }
}

impl Drop for Call {
    fn drop(&mut self) {
        unsafe {
            if self.nested {
                frames::lich_as_pop_state(self.ctx);
                if self.propagate == EXCEPTION {
                    exception::set_exception(
                        self.ctx,
                        c"An exception occurred in a nested call"
                            .as_ptr()
                            .cast_mut()
                            .cast(),
                    );
                } else if self.propagate == ABORTED {
                    signals::abort(self.ctx);
                }
            } else {
                give_back(self.engine, self.ctx);
            }
        }
    }
}

#[unsafe(export_name = "_Z19ScriptObjectFactoryPK13asCObjectTypeP15asCScriptEngine")]
unsafe extern "C-unwind" fn factory(ty: Ptr, engine: Ptr) -> Ptr {
    unsafe {
        let Some(mut call) = Call::get(engine) else {
            return NULL;
        };
        let f = function(engine, field(ty, FACTORY));
        if prepare::prepare(call.ctx, f) < 0 {
            return NULL;
        }
        call.propagate = call.run();
        if call.propagate != FINISHED {
            return NULL;
        }
        // The return value is released when the nested frame is popped.
        let instance = result::address(call.ctx);
        if !instance.is_null() {
            lich_as_object_retain(instance);
        }
        instance
    }
}

pub(super) unsafe fn assign(engine: Ptr, obj: Ptr, other: Ptr, function: Ptr) {
    unsafe {
        let Some(mut call) = Call::get(engine) else {
            return;
        };
        if prepare::prepare(call.ctx, function) >= 0 {
            arguments::set_address(call.ctx, 0, other);
            arguments::receiver(call.ctx, obj);
            call.propagate = call.run();
        }
    }
}

pub(super) unsafe fn finalizers(obj: Ptr) {
    unsafe {
        let mut ty = class(obj);
        let mut frame = None;
        while !ty.is_null() {
            let id = field::<i32>(ty, DESTRUCT);
            if id != 0 {
                let engine = engine_of(obj);
                if frame.is_none() {
                    frame = Call::get(engine);
                }
                let Some(call) = frame.as_mut() else { return };
                if prepare::prepare(call.ctx, function(engine, id)) >= 0 {
                    arguments::receiver(call.ctx, obj);
                    // A failing destructor must not skip base destructors.
                    if call.run() == ABORTED {
                        call.propagate = ABORTED;
                    }
                }
            }
            ty = field(ty, sdk::PARENT);
        }
    }
}
