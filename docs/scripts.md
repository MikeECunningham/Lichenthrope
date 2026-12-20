# Deterministic mod scripts

> This page covers the experimental simulation. See [the game client](../README.md) to play the Overgrowth port.

This interpreter supports a fixed-point subset of AngelScript. It can
express actor rewards and conditional traits. Stock Overgrowth scripts still
depend on engine bindings, types and control flow outside this subset.

## Try a script

Save this as `examples/boosts.json` alongside [rally.as](../examples/rally.as).

```json
{
  "scripts": {
    "rally": "rally.as"
  }
}
```

Record a game and independently verify the recorded hooks on both executors.

```sh
cargo run -p lichenthrope -- record /tmp/rally.ltln --mode Deathmatch --rules examples/boosts.json --ticks 2400 --bots
cargo run -p lichenthrope -- verify /tmp/rally.ltln
```

A rules file can also combine several scripts with the ordinary match settings.
For a cooperative game, use [windfall.as](../examples/windfall.as) with this
configuration in the same folder.

```json
{
  "rules": { "progression": true, "scaling": true },
  "scripts": {
    "supply": "windfall.as",
    "rally": "rally.as"
  }
}
```

```sh
cargo run -p lichenthrope --features client --bin lichenthrope-prototype -- --mode Survival --rules examples/boosts.json
```

Paths are relative to the JSON file. Programs must be `.as` files within that
directory or its descendants. Each ID must be unique across scripts and
declarative modules. The compiler runs before the game starts. Saved timelines
include compiled instructions, so replaying a match requires no script files.

## Events and effects

Define one or more hooks. They run for **each actor**, including bots and
downed actors. Use `alive`, `team` and `bot` to select recipients.

```cpp
void OnTick() {
    if (alive && grounded && tick % HZ == 0 && hp < max_hp)
        Mend(10);
}

void OnKill() {
    int reward = kills * 15;
    if (kills >= 2)
        reward += 10;
    Experience(reward);
}
```

`OnTick` runs after movement, combat and match transitions each simulation tick.
`OnKill` runs once for an actor with one or more credited defeats that tick.
The next hooks run in the following order when their events occurred.

| Hook | Event |
|---|---|
| `OnDeath()` | This actor died. |
| `OnRespawn()` | The simulation reported this actor as spawned or revived. |
| `OnRound()` | The round number advanced. |
| `OnBattery()` | A Survival battery began. |
| `OnWave()` | A Survival wave began. |
| `OnCheckpoint()` | A campaign objective or chapter finished. |

All hooks use the signature `void Name()` and see the same snapshot. A script can queue effects only on the current actor. Effects combine with other modules at the end of the tick. A cinematic or frozen shop advances its own inputs without dispatching gameplay hooks.

| Call | Argument | Effect |
|---|---|---|
| `Mend(n)` | 0–65535 | Restore up to n points each of bone and bleed health to a living actor. |
| `Armor(n)` | 0–65535 | Add armor points up to the engine cap. |
| `Experience(n)` | 0–65535 | Add experience. |
| `Haste(n)` | −32768–32767 | Add movement speed percentage points. |
| `Damage(n)` | −32768–32767 | Add damage percentage points. |

Speed and damage changes accumulate across ticks. A repeated adjustment should
have an intentional cadence. No hook can read effects queued by an earlier
hook in the same tick.

## Private checkpointed memory

Each script ID gets **16 signed 32-bit integers per actor**. The cells start
at zero. `Recall(slot)` reads one integer. `Remember(slot, value);` replaces
it. Slots run from 0 through 15. Both arguments accept checked integer
expressions. Out-of-range slots and unsigned values too large for an
`int` cause a runtime fault.

This example rewards every third defeat credited to an actor in the same
life. Cell 0 counts defeats toward the next reward. Cell 1 tracks the last
observed death count so the script can reset the streak itself.

```cpp
void OnTick() {
    if (Recall(1) != deaths) {
        Remember(1, deaths);
        Remember(0, 0);
    }
}

void OnKill() {
    if (!alive) return;
    int total = Recall(0) + kills;
    Remember(0, total % 3);
    if (total >= 3) Experience((total / 3) * 75);
}
```

Writes are visible to subsequent statements and to the same actor's
`OnKill` after `OnTick`. Every other actor and module has separate cells,
even when two IDs use identical script source. A failure in any hook for
any actor discards **all** of that module's writes and effects for the tick.
Previously committed memory remains intact. Unaffected modules continue.

Cells persist across deaths, respawns and round transitions while the actor
ID remains on the roster. Removing an actor releases its storage. Memory
travels with timeline checkpoints, rewinds, branches and network rollback.
It is session state and starts fresh in a new match.

Rust code can inspect a copy with `state.scripts.cells("rally", actor_id)`.
`script::run_with_memory` accepts an explicit row and returns staged effects
and the updated row. `script::run` is an isolated preview with zeroed memory.
The engine commits successful batches in `mods::after`.

## Read-only values

| Type | Names |
|---|---|
| `int` | `tick`, `HZ`, `team`, `kills`, `total_kills`, `deaths`, `assists`, `hp`, `max_hp`, `bleed`, `armor`, `round`, `wave`, `battery`, `score`, `chapter`, `checkpoint` |
| `uint` | `id`, `xp` |
| `bool` | `alive`, `bot`, `grounded`, `armed`, `wolf`, `carrier`, `vip` |

