// SPDX-License-Identifier: Apache-2.0
//! Send test input through the same event encoder as the desktop window.
//! Absolute UI position and relative camera motion are independent.
#![forbid(unsafe_code)]
use crate::json::jsoncpp::Value;
use lichenthrope_platform::{
    event::{self, Event},
    keys, window,
};
use std::cell::Cell;

#[derive(Default, Clone, Copy)]
struct Pointer {
    enabled: bool,
    position: [i32; 2],
    buttons: u32,
}

thread_local! { static POINTER: Cell<Pointer> = Cell::default(); }

pub(super) fn state() -> Option<([i32; 2], u32)> {
    let p = POINTER.get();
    p.enabled.then_some((p.position, p.buttons))
}

pub(super) fn reset() {
    POINTER.set(Pointer::default());
}

impl Pointer {
    fn update(&mut self, request: &Value, mut push: impl FnMut(Event)) {
        let previous = self.buttons;
        self.enabled = request.lookup(b"enabled").is_none() || request.field_bool(b"enabled");
        for (key, dst) in [b"x", b"y"].into_iter().zip(&mut self.position) {
            if let Some(next) = request.field(key).int() {
                *dst = next;
            }
        }
        self.buttons = if self.enabled {
            request.field_int(b"buttons") as u32
        } else {
            0
        };
        // As in the desktop path, movement precedes button transitions.
        push(Event::Cursor {
            position: self.position,
            delta: [request.field_int(b"dx"), request.field_int(b"dy")],
            buttons: previous,
        });
        let wheel = request.field_int(b"wheel");
        if wheel != 0 {
            push(Event::Wheel([0, wheel]));
        }
        for index in 1..=3 {
            let bit = 1 << (index - 1);
            if (previous ^ self.buttons) & bit != 0 {
                push(Event::Button {
                    index,
                    down: self.buttons & bit != 0,
                    clicks: 1,
                    position: self.position,
                });
            }
        }
    }
}

pub(super) fn pointer(request: &Value, out: &mut Value) {
    let mut p = POINTER.get();
    p.update(request, |event| window::inject(event.encode()));
    POINTER.set(p);
    *out.member(b"enabled") = Value::boolean(p.enabled);
}

pub(super) fn text(request: &Value, out: &mut Value) {
    match str::from_utf8(request.field_bytes(b"text")) {
        Ok(s) => event::text(s, window::inject),
        Err(_) => {
            *out.member(b"ok") = Value::boolean(false);
            *out.member(b"error") = Value::string(b"invalid UTF-8 text input");
        }
    }
}

pub(super) fn key(request: &Value, out: &mut Value) {
    let scan = keys::from_name(request.field_bytes(b"key"));
    *out.member(b"ok") = Value::boolean(scan != 0);
    if scan == 0 {
        return;
    }
    let held = request.lookup(b"down").map(|_| request.field_bool(b"down"));
    let send = |down| {
        window::inject(
            Event::Key {
                scan,
                symbol: keys::symbol(scan),
                modifiers: 0,
                down,
                repeat: false,
            }
            .encode(),
        );
    };
    for _ in 0..request.field_int(b"repeat").max(1) {
        send(held.unwrap_or(true));
        if held.is_none() {
            send(false);
        }
    }
}

#[test]
fn dragging_turns_without_warping_the_pointer_and_disable_releases_it() {
    let mut pointer = Pointer::default();
    let mut events = Vec::new();
    let mut click = Value::object();
    *click.member(b"x") = Value::integer(270);
    *click.member(b"buttons") = Value::integer(2);
    pointer.update(&click, |e| events.push(e));
    *click.member(b"dx") = Value::integer(-55);
    pointer.update(&click, |e| events.push(e));
    let mut release = Value::object();
    *release.member(b"enabled") = Value::boolean(false);
    pointer.update(&release, |e| events.push(e));
    assert!(matches!(
        &events[..],
        [
            Event::Cursor { delta: [0, 0], .. },
            Event::Button {
                index: 2,
                down: true,
                ..
            },
            Event::Cursor {
                position: [270, 0],
                delta: [-55, 0],
                buttons: 2
            },
            Event::Cursor {
                position: [270, 0],
                ..
            },
            Event::Button {
                index: 2,
                down: false,
                ..
            },
        ]
    ));
}
