//! Main-thread half of AssetManager's asynchronous loader protocol.
//! Worker completion times can vary. Drain both lanes, then advance each
//! request in registration order and retire completed entries in one pass.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
struct Request {
    id: u32,
    asset: u32,
    loader: Ptr,
    caller: Ptr,
    queued: bool,
    step: u32,
    result: i32,
    reference: Ptr,
}

#[repr(C)]
struct Pending {
    data: *mut Request,
    len: u32,
    capacity: u32,
    growth: u32,
}

const _: () = {
    assert!(size_of::<Request>() == 48 && size_of::<Pending>() == 24);
    assert!(std::mem::offset_of!(Request, reference) == 40);
    assert!(std::mem::offset_of!(Request, step) == 28);
};

pub(super) unsafe fn init(ptr: Ptr) {
    // The SDK appends with realloc on the first request and grows by 128.
    // Empty managers have no live requests or backing array.
    unsafe {
        ptr.cast::<Pending>().write(Pending {
            data: std::ptr::null_mut(),
            len: 0,
            capacity: 0,
            growth: 128,
        });
    }
}

impl Request {
    // The loader, when present, is private to this request. Complete the
    // loader's destructor before giving up its last reference to the asset.
    unsafe fn release(self) {
        unsafe {
            ffi::delete_asset_loader_base(self.loader);
            ffi::delete_asset_ref_base(self.reference);
        }
    }
}

// Called only after joining the two lanes. The caller may have gone
// away already, so cancelling a request never invokes a completion callback.
// Detach first so Dispose followed by the destructor is idempotent.
pub(super) unsafe fn cancel_pending(ptr: Ptr) {
    unsafe {
        let pending = ptr.cast::<Pending>().read();
        init(ptr);
        for i in 0..pending.len {
            pending.data.add(i as usize).read().release();
        }
        ffi::free(pending.data.cast());
    }
}

impl Pending {
    unsafe fn complete(&mut self, done: workers::Completed) {
        for i in 0..self.len {
            let request = unsafe { &mut *self.data.add(i as usize) };
            if request.id == done.id {
                request.queued = false;
                request.result = done.result;
                break;
            }
        }
    }

    unsafe fn retire(&mut self, finished: &[u32]) {
        if finished.is_empty() {
            return;
        }
        // Entries can be appended during callbacks. They are after all
        // removed indices and must survive in their original order.
        let mut src = 0;
        let mut dst = 0;
        for &index in finished {
            debug_assert!(src <= index && index < self.len);
            let count = (index - src) as usize;
            unsafe {
                self.data
                    .add(dst)
                    .copy_from(self.data.add(src as usize), count);
            }
            dst += count;
            src = index + 1;
        }
        let tail = (self.len - src) as usize;
        unsafe {
            self.data
                .add(dst)
                .copy_from(self.data.add(src as usize), tail);
        }
        self.len = (dst + tail) as u32;
    }
}

unsafe fn advance(manager: Ptr, req: &mut Request) -> bool {
    unsafe {
        let Some(at) = index::locate(manager, req.asset, 0) else {
            req.result = -1;
            return true;
        };
        // A request for an already loaded (or still loading) asset has
        // no private loader. It waits for the original load to resolve.
        if req.loader.is_null() {
            return match (*index::entry(manager, at)).state {
                ASSET_LOADING_LOADED => true,
                1 => false,
                _ => {
                    req.result = -1;
                    true
                }
            };
        }
        let count = ffi::asset_loader_base_get_asset_load_step_count(req.loader) as u32;
        if req.result != 0 {
            let action = ffi::display_format_error(
                OK_CANCEL_RETRY, true, c_text(c"Asset Load Error"),
                c_text(c"Error loading asset type: %s from path: %s.\n\nReason: %s, specifically: \"%s\""),
                ffi::asset_loader_base_get_type_name(req.loader),
                (*index::entry(manager,at)).path.as_mut_ptr(),
                ffi::get_load_error_string((&raw mut req.result).cast()),
                ffi::asset_loader_base_get_load_error_string(req.loader)
            );
            if action as u32 == RETRY {
                req.step = 0;
                req.result = 0;
            } else {
                req.step = count;
            }
        }
        if req.step >= count {
            (*index::entry(manager, at)).state = if req.result == 0 {
                ASSET_LOADING_LOADED
            } else {
                0
            };
            return true;
        }
        let kind = ffi::asset_loader_base_get_asset_load_steps(req.loader)
            .cast::<u32>()
            .add(req.step as usize)
            .read();
        match kind {
            ASSET_LOADER_DISK_IO | ASSET_LOADER_ASYNC_JOB => {
                let (lane, name) = if kind == ASSET_LOADER_DISK_IO {
                    (ASSET_MANAGER_IO_THREAD_MANAGER, "Asset IO")
                } else {
                    (ASSET_MANAGER_LOADING_THREAD_MANAGER, "Asset decoding")
                };
                req.queued = true;
                workers::submit(manager.add(lane), name, req.loader, req.id, req.step as i32);
            }
            ASSET_LOADER_SYNC_JOB => {
                req.result = ffi::asset_loader_base_do_load_step(req.loader, req.step as i32);
            }
            _ => {}
        }
        req.step += 1;
        false
    }
}

