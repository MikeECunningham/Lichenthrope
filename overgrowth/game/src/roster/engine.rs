// SPDX-License-Identifier: Apache-2.0
//! Short-lived views of live lobby storage. The snapshot in online::lobby
//! owns all seat/slot vectors and strings for the duration of the call.
//! Copy each view, borrow in/out fields exclusively, and invoke typed sinks
//! synchronously so no pointer or mutable borrow escapes to another frame.
use super::{Raw, Roster, Seat, Sink, SlotView, Span, Text, slots::Meta};
use crate::{NULL, Ptr, online::lobby};
use std::mem::transmute;

pub(crate) unsafe fn string_sink() -> Ptr {
    extern "C" fn copy(context: Raw, mut text: Text) {
        unsafe {
            lobby::anonymous_namespace_string_sink_callback(
                NULL,
                context.cast(),
                (&raw mut text).cast(),
            )
        }
    }
    copy as *const () as Ptr
}
pub(crate) unsafe fn join_sink() -> Ptr {
    extern "C" fn join(context: Raw, id: u32, index: u32, team: i32, screen: i32, mut name: Text) {
        unsafe {
            lobby::online_establish_peer_players_callback(
                NULL,
                context.cast(),
                id,
                index,
                team,
                screen,
                (&raw mut name).cast(),
            )
        }
    }
    join as *const () as Ptr
}

pub(crate) unsafe fn join(roster: Ptr, request: Ptr, next: Ptr, ctx: Ptr, emit: Ptr) -> i32 {
    unsafe {
        super::join(
            roster.cast::<Roster>().read(),
            &*request.cast(),
            &mut *next.cast(),
            ctx.cast(),
            transmute::<Ptr, extern "C" fn(Raw, u32, u32, i32, i32, Text)>(emit),
        )
    }
}

pub(crate) unsafe fn name(name: Ptr, index: u32, out: Ptr) {
    unsafe { super::name(name.cast::<Text>().read(), index, out.cast::<Sink>().read()) }
}

pub(crate) unsafe fn uid(id: u32, out: Ptr) {
    unsafe { super::emit_uid(id, out.cast::<Sink>().read()) }
}

pub(crate) unsafe fn new_slot(roster: Ptr, next: Ptr) -> u32 {
    unsafe { super::new_slot(roster.cast::<Roster>().read(), &mut *next.cast()) }
}

pub(crate) unsafe fn bot_name(players: Ptr, out: Ptr) {
    unsafe {
        super::bot_name(
            players.cast::<Span<Seat>>().read(),
            out.cast::<Sink>().read(),
        )
    }
}

pub(crate) unsafe fn authority(
    players: Ptr,
    authority: Ptr,
    main: Ptr,
    avatar: Ptr,
    reserved: bool,
    affiliation: bool,
    team: i32,
) {
    unsafe {
        super::authority(
            players.cast::<Span<Seat>>().read(),
            &mut *authority.cast(),
            &mut *main.cast(),
            &mut *avatar.cast(),
            reserved,
            affiliation,
            team,
        )
    }
}

pub(crate) unsafe fn avatar_order(players: Ptr, peer: u8, main: u32, ctx: Ptr, emit: Ptr) {
    unsafe {
        super::avatar_order(
            players.cast::<Span<Seat>>().read(),
            peer,
            main,
            ctx.cast(),
            transmute::<Ptr, extern "C" fn(Raw, u32)>(emit),
        )
    }
}

pub(crate) unsafe fn choose_avatar(available: Ptr, is_main: bool, main_avatar: i32) -> i32 {
    unsafe { super::choose_avatar(available.cast::<Span<i32>>().read(), is_main, main_avatar) }
}

pub(crate) unsafe fn counts(roster: Ptr, humans: Ptr, openings: Ptr) {
    unsafe {
        super::counts(
            roster.cast::<Roster>().read(),
            &mut *humans.cast(),
            &mut *openings.cast(),
        )
    }
}

pub(crate) unsafe fn sync(roster: Ptr, meta: Ptr, sync: bool, ctx: Ptr, emit: Ptr) {
    unsafe {
        super::slots::sync(
            roster.cast::<Roster>().read(),
            meta.cast::<Meta>().read(),
            sync,
            ctx.cast(),
            transmute::<Ptr, super::slots::Emit>(emit),
        )
    }
}

pub(crate) unsafe fn save(roster: Ptr, meta: Ptr, out: Ptr) {
    unsafe {
        super::slots::save(
            roster.cast::<Roster>().read(),
            meta.cast::<Meta>().read(),
            out.cast::<Sink>().read(),
        )
    }
}

