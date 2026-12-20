// Copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! Persistently mapped upload pages. A mapped range pins its page until
//! unmap, even when a different upload fills the page and flushes a frame.
use super::*;
use std::collections::VecDeque;

const PAGE: u64 = 16 << 20;
const CACHE: usize = 4;
const BUSY: u64 = 256 << 20;

struct Page {
    allocation: mem::Bound,
    capacity: u64,
    last: Cell<u64>,
}
impl Page {
    fn new(capacity: u64) -> Option<Self> {
        let info = vk::BufferCreateInfo::default()
            .size(capacity)
            .usage(vk::BufferUsageFlags::TRANSFER_SRC);
        let allocation =
            unsafe { mem::buffer(backend::vk_backend_allocator(), &info, mem::Access::Upload) }
                .ok()?;
        Some(Self {
            allocation,
            capacity,
            last: Cell::new(0),
        })
    }
}
impl Drop for Page {
    fn drop(&mut self) {
        // Reclaimed only after the device is idle or the last use is complete.
        unsafe {
            mem::destroy_buffer(
                backend::vk_backend_allocator(),
                self.allocation.handle,
                self.allocation.memory,
            )
        };
    }
}

pub(super) struct Range {
    page: Rc<Page>,
    pub offset: u64,
    pub size: u64,
}
impl Range {
    pub fn buffer(&self) -> vk::Buffer {
        self.page.last.set(backend::vk_backend_recording_serial());
        vk::Buffer::from_raw(self.page.allocation.handle as u64)
    }
    pub fn address(&self) -> Ptr {
        self.page
            .allocation
            .mapped
            .wrapping_add(self.offset as usize)
    }
}

#[derive(Default)]
struct Uploads {
    current: Option<Rc<Page>>,
    used: u64,
    busy: VecDeque<Rc<Page>>,
    busy_bytes: u64,
    free: Vec<Rc<Page>>,
}
fn fit(used: u64, size: u64, capacity: u64) -> Option<u64> {
    let at = used.checked_add(15)? & !15;
    (at.checked_add(size)? <= capacity).then_some(at)
}
impl Uploads {
    fn recycle(&mut self, done: u64) {
        // Deferred mappings can cover more than one frame. Do not recycle
        // their storage even if the original recording has finished.
        let count = self.busy.len();
        for _ in 0..count {
            let page = self.busy.pop_front().unwrap();
            if page.last.get() > done || Rc::strong_count(&page) > 1 {
                self.busy.push_back(page);
                continue;
            }
            self.busy_bytes -= page.capacity;
            if page.capacity == PAGE && self.free.len() < CACHE {
                self.free.push(page);
            }
        }
    }

    fn stage(&mut self, size: u64) -> Option<Range> {
        let start = if let Some(at) = self
            .current
            .as_ref()
            .and_then(|p| fit(self.used, size, p.capacity))
        {
            at
        } else {
            if let Some(page) = self.current.take() {
                self.busy_bytes += page.capacity;
                self.busy.push_back(page);
            }
            self.recycle(backend::vk_backend_completed_serial());
            if self.busy_bytes > BUSY
                && let Some(oldest) = self.busy.iter().find(|p| Rc::strong_count(p) == 1)
            {
                unsafe { backend::vk_backend_wait_serial(oldest.last.get(), u64::MAX) };
                self.recycle(backend::vk_backend_completed_serial());
            }
            self.current = Some(
                if size <= PAGE
                    && let Some(page) = self.free.pop()
                {
                    page
                } else {
                    Rc::new(Page::new(size.max(PAGE))?)
                },
            );
            0
        };
        self.used = start + size;
        let page = self.current.as_ref()?.clone();
        page.last.set(backend::vk_backend_recording_serial());
        Some(Range {
            page,
            offset: start,
            size,
        })
    }
}

thread_local! {static UPLOAD:RefCell<Uploads> = RefCell::default();}
pub(super) fn stage(size: u64) -> Option<Range> {
    let staged = UPLOAD.with_borrow_mut(|pool| pool.stage(size));
    if staged.is_none() {
        warn("out of memory for an upload");
    }
    staged
}
pub(super) unsafe extern "C" fn recycle() {
    let done = backend::vk_backend_completed_serial();
    UPLOAD.with_borrow_mut(|pool| pool.recycle(done));
}
pub(super) fn bytes() -> u64 {
    UPLOAD.with_borrow(|p| {
        p.busy_bytes + p.free.len() as u64 * PAGE + p.current.as_ref().map_or(0, |p| p.capacity)
    })
}
pub(super) fn shutdown() {
    drop(UPLOAD.take());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn upload_strides_do_not_overflow() {
        assert_eq!(fit(0, 16, 16), Some(0));
        assert_eq!(fit(1, 17, 32), None);
        assert_eq!(fit(17, 8, 40), Some(32));
        assert_eq!(fit(u64::MAX - 1, 1, u64::MAX), None);
        assert_eq!(fit(16, u64::MAX, PAGE), None);
    }
}