pub(super) unsafe fn update(manager: Ptr) {
    unsafe {
        let pending = manager
            .add(ASSET_MANAGER_LOADING_INSTANCES)
            .cast::<Pending>();
        for lane in [
            ASSET_MANAGER_IO_THREAD_MANAGER,
            ASSET_MANAGER_LOADING_THREAD_MANAGER,
        ] {
            while let Some(done) = workers::next(manager.add(lane)) {
                (*pending).complete(done);
            }
        }
        let mut finished = Vec::new();
        for i in 0..(*pending).len {
            // No borrowed slot or backing address can survive a loader or
            // callback. Both can re-enter asset loading and grow the table.
            let mut req = (*pending).data.add(i as usize).read();
            if req.queued {
                continue;
            }
            if !advance(manager, &mut req) {
                (*pending).data.add(i as usize).write(req);
                continue;
            }
            finished.push(i);
            if !req.caller.is_null() {
                if req.result == 0 {
                    ffi::asset_loaded_callback_interface_asset_loaded_callback(
                        req.caller,
                        req.id,
                        req.reference,
                    );
                } else {
                    ffi::asset_loaded_callback_interface_asset_failed_load_callback(
                        req.caller,
                        req.id,
                        req.reference,
                    );
                }
            }
            req.release();
        }
        (*pending).retire(&finished);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancelled_requests_release_unique_resources_once_and_never_call_back() {
        #[repr(C)]
        struct Resource {
            table: *const *const (),
            drops: usize,
        }
        unsafe extern "C" fn count(p: Ptr) {
            unsafe { (*p.cast::<Resource>()).drops += 1 }
        }
        unsafe {
            let table = [std::ptr::null(), count as *const ()];
            let mut loader = Resource {
                table: table.as_ptr(),
                drops: 0,
            };
            let mut asset = Resource {
                table: table.as_ptr(),
                drops: 0,
            };
            let data =
                crate::runtime::allocation((size_of::<Request>() * 2) as u64).cast::<Request>();
            assert!(!data.is_null());
            let request = Request {
                id: 1,
                asset: 12,
                loader: (&raw mut loader).cast(),
                caller: std::ptr::dangling_mut(),
                queued: true,
                step: 2,
                result: 0,
                reference: (&raw mut asset).cast(),
            };
            data.write(request);
            data.add(1).write(Request {
                id: 2,
                loader: NULL,
                reference: NULL,
                ..request
            });
            let mut pending = Pending {
                data,
                len: 2,
                capacity: 2,
                growth: 128,
            };
            cancel_pending((&raw mut pending).cast());
            cancel_pending((&raw mut pending).cast());
            assert!(pending.data.is_null());
            assert_eq!((pending.len, pending.capacity, pending.growth), (0, 0, 128));
            assert_eq!((loader.drops, asset.drops), (1, 1));
        }
    }

    #[test]
    fn completion_order_does_not_change_callback_or_survivor_order() {
        let mut rows: [Request; 7] = std::array::from_fn(|i| Request {
            id: i as u32,
            asset: 0,
            loader: NULL,
            caller: NULL,
            queued: true,
            step: 0,
            result: 0,
            reference: NULL,
        });
        let mut queue = Pending {
            data: rows.as_mut_ptr(),
            len: 6,
            capacity: 7,
            growth: 128,
        };
        for id in [5, 2, 0, 3] {
            unsafe {
                queue.complete(workers::Completed {
                    id,
                    result: -(id as i32),
                })
            }
        }
        let ready = rows
            .iter()
            .filter(|x| !x.queued)
            .map(|x| x.id)
            .collect::<Vec<_>>();
        assert_eq!(ready, [0, 2, 3, 5]);
        assert_eq!(rows[2].result, -2);
        queue.len += 1;
        unsafe { queue.retire(&ready) }
        assert_eq!(queue.len, 3);
        assert_eq!([rows[0].id, rows[1].id, rows[2].id], [1, 4, 6]);
    }
}