`tick` starts at 1. `HZ` is 120. `kills` counts this tick's credited defeats
and `total_kills` includes preceding ticks. `chapter` starts at one during a campaign and is zero otherwise. `checkpoint` counts completed goals in the current chapter. `score` is the current team score.
`wolf` means the Big Bad Wolf role. `carrier` means the actor holds a flag or
an objective blade.

`rand(n)` returns an integer in the half-open interval [0, n) for n greater
than zero. `rand()` uses an upper bound of 2,147,483,647. `RangedRandomFloat(a, b)` interpolates between the supplied endpoints on the fixed-point grid. Each draw depends on the world seed, program bytecode, hook, call
site, tick and actor ID. It consumes no global random stream. Whitespace and
comments have no effect on these draws. Identical programs under different
IDs share the same draws.

## Fixed-point numbers and vectors

`float` and `double` both use signed 32-bit fixed-point values with 4096 units per metre. Decimal and scientific literals such as `0.25f`, `.5` and `1.0e-3` round to the nearest unit, with ties away from zero. Decimal literals may have magnitude up to 8192. Products, division and integer casts truncate toward zero. Overflow, an invalid square root or division by zero cancels the script transaction. `time` is the current simulation time in seconds. `time_step` is one tick, rounded to 34/4096 seconds. Use `tick` and `HZ` for exact intervals.

`position`, `velocity` and `facing` expose read-only `vec3` values for this actor. Velocity is measured in metres per second. The engine-style names `this_mo.position`, `this_mo.velocity`, `this_mo.GetFacing()` and `this_mo.GetID()` also work.

```cpp
void OnTick() {
    if (tick % HZ != 0) return;
    vec3 ground = this_mo.velocity;
    ground.y = 0.0f;
    if (dot(ground, this_mo.GetFacing()) > 5.0f) Experience(1);
}
```

Vectors support zero, scalar, copy and three-component construction, reading and updating individual components, vector addition and subtraction, multiplication by a scalar or vector, component-wise division, equality and negation. Available functions include `dot`, `cross`, `length`, `length_squared`, `distance`, `distance_squared` and `normalize`. Normalizing a zero vector returns zero. Scalar math includes `abs`, `sqrt`, `floor`, `ceil`, `min`, `max`, `clamp` and `pow`. `mix` interpolates two scalars or vectors using a scalar factor.

`sin`, `cos`, `asin`, `acos`, `atan` and `atan2(y,x)` use radians. `M_PI` is the nearest script value to π. Trigonometric functions use a fixed number of integer rotations and powers use repeated squaring and integer roots. Inputs outside the real domain reject the transaction, including fractional powers of negative numbers. `atan2(0,0)` returns zero.

## Helpers and counted loops

This example gives each living actor experience when a checkpoint is reached. A helper can be defined before or after its callers. Helpers use typed value parameters and return `int`, `uint`, `bool`, `float`, `double`, `vec3` or `void`. A value-returning function must return a value on every path.

```cpp
const int slots = 4;

void OnCheckpoint() {
    if (alive) Experience(bonus(checkpoint));
}

int bonus(int reached) {
    int n = 0;
    for (int i = 0; i < slots; ++i) {
        if (i >= reached) break;
        n += 5;
    }
    return n;
}
```

A `for` counter must be a new `int` or `uint`. Use integer literals or named integer constants for the initial and limiting values. Compare with `<`, `<=`, `>` or `>=`. Advance toward the limit with prefix or postfix increment or decrement, or a constant `+=` or `-=` step. The body may use `break` and `continue` and cannot modify the counter. Each loop allows up to 64 iterations. The compiler expands calls and loops into forward branches before verification. The expanded hook must still fit all instruction and local limits.

## Language and limits

* Declare block-scoped locals with a supported value type and optional `const`.
  Locals start at zero or false for each hook invocation. Constants require
  initializers. Decimal literals are signed by default. Use `42u` for unsigned.
* Supported statements include blocks, `if`, `else`, `return;`, effect calls,
  `Remember`, assignment and compound assignment. Postfix `++` and `--` are statements.
* Expressions follow C-style precedence with `+`, `-`, `*`, `/`, `%`,
  comparisons, `!`, short-circuiting `&&` and `||`, parentheses and the conditional `? :` operator. Conditional branches must have the same type. Integer
  division truncates toward zero. A mixed arithmetic result must fit `uint`.
  Use `int(value)` or `uint(value)` to convert between integer types.
  Conditions require a boolean. Both integer types have a checked 32-bit range.
* Identifiers use ASCII letters, digits and underscores. Line and block comments
  are supported. The interpreter excludes unbounded loops, recursion,
  hardware floating-point arithmetic, mutable globals, strings, I/O and access to clocks. Calls can nest up to eight levels.
* A source file can contain at most 64 KiB and 8192 tokens, each at most 96
  bytes. Each hook allows 2048 instructions, 32 locals and 64 stacked values.
  Statement and expression nesting are limited to 24 levels each. Each actor
  can receive at most 32 effects from all hooks combined in that module.

Invalid syntax or types prevent launch. Deserialization verifies bytecode
branches, operand types and stack bounds. Any runtime error, including overflow,
division by zero or a bad effect argument, cancels that module's entire batch
for **all** recipients that tick and disables it for the rest of the run. Its
first fault tick is stored in `State.scripts.faults` and reproduced by replay.