pub(crate) unsafe fn decode(data: Ptr, next: Ptr, ctx: Ptr, emit: Ptr) -> i32 {
    unsafe {
        super::slots::decode(
            data.cast::<Text>().read(),
            &mut *next.cast(),
            ctx.cast(),
            transmute::<Ptr, super::slots::Emit>(emit),
        )
    }
}

pub(crate) unsafe fn accepts(data: Ptr, humans: u64) -> i32 {
    unsafe { super::slots::accepts(data.cast::<Text>().read(), humans as usize) }
}

pub(crate) unsafe fn stage(
    data: Ptr,
    roster: Ptr,
    authority: Ptr,
    next: Ptr,
    ctx: Ptr,
    emit: Ptr,
) -> i32 {
    unsafe {
        super::slots::stage(
            data.cast::<Text>().read(),
            roster.cast::<Roster>().read(),
            &mut *authority.cast(),
            &mut *next.cast(),
            ctx.cast(),
            transmute::<Ptr, super::slots::Emit>(emit),
        )
    }
}

pub(crate) unsafe fn allowed(access: Ptr, action: i32) -> i32 {
    unsafe { super::controls::allowed(&*access.cast(), action) }
}

pub(crate) unsafe fn menu(index: i32, id: u32, leader: u32, client: bool, host: bool) -> i32 {
    super::controls::menu(index, id, leader, client, host)
}

pub(crate) unsafe fn team_limit(slots: Ptr) -> i32 {
    unsafe { super::controls::team_limit(slots.cast::<Span<SlotView>>().read()) }
}

pub(crate) unsafe fn style(bot: bool, slot: i32, global: i32, mode_pvp: bool) -> i32 {
    super::controls::bot_style(bot, slot, global, mode_pvp)
}

pub(crate) unsafe fn difficulty(choice: i32, mode: Ptr, global: f32) -> f32 {
    unsafe { super::controls::difficulty(choice, mode.cast::<f64>().as_ref(), global) }
}

pub(crate) unsafe fn color(team: i32, rgb: Ptr) {
    unsafe { super::controls::color(team, &mut *rgb.cast()) }
}

pub(crate) unsafe fn teams(
    mode: Ptr,
    campaign: Ptr,
    competitive: bool,
    forced: bool,
    build: bool,
    survival: bool,
    has_campaign: bool,
) -> i32 {
    unsafe {
        super::controls::teams(
            mode.cast::<Text>().read(),
            campaign.cast::<Text>().read(),
            competitive,
            forced,
            build,
            survival,
            has_campaign,
        )
    }
}

pub(crate) unsafe fn assigned_team(
    mode: Ptr,
    proposed: i32,
    current: i32,
    reserved: bool,
    competitive: bool,
    rule: i32,
) -> i32 {
    unsafe {
        super::controls::assigned_team(
            mode.cast::<Text>().read(),
            proposed,
            current,
            reserved,
            competitive,
            rule,
        )
    }
}

pub(crate) unsafe fn respawn(
    occupied: bool,
    waiting: bool,
    knockout: i32,
    same_body: bool,
    observed: Ptr,
) -> i32 {
    unsafe {
        super::controls::respawn(
            occupied,
            waiting,
            knockout,
            same_body,
            &mut *observed.cast(),
        )
    }
}

pub(crate) unsafe fn screen(
    players: Ptr,
    id: u32,
    peer: u8,
    screen: i32,
    other: Ptr,
    old: Ptr,
) -> i32 {
    unsafe {
        super::controls::screen(
            players.cast::<Span<Seat>>().read(),
            id,
            peer,
            screen,
            &mut *other.cast(),
            &mut *old.cast(),
        )
    }
}

pub(crate) unsafe fn swap(
    first: u32,
    second: u32,
    occupied_a: bool,
    occupied_b: bool,
    authority: Ptr,
) -> i32 {
    unsafe {
        super::controls::swap(
            first,
            second,
            occupied_a,
            occupied_b,
            &mut *authority.cast(),
        )
    }
}

pub(crate) unsafe fn local_join(
    roster: Ptr,
    active: bool,
    automatic: bool,
    waiting: bool,
    late: bool,
    migrating: bool,
) -> i32 {
    unsafe {
        super::controls::local_join(
            roster.cast::<Roster>().read(),
            active,
            automatic,
            waiting,
            late,
            migrating,
        )
    }
}
