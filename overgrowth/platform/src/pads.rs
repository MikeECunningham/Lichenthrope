// SPDX-License-Identifier: Apache-2.0
//! The seat manager addresses devices by instance, the picker by current
//! index. Never recycle an instance when a device disconnects and rejoins.
#![forbid(unsafe_code)]
use crate::event::{Event, Record};
use gilrs::{Axis, Button, EventType, Gamepad, GamepadId, Gilrs, GilrsBuilder};
use std::{
    cell::RefCell,
    collections::VecDeque,
    ffi::{CStr, CString},
};

pub const BUTTON_COUNT: usize = 15;
pub const AXIS_COUNT: usize = 6;
const BUTTONS: [Button; BUTTON_COUNT] = [
    Button::South,
    Button::East,
    Button::West,
    Button::North,
    Button::Select,
    Button::Mode,
    Button::Start,
    Button::LeftThumb,
    Button::RightThumb,
    Button::LeftTrigger,
    Button::RightTrigger,
    Button::DPadUp,
    Button::DPadDown,
    Button::DPadLeft,
    Button::DPadRight,
];

struct Pad {
    hardware: Option<GamepadId>,
    id: i32,
    name: CString,
    guid: [u8; 16],
    axes: [i16; AXIS_COUNT],
    buttons: [bool; BUTTON_COUNT],
}
impl Pad {
    fn new(id: i32, hardware: Option<Gamepad<'_>>) -> Self {
        let (hardware, name, guid) = match hardware {
            Some(pad) => (Some(pad.id()), pad.name().to_owned(), pad.uuid()),
            None => (None, "Virtual Controller".into(), *b"LTvirtualPad0001"),
        };
        Self {
            hardware,
            id,
            guid,
            name: CString::new(name).unwrap_or_else(|_| c"Gamepad".into()),
            axes: [0, 0, 0, 0, i16::MIN, i16::MIN],
            buttons: [false; BUTTON_COUNT],
        }
    }
    fn axis(&mut self, index: u8, value: i16) -> Option<Event> {
        let slot = self.axes.get_mut(index as usize)?;
        (std::mem::replace(slot, value) != value).then_some(Event::PadAxis {
            id: self.id,
            index,
            value,
        })
    }
    fn button(&mut self, index: u8, down: bool) -> Option<Event> {
        let slot = self.buttons.get_mut(index as usize)?;
        (std::mem::replace(slot, down) != down).then_some(Event::PadButton {
            id: self.id,
            index,
            down,
        })
    }
    fn receive(&mut self, event: EventType) -> Option<Event> {
        match event {
            EventType::ButtonChanged(b @ (Button::LeftTrigger2 | Button::RightTrigger2), v, _) => {
                self.axis(if b == Button::LeftTrigger2 { 4 } else { 5 }, trigger(v))
            }
            EventType::ButtonPressed(b, _) | EventType::ButtonReleased(b, _) => {
                let down = matches!(event, EventType::ButtonPressed(..));
                // Do not flatten an analog trigger into a digital button.
                let index = BUTTONS.iter().position(|&button| b == button)?;
                self.button(index as u8, down)
            }
            EventType::AxisChanged(axis, v, _) => {
                let (index, value) = match axis {
                    Axis::LeftStickX => (0, stick(v)),
                    Axis::LeftStickY => (1, stick(-v)),
                    Axis::RightStickX => (2, stick(v)),
                    Axis::RightStickY => (3, stick(-v)),
                    Axis::LeftZ => (4, trigger((v + 1.) * 0.5)),
                    Axis::RightZ => (5, trigger((v + 1.) * 0.5)),
                    _ => return None,
                };
                self.axis(index, value)
            }
            _ => None,
        }
    }
}
fn stick(v: f32) -> i16 {
    (v * 32767.).round() as i16
}
fn trigger(v: f32) -> i16 {
    (v * 65535. - 32768.).round() as i16
}

