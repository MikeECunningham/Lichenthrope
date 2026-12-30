//! Altered AngelScript call, allocation and reference opcodes. See LICENSE.
//! On a call into bytecode, use the caller's *next* instruction as the
//! return address. Native methods see their own call site for diagnostics.
use super::*;

impl Machine {
    #[inline]
    pub(super) unsafe fn resume_call(&mut self) -> Step {
        self.reload();
        if unsafe { lich_as_active(self.ctx) } {
            Ok(())
        } else {
            Err(Fault::Stop)
        }
    }

    pub(super) unsafe fn returning(&mut self) -> Step {
        unsafe {
            if frames::end_frame(self.ctx) {
                lich_as_finish(self.ctx);
                return Err(Fault::Stop);
            }
            let args = self.count();
            lich_as_pop_frame(self.ctx);
            self.reload();
            self.sp = self.sp.wrapping_add(args);
            Ok(())
        }
    }

    pub(super) unsafe fn direct(&mut self, method: bool) -> Step {
        let id = self.constant::<i32>();
        self.pc = self.pc.wrapping_add(2);
        self.sync();
        unsafe {
            if method {
                lich_as_method(self.ctx, lich_as_interface(self.ctx, id))
            } else {
                frames::direct(self.ctx, id)
            }
            self.resume_call()
        }
    }

    pub(super) unsafe fn indirect(&mut self, import: bool) -> Step {
        unsafe {
            self.sync();
            let mut f = if import {
                lich_as_import(self.ctx, self.constant())
            } else {
                self.get(0)
            };
            let after = self.pc.wrapping_add(1 + usize::from(import));
            if f.is_null() {
                self.pc = after;
                lich_as_unbound(self.ctx);
                return Err(Fault::Unbound);
            }
            let r = self.regs;
            match lich_as_kind(f) {
                1 => {
                    (*r).program = after;
                    lich_as_call(self.ctx, f)
                }
                kind => {
                    if kind == 6 {
                        self.push(lich_as_target(f));
                        (*r).stack = self.sp;
                        f = lich_as_delegate(f);
                    }
                    if kind == 6 && lich_as_kind(f) != 0 {
                        (*r).program = after;
                        lich_as_method(self.ctx, f)
                    } else {
                        let used = lich_as_system(self.ctx, lich_as_id(f));
                        (*r).stack = (*r).stack.wrapping_offset(used as isize);
                        (*r).program = after;
                    }
                }
            }
            self.resume_call()
        }
    }

    // Line callbacks are allowed to switch contexts and suspend a script.
    // The saved PC after suspension points after SUSPEND itself.
    #[inline]
    pub(super) unsafe fn line(&mut self) -> Step {
        unsafe {
            if signals::requested(self.regs) {
                if lich_as_has_callback(self.ctx) {
                    self.sync();
                    lich_as_line(self.ctx);
                }
                if lich_as_interrupted(self.ctx) {
                    self.pc = self.pc.wrapping_add(1);
                    self.sync();
                    lich_as_suspend(self.ctx);
                    return Err(Fault::Stop);
                }
            } else {
                #[cfg(target_arch = "x86_64")]
                {
                    use super::sdk::{CURRENT, SCRIPT, field};
                    // SDK ownership holds scriptData alive across the leaf call.
                    // Native spans never call back into the VM or the game.
                    let data = field(field(self.ctx, CURRENT), SCRIPT);
                    if let Some(next) = crate::native::enter(
                        data,
                        self.pc,
                        self.fp,
                        self.sp,
                        self.regs.cast(),
                    ) {
                        self.pc = next;
                        self.sp = (*self.regs).stack;
                        return Ok(());
                    }
                }
            }
            self.pc = self.pc.wrapping_add(1);
            Ok(())
        }
    }

    // Keep the register cursor in the interpreter loop across the frequent
    // push/call and call/store pairs. The cold ABI decoder stays out of line.
    #[inline(always)]
    pub(super) unsafe fn system(&mut self, thiscall: bool) -> Step {
        let id = self.constant::<i32>();
        self.sync();
        unsafe {
            if thiscall {
                let obj = self.top();
                if obj.is_null() {
                    lich_as_exception(self.ctx, Fault::Null);
                } else {
                    self.sp = self.sp.wrapping_add(2);
                    let arg = self.sp.cast::<i32>().read_unaligned();
                    self.sp = self.sp.wrapping_add(1);
                    self.result(lich_as_this(self.ctx, obj, arg, id));
                }
            } else {
                let used = lich_as_system(self.ctx, id);
                self.sp = self.sp.wrapping_offset(used as isize);
            }
            self.pc = self.pc.wrapping_add(2);
            self.post_system(NULL, NULL)?;
            // An interrupted call must return before storing the result.
            // The successful path can store it without another dispatch.
            if !thiscall && self.operand::<u8>(0) == Op::CpyRtoV4 as u8 {
                self.set(self.value::<u32>());
                self.pc = self.pc.wrapping_add(1);
            }
            Ok(())
        }
    }

