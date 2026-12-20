//! A deterministic, fixed-point subset of AngelScript for session mods.
//! The compiler and verifier run during setup. The simulation executes only
//! forward jumps and accumulates effects privately until all hooks succeed.
mod math;
use crate::{
    model::{Actor, HZ, Id, M, State, rng},
    mods::Effect,
};
use math::{Math, Value};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const MAX_SOURCE: usize = 64 * 1024;
const MAX_OPS: usize = 2048;
const MAX_VALUES: usize = 64;
const MAX_LOCALS: usize = 32;
const MAX_DEPTH: usize = 24;
const MAX_EFFECTS: usize = 32;
pub const MEMORY_SLOTS: usize = 16;
pub type Memory = [i32; MEMORY_SLOTS];
type Result<T> = std::result::Result<T, String>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Image")]
pub struct Program {
    tick: Code,
    kill: Code,
    #[serde(default)]
    events: BTreeMap<Event, Code>,
    #[serde(skip)]
    salt: u64,
}
#[derive(Serialize, Deserialize)]
struct Image {
    tick: Code,
    kill: Code,
    #[serde(default)]
    events: BTreeMap<Event, Code>,
}
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
struct Code {
    locals: Vec<Ty>,
    ops: Vec<Op>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Ty {
    Fixed,
    Vec3,
    Int,
    Uint,
    Bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Var {
    Tick,
    Hz,
    Id,
    Kills,
    Team,
    Hp,
    MaxHp,
    Bleed,
    Armor,
    Xp,
    TotalKills,
    Deaths,
    Assists,
    Round,
    Wave,
    Battery,
    Score,
    Alive,
    Bot,
    Grounded,
    Armed,
    Wolf,
    Carrier,
    Vip,
    Checkpoint,
    Chapter,
    Position,
    Velocity,
    Facing,
    TimeStep,
    Time,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Bin {
    Plus,
    Minus,
    Times,
    Divide,
    Mod,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Fx {
    Mend,
    Armor,
    Experience,
    Haste,
    Damage,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Op {
    Fixed(i32),
    Math(Math),
    Axis(u8),
    SetAxis(u8, u8),
    Int(i32),
    Uint(u32),
    Bool(bool),
    Read(Var),
    Load(u8),
    Store(u8),
    Neg,
    Not,
    Cast(Ty),
    Binary(Bin, Ty),
    Rand,
    Call(Fx),
    Jump(u16),
    When(bool, u16),
    Return,
    Recall,
    Remember,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
enum Event {
    Death,
    Respawn,
    Round,
    Battery,
    Wave,
    Checkpoint,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Events {
    pub death: bool,
    pub respawn: bool,
    pub round: bool,
    pub battery: bool,
    pub wave: bool,
    pub checkpoint: bool,
}
impl Event {
    fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "OnDeath" => Self::Death,
            "OnRespawn" => Self::Respawn,
            "OnRound" => Self::Round,
            "OnBattery" => Self::Battery,
            "OnWave" => Self::Wave,
            "OnCheckpoint" => Self::Checkpoint,
            _ => return None,
        })
    }
    fn active(self, e: Events) -> bool {
        match self {
            Self::Death => e.death,
            Self::Respawn => e.respawn,
            Self::Round => e.round,
            Self::Battery => e.battery,
            Self::Wave => e.wave,
            Self::Checkpoint => e.checkpoint,
        }
    }
}

impl TryFrom<Image> for Program {
    type Error = String;
    fn try_from(image: Image) -> Result<Self> {
        if image.tick.ops.is_empty() && image.kill.ops.is_empty() && image.events.is_empty() {
            return Err("missing session hook".into());
        }
        validate(&image.tick)?;
        validate(&image.kill)?;
        for code in image.events.values() {
            validate(code)?;
        }
        let bytes = rmp_serde::to_vec(&image).map_err(|e| e.to_string())?;
        let salt = u64::from_le_bytes(blake3::hash(&bytes).as_bytes()[..8].try_into().unwrap());
        Ok(Self {
            tick: image.tick,
            kill: image.kill,
            events: image.events,
            salt,
        })
    }
}

impl Ty {
    fn parse(s: &str) -> Option<Self> {
        match s {
            "int" => Some(Self::Int),
            "uint" => Some(Self::Uint),
            "bool" => Some(Self::Bool),
            "float" | "double" => Some(Self::Fixed),
            "vec3" => Some(Self::Vec3),
            _ => None,
        }
    }
    fn promote(self, rhs: Self) -> Result<Self> {
        match (self, rhs) {
            (Self::Bool, Self::Bool) => Ok(Self::Bool),
            (Self::Bool, _) | (_, Self::Bool) => Err("cannot combine bool and integer".into()),
            (Self::Vec3, _) | (_, Self::Vec3) => Err("vec3 requires a vector expression".into()),
            (Self::Fixed, _) | (_, Self::Fixed) => Ok(Self::Fixed),
            (Self::Int, Self::Int) => Ok(Self::Int),
            _ => Ok(Self::Uint),
        }
    }
    fn checked(self, value: i64) -> Result<i64> {
        let valid = match self {
            Self::Fixed | Self::Vec3 => false,
            Self::Int => i32::try_from(value).is_ok(),
            Self::Uint => u32::try_from(value).is_ok(),
            Self::Bool => matches!(value, 0 | 1),
        };
        valid
            .then_some(value)
            .ok_or_else(|| format!("{self:?} range exceeded"))
    }
}
impl Bin {
    fn result(self, kind: Ty) -> Result<Ty> {
        use Bin::*;
        match (self, kind) {
            (Eq | Ne, _) => Ok(Ty::Bool),
            (_, Ty::Bool) => Err("expected an integer".into()),
            (Lt | Le | Gt | Ge, _) => Ok(Ty::Bool),
            _ => Ok(kind),
        }
    }
    fn apply(self, kind: Ty, l: i64, r: i64) -> Result<i64> {
        use Bin::*;
        let value = match self {
            Plus => l.checked_add(r),
            Minus => l.checked_sub(r),
            Times => l.checked_mul(r),
            Divide => l.checked_div(r),
            Mod => l.checked_rem(r),
            Eq => Some(i64::from(l == r)),
            Ne => Some(i64::from(l != r)),
            Lt => Some(i64::from(l < r)),
            Le => Some(i64::from(l <= r)),
            Gt => Some(i64::from(l > r)),
            Ge => Some(i64::from(l >= r)),
        }
        .ok_or("division by zero or arithmetic overflow")?;
        self.result(kind)?.checked(value)
    }
}
impl Fx {
    fn parse(s: &str) -> Option<Self> {
        match s {
            "Mend" => Some(Self::Mend),
            "Armor" => Some(Self::Armor),
            "Experience" => Some(Self::Experience),
            "Haste" => Some(Self::Haste),
            "Damage" => Some(Self::Damage),
            _ => None,
        }
    }
    fn effect(self, n: i64) -> Result<Effect> {
        let range = "effect outside its 16-bit range";
        match self {
            Self::Mend => u16::try_from(n).map(Effect::Mend),
            Self::Armor => u16::try_from(n).map(Effect::Armor),
            Self::Experience => u16::try_from(n).map(Effect::Experience),
            Self::Haste => i16::try_from(n).map(Effect::Haste),
            Self::Damage => i16::try_from(n).map(Effect::Damage),
        }
        .map_err(|_| range.to_owned())
    }
}
impl Var {
    fn parse(s: &str) -> Option<Self> {
        use Var::*;
        Some(match s {
            "tick" => Tick,
            "HZ" => Hz,
            "id" => Id,
            "kills" => Kills,
            "team" => Team,
            "hp" => Hp,
            "max_hp" => MaxHp,
            "bleed" => Bleed,
            "armor" => Armor,
            "xp" => Xp,
            "total_kills" => TotalKills,
            "deaths" => Deaths,
            "assists" => Assists,
            "round" => Round,
            "wave" => Wave,
            "battery" => Battery,
            "score" => Score,
            "alive" => Alive,
            "bot" => Bot,
            "grounded" => Grounded,
            "armed" => Armed,
            "wolf" => Wolf,
            "carrier" => Carrier,
            "vip" => Vip,
            "checkpoint" => Checkpoint,
            "chapter" => Chapter,
            "position" => Position,
            "velocity" => Velocity,
            "facing" => Facing,
            "time_step" => TimeStep,
            "time" => Time,
            _ => return None,
        })
    }
    fn kind(self) -> Ty {
        match self {
            Self::Bot
            | Self::Alive
            | Self::Grounded
            | Self::Armed
            | Self::Wolf
            | Self::Carrier
            | Self::Vip => Ty::Bool,
            Self::Position | Self::Velocity | Self::Facing => Ty::Vec3,
            Self::Time | Self::TimeStep => Ty::Fixed,
            Self::Id | Self::Xp => Ty::Uint,
            _ => Ty::Int,
        }
    }
    fn value(self, ctx: &Context<'_>) -> Result<Value> {
        let Context {
            s, id, a, kills, ..
        } = *ctx;
        let n = match self {
            Self::Position => return Ok(Value::from_vector(a.pos)),
            Self::Velocity => return Ok(Value::from_vector(a.vel.scale(HZ as i32, 1))),
            Self::Facing => return Ok(Value::from_vector(a.facing)),
            Self::TimeStep => return Ok(Value::Fixed((M + HZ as i32 / 2) / HZ as i32)),
            Self::Time => {
                return Ok(Value::Fixed(
                    (i128::from(s.tick) * i128::from(M) / i128::from(HZ))
                        .try_into()
                        .map_err(|_| "time exceeds fixed precision")?,
                ));
            }
            Self::Tick => i64::try_from(s.tick).map_err(|_| "tick range exceeded")?,
            Self::Hz => HZ.into(),
            Self::Kills => kills.into(),
            Self::Id => id.into(),
            Self::Team => a.team.into(),
            Self::Hp => a.hp.into(),
            Self::MaxHp => a.max_hp.into(),
            Self::Bleed => a.bleed.into(),
            Self::Armor => a.armor.into(),
            Self::Xp => a.xp.into(),
            Self::TotalKills => a.kills.into(),
            Self::Deaths => a.deaths.into(),
            Self::Assists => a.assists.into(),
            Self::Round => s.game.round.into(),
            Self::Wave => s.game.wave.into(),
            Self::Battery => s.game.battery.into(),
            Self::Score => s.game.scores.get(&a.team).copied().unwrap_or(0).into(),
            Self::Alive => a.alive().into(),
            Self::Bot => a.bot.into(),
            Self::Grounded => a.grounded.into(),
            Self::Armed => {
                (a.gear != crate::model::Gear::Empty || crate::modes::has_blade(s, id)).into()
            }
            Self::Wolf => (s.game.juggernaut == Some(id)).into(),
            Self::Carrier => s.game.flags.values().any(|f| f.carrier == Some(id)).into(),
            Self::Vip => (s.game.vips.get(&a.team) == Some(&id)).into(),
            Self::Checkpoint => s.game.campaign.as_ref().map_or(0, |c| c.reached as i64),
            Self::Chapter => s.game.campaign.as_ref().map_or(0, |c| c.index as i64 + 1),
        };
        self.kind().checked(n).map(Value::Number)
    }
}

// Validate all reachable paths. Each merge must present the same stack
// shape. Forward-only jumps allow a single pass and give a hard cost bound
// independent of the values supplied by gameplay or a replay.
fn validate(code: &Code) -> Result<()> {
    use Op::*;
    let len = code.ops.len();
    if len > MAX_OPS || code.locals.len() > MAX_LOCALS {
        return Err("script exceeds the bytecode limits".into());
    }
    if len == 0 {
        return Ok(());
    }
    let mut incoming = vec![None; len + 1];
    incoming[0] = Some(Vec::new());
    for (pc, &op) in code.ops.iter().enumerate() {
        if let Jump(t) | When(_, t) = op
            && (usize::from(t) <= pc || usize::from(t) > len)
        {
            return Err("invalid branch target".into());
        }
        let Some(mut stack) = incoming[pc].take() else {
            continue;
        };
        let expect = |stack: &mut Vec<Ty>, kind: Ty| {
            if stack.pop() == Some(kind) {
                Ok(())
            } else {
                Err("script stack type mismatch")
            }
        };
        let merge = |dst: &mut Option<Vec<Ty>>, values: &[Ty]| {
            if let Some(kinds) = dst {
                if kinds != values {
                    return Err("incompatible branch stack");
                }
            } else {
                *dst = Some(values.to_vec())
            }
            Ok(())
        };
        let local = |id: u8| code.locals.get(id as usize).copied().ok_or("unknown local");
        match op {
            Fixed(_) => stack.push(Ty::Fixed),
            Math(op) => {
                let (args, result) = op.signature();
                for &ty in args.iter().rev() {
                    expect(&mut stack, ty)?;
                }
                stack.push(result);
            }
            Axis(axis) => {
                if axis >= 3 {
                    return Err("invalid component".into());
                }
                expect(&mut stack, Ty::Vec3)?;
                stack.push(Ty::Fixed);
            }
            SetAxis(i, axis) => {
                if axis >= 3 || local(i)? != Ty::Vec3 {
                    return Err("invalid component write".into());
                }
                expect(&mut stack, Ty::Fixed)?;
            }
            Int(_) => stack.push(Ty::Int),
            Uint(_) => stack.push(Ty::Uint),
            Bool(_) => stack.push(Ty::Bool),
            Read(var) => stack.push(var.kind()),
            Load(id) => stack.push(local(id)?),
            Store(id) => expect(&mut stack, local(id)?)?,
            Remember => {
                expect(&mut stack, Ty::Int)?;
                expect(&mut stack, Ty::Int)?;
            }
            Neg => {
                if !matches!(stack.last(), Some(Ty::Int | Ty::Fixed | Ty::Vec3)) {
                    return Err("cannot negate operand".into());
                }
            }
            Rand | Recall => {
                expect(&mut stack, Ty::Int)?;
                stack.push(Ty::Int);
            }
            Not => {
                expect(&mut stack, Ty::Bool)?;
                stack.push(Ty::Bool);
            }
            Cast(kind) => {
                if matches!(kind, Ty::Bool | Ty::Vec3)
                    || !matches!(stack.pop(), Some(Ty::Int | Ty::Uint | Ty::Fixed))
                {
                    return Err("invalid cast".into());
                }
                stack.push(kind);
            }
            Binary(op, kind) => {
                let right = stack.pop().ok_or("missing rhs")?;
                let left = stack.pop().ok_or("missing lhs")?;
                if op.kind(left, right)? != kind {
                    return Err("incorrect operand types".into());
                }
                stack.push(op.result(kind)?);
            }
            Call(_) => expect(&mut stack, Ty::Int)?,
            Jump(t) => {
                merge(&mut incoming[usize::from(t)], &stack)?;
                continue;
            }
            When(_, t) => {
                expect(&mut stack, Ty::Bool)?;
                merge(&mut incoming[usize::from(t)], &stack)?;
            }
            Return => {
                if !stack.is_empty() {
                    return Err("return with operands".into());
                }
                continue;
            }
        }
        if stack.len() > MAX_VALUES {
            return Err("script expression too complex".into());
        }
        merge(&mut incoming[pc + 1], &stack)?;
    }
    if incoming[len]
        .as_ref()
        .is_some_and(|stack| !stack.is_empty())
    {
        return Err("unfinished expression".into());
    }
    Ok(())
}

struct Context<'a> {
    s: &'a State,
    id: Id,
    kills: u32,
    a: &'a Actor,
    salt: u64,
}
fn slot(index: i64) -> Result<usize> {
    usize::try_from(index)
        .ok()
        .filter(|&n| n < MEMORY_SLOTS)
        .ok_or_else(|| format!("memory slot {index} is outside 0..{MEMORY_SLOTS}"))
}
fn execute(
    code: &Code,
    ctx: &Context<'_>,
    stream: u32,
    effects: &mut Vec<Effect>,
    memory: &mut Memory,
) -> Result<()> {
    use Op::*;
    let mut locals = [Value::Number(0); MAX_LOCALS];
    for (x, ty) in locals.iter_mut().zip(&code.locals) {
        *x = match ty {
            Ty::Fixed => Value::Fixed(0),
            Ty::Vec3 => Value::Vector([0; 3]),
            _ => Value::Number(0),
        };
    }
    let mut values = [Value::Number(0); MAX_VALUES];
    let mut top = 0usize;
    let mut pc = 0;
    // Stack bounds, all local indices and branch targets are verified when
    // Program is constructed. There is no mutable bytecode API.
    macro_rules! pop {
        () => {{
            top -= 1;
            values[top]
        }};
    }
    while pc < code.ops.len() {
        let op = code.ops[pc];
        pc += 1;
        let value = match op {
            Fixed(n) => Value::Fixed(n),
            Math(calc) => {
                let count = calc.signature().0.len();
                top -= count;
                calc.eval(&values[top..top + count], || {
                    rng(
                        ctx.s.seed ^ ctx.salt,
                        ctx.s.tick,
                        ctx.id,
                        stream + pc as u32,
                    )
                })?
            }
            Axis(k) => Value::Fixed(pop!().components()?[k as usize]),
            SetAxis(i, k) => {
                let mut value = locals[i as usize].components()?;
                value[k as usize] = pop!().real()?;
                locals[i as usize] = Value::Vector(value);
                continue;
            }
            Int(n) => Value::Number(n.into()),
            Uint(n) => Value::Number(n.into()),
            Bool(b) => Value::Number(b.into()),
            Read(var) => var.value(ctx)?,
            Load(i) => locals[i as usize],
            Store(i) => {
                locals[i as usize] = pop!();
                continue;
            }
            Recall => Value::Number(i64::from(memory[slot(pop!().integer()?)?])),
            Remember => {
                let value =
                    i32::try_from(pop!().integer()?).map_err(|_| "memory value exceeds int")?;
                memory[slot(pop!().integer()?)?] = value;
                continue;
            }
            Neg => pop!().neg()?,
            Not => Value::Number(i64::from(pop!().integer()? == 0)),
            Cast(kind) => pop!().cast(kind)?,
            Binary(op, kind) => {
                let r = pop!();
                let l = pop!();
                op.binary(kind, l, r)?
            }
            Rand => {
                let n = pop!().integer()?;
                if n <= 0 {
                    return Err("rand requires a positive bound".into());
                }
                Value::Number(
                    (rng(
                        ctx.s.seed ^ ctx.salt,
                        ctx.s.tick,
                        ctx.id,
                        stream + pc as u32,
                    ) % (n as u64)) as i64,
                )
            }
            Call(effect) => {
                if effects.len() >= MAX_EFFECTS {
                    return Err("effect budget exceeded".into());
                }
                effects.push(effect.effect(pop!().integer()?)?);
                continue;
            }
            Jump(t) => {
                pc = t.into();
                continue;
            }
            When(condition, t) => {
                if (pop!().integer()? != 0) == condition {
                    pc = t.into();
                }
                continue;
            }
            Return => break,
        };
        values[top] = value;
        top += 1;
    }
    Ok(())
}
/// Preview a standalone program with fresh memory. A program's code does not
/// identify its owner, so this function never infers a module ID from bytecode.
pub fn run(program: &Program, s: &State, id: Id, kills: u32) -> Result<Vec<Effect>> {
    run_with_memory(program, s, id, kills, Memory::default()).map(|(effects, _)| effects)
}

/// Hooks share a private copy. Writes and rewards leave this transaction
/// only on success. The caller also waits for every other actor in the module.
pub fn run_with_memory(
    program: &Program,
    s: &State,
    id: Id,
    kills: u32,
    memory: Memory,
) -> Result<(Vec<Effect>, Memory)> {
    run_events(program, s, id, kills, memory, Events::default())
}

/// Host and replay send the same immutable event summary per actor. Hook
/// order is fixed by the Event enum even if source declaration order differs.
pub fn run_events(
    program: &Program,
    s: &State,
    id: Id,
    kills: u32,
    mut memory: Memory,
    events: Events,
) -> Result<(Vec<Effect>, Memory)> {
    let a = s.actors.get(&id).ok_or("missing script actor")?;
    let ctx = Context {
        s,
        id,
        a,
        kills,
        salt: program.salt,
    };
    let mut effects = Vec::new();
    execute(&program.tick, &ctx, 0, &mut effects, &mut memory)
        .map_err(|e| format!("OnTick: {e}"))?;
    if kills > 0 {
        execute(&program.kill, &ctx, 4096, &mut effects, &mut memory)
            .map_err(|e| format!("OnKill: {e}"))?;
    }
    for (&event, code) in &program.events {
        if event.active(events) {
            execute(
                code,
                &ctx,
                (2 + event as u32) * 4096,
                &mut effects,
                &mut memory,
            )
            .map_err(|e| format!("On{event:?}: {e}"))?;
        }
    }
    Ok((effects, memory))
}

#[derive(Clone, Copy)]
struct Token<'s> {
    text: &'s str,
    offset: usize,
}

fn location(src: &str, at: usize) -> String {
    let before = &src[..at];
    let line = 1 + before.bytes().filter(|&b| b == b'\n').count();
    let column = 1 + before
        .rsplit('\n')
        .next()
        .unwrap_or_default()
        .chars()
        .count();
    format!("{line}:{column}")
}
fn ident(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}
fn lex(src: &str) -> Result<Vec<Token<'_>>> {
    if src.len() > MAX_SOURCE {
        return Err("source exceeds 64 KiB".into());
    }
    let bytes = src.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let begin = i;
        let b = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if src[i..].starts_with("//") {
            i += src[i..].find('\n').unwrap_or(bytes.len() - i);
            continue;
        }
        if src[i..].starts_with("/*") {
            let Some(end) = src[i + 2..].find("*/") else {
                return Err(format!("{} unterminated block comment", location(src, i)));
            };
            i += end + 4;
            continue;
        }
        if b.is_ascii_digit() || b == b'.' && bytes.get(i + 1).is_some_and(u8::is_ascii_digit) {
            while bytes.get(i).is_some_and(u8::is_ascii_digit) {
                i += 1;
            }
            if bytes.get(i) == Some(&b'.') {
                i += 1;
                while bytes.get(i).is_some_and(u8::is_ascii_digit) {
                    i += 1;
                }
            }
            if matches!(bytes.get(i), Some(b'e' | b'E')) {
                i += 1;
                if matches!(bytes.get(i), Some(b'-' | b'+')) {
                    i += 1;
                }
                while bytes.get(i).is_some_and(u8::is_ascii_digit) {
                    i += 1;
                }
            }
            if matches!(bytes.get(i), Some(b'u' | b'U' | b'f' | b'F')) {
                i += 1;
            }
        } else if ident(b) {
            i += 1;
            while i < bytes.len() && (ident(bytes[i]) || bytes[i].is_ascii_digit()) {
                i += 1;
            }
        } else if matches!(
            bytes.get(i..i + 2),
            Some(
                b"=="
                    | b"!="
                    | b"<="
                    | b">="
                    | b"&&"
                    | b"||"
                    | b"+="
                    | b"-="
                    | b"*="
                    | b"/="
                    | b"%="
                    | b"++"
                    | b"--"
            )
        ) {
            i += 2;
        } else if b"{}();,.=+-*/%<>!?:".contains(&b) {
            i += 1;
        } else {
            return Err(format!("{} unsupported character", location(src, i)));
        }
        if i - begin > 96 || out.len() >= 8192 {
            return Err(format!("{} token budget exceeded", location(src, begin)));
        }
        out.push(Token {
            text: &src[begin..i],
            offset: begin,
        });
    }
    out.push(Token {
        text: "",
        offset: bytes.len(),
    });
    Ok(out)
}
#[derive(Clone, Copy)]
struct Local {
    index: u8,
    kind: Ty,
    constant: bool,
}
fn real(token: &str) -> Result<i32> {
    crate::import::fixed(token.strip_suffix(['f', 'F']).unwrap_or(token))
        .ok_or_else(|| "invalid or out-of-range decimal".into())
}
fn axis(token: &str) -> Result<u8> {
    match token {
        "x" => Ok(0),
        "y" => Ok(1),
        "z" => Ok(2),
        _ => Err("unknown vector component".into()),
    }
}
fn hook(name: &str) -> bool {
    matches!(name, "OnTick" | "OnKill") || Event::parse(name).is_some()
}
#[derive(Clone)]
struct Function<'s> {
    body: usize,
    args: Vec<(&'s str, Ty, bool)>,
    result: Option<Ty>,
}
struct Frame<'s> {
    name: &'s str,
    result: Option<Ty>,
    exits: Vec<usize>,
}
#[derive(Default)]
struct Loop {
    breaks: Vec<usize>,
    continues: Vec<usize>,
}