#[derive(Default)]
pub struct Pads {
    backend: Option<Gilrs>,
    devices: Vec<Pad>,
    serial: i32,
    events: VecDeque<Record>,
}
impl Pads {
    fn new(db: &str) -> Self {
        let mut pads = Self::default();
        if std::env::var_os("OGMP_VIRTUAL_CONTROLLERS_ONLY").as_deref() == Some("1".as_ref()) {
            return pads;
        }
        match GilrsBuilder::new().add_mappings(db).build() {
            Ok(gilrs) => {
                for (_, pad) in gilrs.gamepads() {
                    pads.attach(Some(pad), false);
                }
                pads.backend = Some(gilrs);
            }
            Err(e) => eprintln!("Gamepad input unavailable: {e}"),
        }
        pads
    }
    fn poll(&mut self) {
        let Some(mut gilrs) = self.backend.take() else {
            return;
        };
        while let Some(gilrs::Event { id, event, .. }) = gilrs.next_event() {
            let index = self.devices.iter().position(|p| p.hardware == Some(id));
            match (event, index) {
                (EventType::Connected, None) => {
                    if let Some(pad) = gilrs.connected_gamepad(id) {
                        self.attach(Some(pad), true);
                    }
                }
                (EventType::Disconnected, Some(i)) => self.detach(i),
                (_, Some(i)) => {
                    if let Some(event) = self.devices[i].receive(event) {
                        self.events.push_back(event.encode());
                    }
                }
                _ => {}
            }
        }
        gilrs.inc();
        self.backend = Some(gilrs);
    }
    pub fn pump(&mut self, queue: &mut VecDeque<Record>) {
        self.poll();
        queue.append(&mut self.events)
    }
    fn attach(&mut self, pad: Option<Gamepad<'_>>, notify: bool) -> i32 {
        self.serial += 1;
        let i = self.count();
        self.devices.push(Pad::new(self.serial, pad));
        if notify {
            self.events.push_back(Event::PadAttached(i).encode());
        }
        i
    }
    fn detach(&mut self, i: usize) {
        let pad = self.devices.remove(i);
        self.events.push_back(Event::PadRemoved(pad.id).encode());
    }
    pub fn create_virtual(&mut self) -> i32 {
        self.attach(None, true)
    }
    pub fn remove_virtual(&mut self, index: i32) -> bool {
        if !self.is_virtual(index) {
            return false;
        }
        self.detach(index as usize);
        true
    }
    fn get(&self, id: i32) -> Option<&Pad> {
        self.devices.iter().find(|p| p.id == id)
    }
    pub fn identity(&self, id: i32) -> CString {
        use std::fmt::Write;
        let Some(pad) = self.get(id) else {
            return CString::default();
        };
        let mut key = String::new();
        for b in pad.guid {
            let _ = write!(key, "{b:02x}");
        }
        let _ = write!(key, "|{}", pad.name.to_string_lossy());
        // gilrs reuses its hardware index on reconnect. This distinguishes
        // multiple identical controllers without exposing their serials.
        if let Some(index) = pad.hardware {
            let _ = write!(key, "|controller:{}", usize::from(index));
        }
        CString::new(key).unwrap_or_default()
    }
    pub fn count(&self) -> i32 {
        self.devices.len() as i32
    }
    pub fn id(&self, index: i32) -> i32 {
        self.devices.get(index as usize).map_or(-1, |p| p.id)
    }
    pub fn attached(&self, id: i32) -> bool {
        self.get(id).is_some()
    }
    pub fn is_virtual(&self, index: i32) -> bool {
        self.devices
            .get(index as usize)
            .is_some_and(|p| p.hardware.is_none())
    }
    pub fn name(&self, id: i32) -> Option<&CStr> {
        Some(&self.get(id)?.name)
    }
    pub fn guid(&self, id: i32) -> [u8; 16] {
        self.get(id).map_or([0; 16], |p| p.guid)
    }
    pub fn button(&self, id: i32, button: i32) -> bool {
        self.get(id)
            .and_then(|p| p.buttons.get(button as usize))
            .copied()
            .unwrap_or(false)
    }
    fn inject(
        &mut self,
        id: i32,
        n: i32,
        limit: usize,
        change: impl FnOnce(&mut Pad, u8) -> Option<Event>,
    ) -> bool {
        if n as usize >= limit {
            return false;
        }
        let Some(p) = self
            .devices
            .iter_mut()
            .find(|p| p.id == id && p.hardware.is_none())
        else {
            return false;
        };
        if let Some(event) = change(p, n as u8) {
            self.events.push_back(event.encode());
        }
        true
    }
    pub fn set_axis(&mut self, id: i32, n: i32, value: i16) -> bool {
        self.inject(id, n, AXIS_COUNT, |p, i| p.axis(i, value))
    }
    pub fn set_button(&mut self, id: i32, n: i32, down: bool) -> bool {
        self.inject(id, n, BUTTON_COUNT, |p, i| p.button(i, down))
    }
}
thread_local! {static INPUT:RefCell<Option<Pads>>=const{RefCell::new(None)};}
pub fn configure(db: &str) {
    INPUT.with_borrow_mut(|slot| {
        slot.get_or_insert_with(|| Pads::new(db));
    });
}
pub fn with<R>(f: impl FnOnce(&mut Pads) -> R) -> R {
    INPUT.with_borrow_mut(|slot| f(slot.get_or_insert_with(|| Pads::new(""))))
}
pub(crate) fn pump(queue: &mut VecDeque<Record>) {
    INPUT.with_borrow_mut(|slot| {
        if let Some(pads) = slot {
            pads.pump(queue);
        }
    });
}
pub fn shutdown() {
    INPUT.with_borrow_mut(|slot| *slot = None);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detaching_a_seat_cannot_retarget_its_input() {
        let mut pads = Pads::default();
        let a = pads.create_virtual();
        let b = pads.create_virtual();
        let (old, new) = (pads.id(a), pads.id(b));
        assert!(pads.set_axis(old, 4, i16::MIN));
        assert_eq!(pads.events.len(), 2);
        assert!(pads.remove_virtual(a));
        assert_eq!(pads.id(a), new);
        assert!(!pads.set_button(old, 0, true));
        assert!(pads.set_button(new, 0, true));
        assert!(pads.set_button(new, 0, true));
        assert!(pads.button(new, 0));
        assert_eq!(pads.events.len(), 4);
        assert_eq!(pads.events[2][8..12], old.to_ne_bytes());
        assert_eq!(pads.events[3][8..12], new.to_ne_bytes());
        assert!(!pads.set_button(new, 256, true));
    }
    #[test]
    fn analog_ranges() {
        assert_eq!((trigger(0.), trigger(1.)), (i16::MIN, i16::MAX));
        assert_eq!((stick(-1.), stick(0.), stick(1.)), (-32767, 0, 32767));
    }
}

pub fn initialized() -> bool {
    INPUT.with_borrow(Option::is_some)
}