    #[inline]
    pub(super) unsafe fn post_system(&self, allocated: Ptr, destination: Ptr) -> Step {
        unsafe {
            if signals::requested(self.regs) {
                if lich_as_interrupted(self.ctx) {
                    self.sync();
                    lich_as_suspend(self.ctx);
                    return Err(Fault::Stop);
                }
                if !lich_as_active(self.ctx) {
                    self.sync();
                    // An exception inside a native value constructor leaves
                    // uninitialized storage. It must never receive a destructor.
                    if !allocated.is_null() {
                        lich_as_free(self.ctx, allocated);
                        if !destination.is_null() {
                            destination.cast::<Ptr>().write_unaligned(NULL)
                        }
                    }
                    return Err(Fault::Stop);
                }
            }
            Ok(())
        }
    }

    pub(super) unsafe fn allocate(&mut self) -> Step {
        let ty = self.constant::<Ptr>();
        let constructor = self.operand::<i32>(3);
        unsafe {
            self.sync();
            let mem = lich_as_new(self.ctx, ty);
            if mem.is_null() {
                return Err(Fault::Allocation);
            }
            if lich_as_script(ty) {
                lich_as_construct(ty, mem);
                let f = lich_as_function(self.ctx, constructor);
                let n = lich_as_args(f) as usize;
                let out = self.sp.add(n).cast::<Ptr>().read_unaligned();
                if !out.is_null() {
                    out.cast::<Ptr>().write_unaligned(mem);
                }
                self.push(mem);
                self.pc = self.pc.wrapping_add(4);
                self.sync();
                lich_as_call(self.ctx, f);
                self.resume_call()
            } else {
                if constructor != 0 {
                    self.push(mem);
                    self.sync();
                    let used = lich_as_system(self.ctx, constructor);
                    self.sp = self.sp.wrapping_offset(used as isize);
                }
                let out = self.pop();
                if !out.is_null() {
                    out.cast::<Ptr>().write_unaligned(mem);
                }
                self.pc = self.pc.wrapping_add(4);
                self.post_system(mem, out)
            }
        }
    }

    pub(super) unsafe fn release(&mut self) {
        let p = self.get::<Ptr>(0);
        if p.is_null() {
            return;
        }
        let ty = self.constant::<Ptr>();
        self.sync();
        unsafe {
            if lich_as_reference(ty) {
                let method = lich_as_release(ty);
                if method != 0 {
                    lich_as_behavior(self.ctx, p, method)
                }
            } else {
                let method = lich_as_destruct(ty);
                if method != 0 {
                    lich_as_behavior(self.ctx, p, method)
                } else if lich_as_list_type(ty) {
                    lich_as_list(self.ctx, ty, p)
                }
                lich_as_free(self.ctx, p)
            }
        }
        self.set(NULL);
    }

    pub(super) unsafe fn ref_copy(&mut self, local: bool) -> Step {
        let ty = self.constant::<Ptr>();
        let slot = if local {
            self.local(0).cast()
        } else {
            Self::checked(self.pop())?
        };
        let new = self.top();
        self.sync();
        unsafe {
            if lich_as_counted(ty) {
                let old = slot.cast::<Ptr>().read_unaligned();
                if !old.is_null() {
                    lich_as_behavior(self.ctx, old, lich_as_release(ty))
                }
                if !new.is_null() {
                    lich_as_behavior(self.ctx, new, lich_as_addref(ty))
                }
            }
            slot.cast::<Ptr>().write_unaligned(new);
        }
        Ok(())
    }

    pub(super) unsafe fn cast_object(&mut self) {
        let pp = self.pop();
        if !pp.is_null() {
            unsafe {
                let p = pp.cast::<Ptr>().read_unaligned();
                if !p.is_null() && lich_as_is_a(self.ctx, p, self.constant()) {
                    self.obj(p);
                    lich_as_retain(p);
                }
            }
        }
    }

    pub(super) unsafe fn jit(&mut self) -> Step {
        // The bundled compiler emits interpreted scripts. Preserve the SDK
        // callback contract for an installed, explicitly registered compiler.
        let arg = self.constant::<usize>();
        unsafe {
            if arg != 0
                && let Some(jit) = lich_as_jit(self.ctx)
            {
                self.sync();
                jit(self.regs, arg);
                return self.resume_call();
            }
        }
        self.pc = self.pc.wrapping_add(3);
        Ok(())
    }
}
