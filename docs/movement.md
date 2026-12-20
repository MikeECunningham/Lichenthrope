# Movement and parkour

> This page covers the experimental simulation. See [the game client](../README.md) to play the Overgrowth port.

Hold **Space** or the gamepad's south button to jump. Release early for a
short hop. Holding through landing does not initiate another jump. Use
**WASD** or the left stick to steer relative to the camera.

| Action | Input |
| --- | --- |
| Run along a wall | Approach a vertical face at an angle in the air. Hold jump and steer parallel to it. |
| Wall jump | Release and press jump again while touching a wall. |
| Grab a ledge | Hold jump while moving toward a reachable lip. Stop pressing forward to hang there. |
| Shimmy | Steer along the edge. A narrow or obstructed landing stops further motion. |
| Mantle | Move toward the wall while hanging. The character rises outside the edge before moving onto the platform. |
| Drop | Release jump, then crouch with **Left Ctrl** or the left shoulder button. |
| Jump away | While hanging, release jump and press it again while steering away from the wall. |

A dropped grip has a 36-tick delay before it can be caught again. A wall
run keeps tangential motion under gravity. It ends on separation, release,
sufficient downward speed or one second of wall contact. Another run
requires a new jump or a landing.

## Simulation

The simulation reads one command per actor per tick at 120 Hz. Positions
are in units of 1/4096 m. Velocity uses those same units per tick. Signed
integer remainders preserve sub-unit acceleration for each actor. A replay
checkpoint includes the remainders, held button, remaining boost and cut,
wall contact, edge coordinates, outward normal and mantle progress.

The starting values follow Overgrowth's `aircontrols.as`,
`aircontrols_params.as`, `aschar.as` and `ledgegrab.as`. Running targets
8 m/s with a 12 m/s horizontal cap. A rabbit launches at 5 m/s. Holding jump
adds 10 m/s² for up to half a second against 9.8 m/s² of gravity. Releasing
burns the remaining boost and applies downward acceleration for up to a
quarter second. Non-rabbits launch at 3 m/s with one fifth of the sustain.
Neutral air input preserves momentum. Full input contributes 3 m/s² of
steering. Match rules and [player traits](traits.md) modify these values.

Ledge candidates come from axis-aligned collision blocks. Contact selection
uses distance, approach direction, height and coordinates to break ties
independently of block order. Landing checks cover the feet and corners of
the standing footprint, plus headroom through both stages of the climb.
The mantle takes 32 ticks to rise and 18 to move over the top. Collision
and movement are approximations. They do not reproduce the original mesh
contact solver, authored ledge lines, hand placement or animation timing.

Run `cargo test -p lichenthrope --offline --test movement` to check jump height, wall
contacts, ledge handling, geometry order and seeking during a climb.