struct Parser<'s> {
    functions: BTreeMap<&'s str, Function<'s>>,
    constants: BTreeMap<&'s str, (Ty, Op)>,
    frames: Vec<Frame<'s>>,
    loops: Vec<Loop>,
    call_depth: usize,
    remaining: usize,
    tokens: Vec<Token<'s>>,
    cursor: usize,
    scopes: Vec<BTreeMap<&'s str, Local>>,
    code: Code,
}

impl<'s> Parser<'s> {
    fn peek(&self) -> &'s str {
        self.tokens[self.cursor].text
    }
    fn next(&mut self) -> Result<&'s str> {
        let current = self.peek();
        if current.is_empty() {
            return Err("unexpected end of script".into());
        }
        self.cursor += 1;
        Ok(current)
    }
    fn take(&mut self, text: &str) -> bool {
        if self.peek() == text {
            self.cursor += 1;
            true
        } else {
            false
        }
    }
    fn expect(&mut self, text: &str) -> Result<()> {
        if self.take(text) {
            Ok(())
        } else {
            Err(format!("expected '{text}', found '{}'", self.peek()))
        }
    }
    fn emit(&mut self, op: Op) -> Result<usize> {
        let index = self.code.ops.len();
        if index >= MAX_OPS {
            return Err("hook too large".into());
        }
        self.code.ops.push(op);
        Ok(index)
    }
    fn patch(&mut self, index: usize) {
        let after = self.code.ops.len() as u16;
        match &mut self.code.ops[index] {
            Op::Jump(target) | Op::When(_, target) => *target = after,
            _ => unreachable!("patch called on a non-branch"),
        }
    }
    // Parse signatures before bodies so library functions may follow hooks.
    // Calls are expanded into checked, acyclic instructions at compile time.
    fn hooks(&mut self) -> Result<Program> {
        let mut image = Image {
            tick: Code::default(),
            kill: Code::default(),
            events: BTreeMap::new(),
        };
        while !self.peek().is_empty() {
            if self.take("const") {
                let ty = Ty::parse(self.next()?).ok_or("expected constant type")?;
                let name = self.next()?;
                self.check_name(name)?;
                self.expect("=")?;
                let value = match ty {
                    Ty::Vec3 => return Err("module constants require scalar literals".into()),
                    Ty::Fixed => {
                        let sign = if self.take("-") { -1 } else { 1 };
                        Op::Fixed(sign * real(self.next()?)?)
                    }
                    Ty::Int => Op::Int(
                        self.integer()?
                            .try_into()
                            .map_err(|_| "constant exceeds int")?,
                    ),
                    Ty::Uint => Op::Uint(
                        self.integer()?
                            .try_into()
                            .map_err(|_| "constant exceeds uint")?,
                    ),
                    Ty::Bool => Op::Bool(match self.next()? {
                        "true" => true,
                        "false" => false,
                        _ => return Err("constant requires boolean literal".into()),
                    }),
                };
                self.constants.insert(name, (ty, value));
                self.expect(";")?;
                continue;
            }
            let result = if self.take("void") {
                None
            } else {
                Some(Ty::parse(self.next()?).ok_or("expected function return type")?)
            };
            let name = self.next()?;
            let hook = hook(name);
            if self.functions.contains_key(name) {
                return Err(format!("duplicate function {name}"));
            }
            if !hook {
                self.check_name(name)?;
            }
            self.expect("(")?;
            let mut args = vec![];
            while self.peek() != ")" {
                if !args.is_empty() {
                    self.expect(",")?;
                }
                let constant = self.take("const");
                let kind = Ty::parse(self.next()?).ok_or("expected parameter type")?;
                let param = self.next()?;
                self.check_name(param)?;
                if args.iter().any(|&(p, _, _)| p == param) {
                    return Err("duplicate function parameter".into());
                }
                if args.len() >= MAX_LOCALS {
                    return Err("too many function parameters".into());
                }
                args.push((param, kind, constant));
            }
            self.expect(")")?;
            if hook && (result.is_some() || !args.is_empty()) {
                return Err(format!("{name} must have signature void {name}()"));
            }
            let body = self.cursor;
            self.expect("{")?;
            let mut depth = 1;
            while depth > 0 {
                match self.next()? {
                    "{" => depth += 1,
                    "}" => depth -= 1,
                    _ => {}
                }
            }
            self.functions.insert(name, Function { body, args, result });
        }
        let names: Vec<_> = self.functions.keys().copied().collect();
        for name in names {
            self.code = Code::default();
            self.scopes.clear();
            self.cursor = self.functions[name].body;
            if !hook(name) {
                // Compile even unused helpers so an invalid API call, type
                // error or recursion in a library fails at import.
                self.inline(name, false)?;
                continue;
            }
            self.statement(0)?;
            self.emit(Op::Return)?;
            let out = match name {
                "OnTick" => &mut image.tick,
                "OnKill" => &mut image.kill,
                _ => image.events.entry(Event::parse(name).unwrap()).or_default(),
            };
            *out = std::mem::take(&mut self.code);
        }
        image.try_into()
    }
    fn check_name(&self, name: &str) -> Result<()> {
        if !ident(name.as_bytes()[0])
            || hook(name)
            || Ty::parse(name).is_some()
            || Var::parse(name).is_some()
            || Math::parse(name).is_some()
            || name == "this_mo"
            || Fx::parse(name).is_some()
            || self.functions.contains_key(name)
            || self.constants.contains_key(name)
            || matches!(
                name,
                "if" | "else"
                    | "true"
                    | "false"
                    | "const"
                    | "return"
                    | "void"
                    | "rand"
                    | "Recall"
                    | "Remember"
                    | "for"
                    | "while"
                    | "break"
                    | "continue"
            )
        {
            return Err(format!("invalid identifier {name}"));
        }
        Ok(())
    }
    fn allocate(&mut self, kind: Ty) -> Result<u8> {
        if self.code.locals.len() >= MAX_LOCALS {
            return Err("too many locals".into());
        }
        let index = self.code.locals.len() as u8;
        self.code.locals.push(kind);
        Ok(index)
    }
    fn inline(&mut self, name: &'s str, call: bool) -> Result<Option<Ty>> {
        let f = self.functions[name].clone();
        if self.frames.len() >= 8 || self.frames.iter().any(|frame| frame.name == name) {
            return Err(format!("recursive or excessive calls to {name}"));
        }
        if call {
            self.expect("(")?;
            for (i, &(_, kind, _)) in f.args.iter().enumerate() {
                if i > 0 {
                    self.expect(",")?;
                }
                let actual = self.expression(1, self.call_depth + 1)?;
                self.convert(actual, kind)?;
            }
            self.expect(")")?;
        }
        let mut scope = BTreeMap::new();
        for &(arg, kind, constant) in f.args.iter().rev() {
            let index = self.allocate(kind)?;
            if call {
                self.emit(Op::Store(index))?;
            }
            scope.insert(
                arg,
                Local {
                    kind,
                    index,
                    constant,
                },
            );
        }
        let caller = std::mem::replace(&mut self.scopes, vec![scope]);
        let cursor = std::mem::replace(&mut self.cursor, f.body);
        let loops = std::mem::take(&mut self.loops);
        let start = self.code.ops.len();
        self.frames.push(Frame {
            name,
            result: f.result,
            exits: vec![],
        });
        self.statement(0)?;
        if f.result.is_some() && self.falls_through(start) {
            return Err(format!("missing return in {name}"));
        }
        for jump in self.frames.pop().unwrap().exits {
            self.patch(jump);
        }
        self.cursor = cursor;
        self.scopes = caller;
        self.loops = loops;
        Ok(f.result)
    }
    fn invoke(&mut self, name: &'s str) -> Result<Option<Ty>> {
        // Include nested argument evaluation in the limit before a callee
        // frame is pushed.
        if self.call_depth >= 8 {
            return Err("call nesting limit exceeded".into());
        }
        self.call_depth += 1;
        let result = self.inline(name, true);
        self.call_depth -= 1;
        result
    }
    fn falls_through(&self, start: usize) -> bool {
        let mut live = vec![false; self.code.ops.len() + 1];
        live[start] = true;
        for i in start..self.code.ops.len() {
            if !live[i] {
                continue;
            }
            match self.code.ops[i] {
                Op::Jump(0) | Op::Return => {}
                Op::Jump(to) => live[to as usize] = true,
                Op::When(_, to) => {
                    live[to as usize] = true;
                    live[i + 1] = true;
                }
                _ => live[i + 1] = true,
            }
        }
        *live.last().unwrap()
    }
    fn integer(&mut self) -> Result<i64> {
        let neg = self.take("-");
        let token = self.next()?;
        let n = match self.constants.get(token) {
            Some((_, Op::Int(n))) => i64::from(*n),
            Some((_, Op::Uint(n))) => i64::from(*n),
            _ => token
                .trim_end_matches(['u', 'U'])
                .parse::<i64>()
                .map_err(|_| "integer literal or integer constant required")?,
        };
        Ok(if neg { -n } else { n })
    }
    fn bounded_for(&mut self, depth: usize) -> Result<()> {
        self.expect("(")?;
        let kind = Ty::parse(self.next()?)
            .filter(|t| matches!(t, Ty::Int | Ty::Uint))
            .ok_or("expected integer loop counter")?;
        let counter = self.next()?;
        self.check_name(counter)?;
        self.expect("=")?;
        let mut n = kind.checked(self.integer()?)?;
        self.expect(";")?;
        self.expect(counter)?;
        let comparison = self.next()?;
        let limit = kind.checked(self.integer()?)?;
        self.expect(";")?;
        let step = if matches!(self.peek(), "++" | "--") {
            let step = if self.next()? == "++" { 1 } else { -1 };
            self.expect(counter)?;
            step
        } else {
            self.expect(counter)?;
            match self.next()? {
                "++" => 1,
                "--" => -1,
                "+=" => kind.checked(self.integer()?)?,
                "-=" => -kind.checked(self.integer()?)?,
                _ => return Err("expected constant increment".into()),
            }
        };
        self.expect(")")?;
        let cond = |i| match comparison {
            "<" if step > 0 => Ok(i < limit),
            "<=" if step > 0 => Ok(i <= limit),
            ">" if step < 0 => Ok(i > limit),
            ">=" if step < 0 => Ok(i >= limit),
            _ => Err("loop must advance toward a constant bound"),
        };
        let index = self.allocate(kind)?;
        self.scopes.push(BTreeMap::from([(
            counter,
            Local {
                kind,
                index,
                constant: true,
            },
        )]));
        self.loops.push(Loop::default());
        let body = self.cursor;
        let locals = self.code.locals.len();
        let mut iterations = 0;
        loop {
            let active = cond(n)?;
            if !active && iterations > 0 {
                break;
            }
            if iterations >= 64 {
                return Err("loop exceeds 64 iterations".into());
            }
            if !active {
                let jump = self.emit(Op::Jump(0))?;
                self.loops.last_mut().unwrap().breaks.push(jump);
            }
            // The same lexical locals are written on every expansion.
            self.code.locals.truncate(locals);
            self.emit(if kind == Ty::Uint {
                Op::Uint(n as u32)
            } else {
                Op::Int(n as i32)
            })?;
            self.emit(Op::Store(index))?;
            self.cursor = body;
            self.child(depth)?;
            for jump in std::mem::take(&mut self.loops.last_mut().unwrap().continues) {
                self.patch(jump);
            }
            if !active {
                break;
            }
            iterations += 1;
            n = kind.checked(n + step)?;
        }
        for jump in self.loops.pop().unwrap().breaks {
            self.patch(jump);
        }
        self.scopes.pop();
        Ok(())
    }
    fn local(&self, name: &str) -> Result<Local> {
        self.scopes
            .iter()
            .rev()
            .find_map(|s| s.get(name).copied())
            .ok_or_else(|| format!("unknown or read-only variable '{name}'"))
    }
    fn child(&mut self, depth: usize) -> Result<()> {
        self.scopes.push(BTreeMap::new());
        self.statement(depth + 1)?;
        self.scopes.pop();
        Ok(())
    }
    fn statement(&mut self, depth: usize) -> Result<()> {
        if depth >= MAX_DEPTH {
            return Err("statement nesting limit exceeded".into());
        }
        self.remaining = self
            .remaining
            .checked_sub(1)
            .ok_or("module expansion budget exceeded")?;
        if self.take("for") {
            return self.bounded_for(depth);
        }
        if matches!(self.peek(), "break" | "continue") {
            let exiting = self.next()? == "break";
            let jump = self.emit(Op::Jump(0))?;
            let control = self.loops.last_mut().ok_or("loop control outside loop")?;
            if exiting {
                control.breaks.push(jump);
            } else {
                control.continues.push(jump);
            }
            return self.expect(";");
        }
        if self.take("{") {
            self.scopes.push(BTreeMap::new());
            while !self.take("}") {
                self.statement(depth + 1)?;
            }
            self.scopes.pop();
            return Ok(());
        }
        if self.take("if") {
            self.expect("(")?;
            if self.expression(1, 0)? != Ty::Bool {
                return Err("if condition must be bool".into());
            }
            self.expect(")")?;
            let failed = self.emit(Op::When(false, 0))?;
            self.child(depth)?;
            if self.take("else") {
                let done = self.emit(Op::Jump(0))?;
                self.patch(failed);
                self.child(depth)?;
                self.patch(done);
            } else {
                self.patch(failed);
            }
            return Ok(());
        }
        if self.take("return") {
            if let Some(frame) = self.frames.last() {
                if let Some(ty) = frame.result {
                    let actual = self.expression(1, 0)?;
                    self.convert(actual, ty)?;
                }
                let jump = self.emit(Op::Jump(0))?;
                self.frames.last_mut().unwrap().exits.push(jump);
            } else {
                self.emit(Op::Return)?;
            }
            return self.expect(";");
        }
        let constant = self.take("const");
        let first = self.next()?;
        if let Some(kind) = Ty::parse(first) {
            self.declare(kind, constant)?;
        } else if constant {
            return Err("expected a type after const".into());
        } else if !hook(first) && self.functions.contains_key(first) {
            if let Some(ty) = self.invoke(first)? {
                let discarded = self.allocate(ty)?;
                self.emit(Op::Store(discarded))?;
            }
        } else if first == "Remember" {
            self.expect("(")?;
            let index = self.expression(1, 0)?;
            self.convert(index, Ty::Int)?;
            self.expect(",")?;
            let value = self.expression(1, 0)?;
            self.convert(value, Ty::Int)?;
            self.expect(")")?;
            self.emit(Op::Remember)?;
        } else if let Some(fx) = Fx::parse(first) {
            self.expect("(")?;
            let actual = self.expression(1, 0)?;
            self.convert(actual, Ty::Int)?;
            self.expect(")")?;
            self.emit(Op::Call(fx))?;
        } else {
            let target = self.local(first)?;
            if target.constant {
                return Err("cannot assign to a constant".into());
            }
            let component = if target.kind == Ty::Vec3 && self.take(".") {
                Some(axis(self.next()?)?)
            } else {
                None
            };
            let kind = if component.is_some() {
                Ty::Fixed
            } else {
                target.kind
            };
            let op = self.next()?;
            let actual = if op == "=" {
                self.expression(1, 0)?
            } else {
                let math = match op {
                    "+=" | "++" => Bin::Plus,
                    "-=" | "--" => Bin::Minus,
                    "*=" => Bin::Times,
                    "/=" => Bin::Divide,
                    "%=" => Bin::Mod,
                    _ => return Err("expected assignment".into()),
                };
                self.emit(Op::Load(target.index))?;
                if let Some(k) = component {
                    self.emit(Op::Axis(k))?;
                }
                let rhs = if matches!(op, "++" | "--") {
                    self.emit(Op::Int(1))?;
                    Ty::Int
                } else {
                    self.expression(1, 0)?
                };
                self.binary(math, kind, rhs)?
            };
            self.convert(actual, kind)?;
            self.emit(if let Some(k) = component {
                Op::SetAxis(target.index, k)
            } else {
                Op::Store(target.index)
            })?;
        }
        self.expect(";")
    }
    fn declare(&mut self, kind: Ty, constant: bool) -> Result<()> {
        let name = self.next()?;
        self.check_name(name)?;
        if self.scopes.last().unwrap().contains_key(name) {
            return Err(format!("duplicate local {name}"));
        }
        let index = self.allocate(kind)?;
        if self.take("=") {
            let initial = self.expression(1, 0)?;
            self.convert(initial, kind)?;
        } else if kind == Ty::Vec3 && self.peek() == "(" {
            self.vector(0)?;
        } else if constant {
            return Err("const requires an initializer".into());
        } else {
            let init = match kind {
                Ty::Int => Op::Int(0),
                Ty::Uint => Op::Uint(0),
                Ty::Bool => Op::Bool(false),
                Ty::Fixed => Op::Fixed(0),
                Ty::Vec3 => {
                    self.emit(Op::Fixed(0))?;
                    Op::Math(Math::Splat)
                }
            };
            self.emit(init)?;
        }
        self.emit(Op::Store(index))?;
        self.scopes.last_mut().unwrap().insert(
            name,
            Local {
                index,
                kind,
                constant,
            },
        );
        Ok(())
    }
    fn convert(&mut self, actual: Ty, wanted: Ty) -> Result<()> {
        if actual != wanted {
            actual.promote(wanted)?;
            self.emit(Op::Cast(wanted))?;
        }
        Ok(())
    }
    fn binary(&mut self, op: Bin, left: Ty, right: Ty) -> Result<Ty> {
        let kind = op.kind(left, right)?;
        self.emit(Op::Binary(op, kind))?;
        op.result(kind)
    }
    fn expression(&mut self, min_prec: u8, depth: usize) -> Result<Ty> {
        if depth >= MAX_DEPTH {
            return Err("expression nesting limit exceeded".into());
        }
        let mut left = self.prefix(depth)?;
        if left == Ty::Vec3 && self.take(".") {
            let k = axis(self.next()?)?;
            self.emit(Op::Axis(k))?;
            left = Ty::Fixed;
        }
        loop {
            use Bin::*;
            let (prec, op) = match self.peek() {
                "||" => (1, None),
                "&&" => (2, None),
                "==" => (3, Some(Eq)),
                "!=" => (3, Some(Ne)),
                "<" => (4, Some(Lt)),
                ">" => (4, Some(Gt)),
                "<=" => (4, Some(Le)),
                ">=" => (4, Some(Ge)),
                "+" => (5, Some(Plus)),
                "-" => (5, Some(Minus)),
                "*" => (6, Some(Times)),
                "/" => (6, Some(Divide)),
                "%" => (6, Some(Mod)),
                _ => break,
            };
            if prec < min_prec {
                break;
            }
            let text = self.next()?;
            if let Some(math) = op {
                let right = self.expression(prec + 1, depth + 1)?;
                left = self.binary(math, left, right)?;
            } else {
                let short = text == "||";
                let branch = self.emit(Op::When(short, 0))?;
                let right = self.expression(prec + 1, depth + 1)?;
                if left != Ty::Bool || right != Ty::Bool {
                    return Err("logical operators require bools".into());
                }
                let end = self.emit(Op::Jump(0))?;
                self.patch(branch);
                self.emit(Op::Bool(short))?;
                self.patch(end);
            }
        }
        if min_prec == 1 && self.take("?") {
            if left != Ty::Bool {
                return Err("conditional requires a bool".into());
            }
            let alt = self.emit(Op::When(false, 0))?;
            let kind = self.expression(1, depth + 1)?;
            self.expect(":")?;
            let done = self.emit(Op::Jump(0))?;
            self.patch(alt);
            if self.expression(1, depth + 1)? != kind {
                return Err("conditional branches require matching types".into());
            }
            self.patch(done);
            return Ok(kind);
        }
        Ok(left)
    }
    fn vector(&mut self, depth: usize) -> Result<Ty> {
        self.expect("(")?;
        if self.take(")") {
            self.emit(Op::Fixed(0))?;
            self.emit(Op::Math(Math::Splat))?;
            return Ok(Ty::Vec3);
        }
        let arg = self.expression(1, depth + 1)?;
        if arg == Ty::Vec3 {
            self.expect(")")?;
            return Ok(arg);
        }
        self.convert(arg, Ty::Fixed)?;
        if self.take(")") {
            self.emit(Op::Math(Math::Splat))?;
        } else {
            for _ in 0..2 {
                self.expect(",")?;
                let arg = self.expression(1, depth + 1)?;
                self.convert(arg, Ty::Fixed)?;
            }
            self.expect(")")?;
            self.emit(Op::Math(Math::Vec))?;
        }
        Ok(Ty::Vec3)
    }
    fn prefix(&mut self, depth: usize) -> Result<Ty> {
        let name = self.next()?;
        match name {
            "(" => {
                let ty = self.expression(1, depth + 1)?;
                self.expect(")")?;
                Ok(ty)
            }
            "true" | "false" => {
                self.emit(Op::Bool(name == "true"))?;
                Ok(Ty::Bool)
            }
            "-" if self.take("2147483648") => {
                self.emit(Op::Int(i32::MIN))?;
                Ok(Ty::Int)
            }
            "-" | "+" | "!" => {
                let ty = self.expression(7, depth + 1)?;
                match (name, ty) {
                    ("-", Ty::Int | Ty::Fixed | Ty::Vec3) => self.emit(Op::Neg)?,
                    ("!", Ty::Bool) => self.emit(Op::Not)?,
                    ("+", Ty::Int | Ty::Uint | Ty::Fixed | Ty::Vec3) => return Ok(ty),
                    _ => return Err(format!("invalid {name} for {ty:?}")),
                };
                Ok(ty)
            }
            "this_mo" => {
                self.expect(".")?;
                let var = match self.next()? {
                    "position" => Var::Position,
                    "velocity" => Var::Velocity,
                    method @ ("GetFacing" | "GetID") => {
                        self.expect("(")?;
                        self.expect(")")?;
                        if method == "GetFacing" {
                            Var::Facing
                        } else {
                            Var::Id
                        }
                    }
                    _ => return Err("unsupported movement object property".into()),
                };
                self.emit(Op::Read(var))?;
                Ok(var.kind())
            }
            "vec3" => self.vector(depth),
            "Recall" | "rand" | "int" | "uint" | "float" | "double" => {
                self.expect("(")?;
                if name == "rand" && self.take(")") {
                    self.emit(Op::Int(i32::MAX))?;
                    self.emit(Op::Rand)?;
                    return Ok(Ty::Int);
                }
                let arg = self.expression(1, depth + 1)?;
                self.expect(")")?;
                let ty = Ty::parse(name).unwrap_or(Ty::Int);
                self.convert(arg, ty)?;
                if name == "rand" {
                    self.emit(Op::Rand)?;
                } else if name == "Recall" {
                    self.emit(Op::Recall)?;
                }
                Ok(ty)
            }
            _ if name.as_bytes()[0].is_ascii_digit() || name.starts_with('.') => {
                if name.contains(['.', 'e', 'E', 'f', 'F']) {
                    self.emit(Op::Fixed(real(name)?))?;
                    Ok(Ty::Fixed)
                } else if let Some(digits) = name.strip_suffix(['u', 'U']) {
                    self.emit(Op::Uint(
                        digits.parse().map_err(|_| "invalid uint literal")?,
                    ))?;
                    Ok(Ty::Uint)
                } else {
                    self.emit(Op::Int(name.parse().map_err(|_| "invalid int literal")?))?;
                    Ok(Ty::Int)
                }
            }
            _ => {
                if let Some(mut calc) = Math::parse(name) {
                    self.expect("(")?;
                    let first = self.expression(1, depth + 1)?;
                    if first == Ty::Vec3 && calc == Math::Mix {
                        calc = Math::MixVec;
                    }
                    let (args, ty) = calc.signature();
                    self.convert(first, args[0])?;
                    for &want in &args[1..] {
                        self.expect(",")?;
                        let actual = self.expression(1, depth + 1)?;
                        self.convert(actual, want)?;
                    }
                    self.expect(")")?;
                    self.emit(Op::Math(calc))?;
                    Ok(ty)
                } else if let Some(&(ty, op)) = self.constants.get(name) {
                    self.emit(op)?;
                    Ok(ty)
                } else if name == "M_PI" {
                    self.emit(Op::Fixed(12868))?;
                    Ok(Ty::Fixed)
                } else if !hook(name) && self.functions.contains_key(name) {
                    self.invoke(name)?
                        .ok_or_else(|| "void function used as a value".into())
                } else if let Some(var) = Var::parse(name) {
                    self.emit(Op::Read(var))?;
                    Ok(var.kind())
                } else {
                    let local = self.local(name)?;
                    self.emit(Op::Load(local.index))?;
                    Ok(local.kind)
                }
            }
        }
    }
}

/// Parse, type-check and validate all entry points before the
/// session starts. Labels, comments and whitespace do not affect bytecode.
pub fn compile(src: &str) -> Result<Program> {
    let mut parser = Parser {
        functions: BTreeMap::new(),
        constants: BTreeMap::new(),
        frames: vec![],
        loops: vec![],
        call_depth: 0,
        remaining: 65536,
        tokens: lex(src)?,
        cursor: 0,
        scopes: Vec::new(),
        code: Code::default(),
    };
    parser
        .hooks()
        .map_err(|e| format!("{} {e}", location(src, parser.tokens[parser.cursor].offset)))
}
