"""Route stock movement methods to Rust before include expansion and hashing.

Use exact method bodies, with their original line counts, to preserve script
debug locations. Overrides and edited bodies continue through AngelScript.
"""
from hashlib import sha256
import os
import awareness
import combat
import ledge
import tactics
import player
import defense
from pathlib import Path

SOURCE = "Source/Scripting/scriptfile.cpp"
ROOT = Path(os.environ.get("OVERDONE_SOURCE", Path(__file__).resolve().parents[3] / "overgrowth-online")).resolve()

# Each group has one build-time fingerprint over all translated lines.
GROUPS = {
    "aircontrols.as": ("9bc9be05d5ea37b9b9a7525bb7852ce551519dfd5a0cdc3819d8dbb72b2289ba", [
        (123, 123, "return LichAirFlail(this_mo.velocity);"),
        (127, 132, "float up_coord, flailing; LichAirPose(this_mo.velocity, p_jump_initial_velocity, jump_launch, time, up_coord, flailing);"),
        (241, 254, "LichJumpThrust(this_mo.velocity.y, jetpack_fuel, down_jetpack_fuel, WantsToAccelerateJump(), p_jump_fuel_burn, ts.step());"),
        (295, 295, "LichAcceleration(this_mo.velocity, target_velocity, p_jump_air_control, ts.step());"),
        (390, 421, "vec3 result; LichJumpVelocity(target_velocity, temp_ground_normal, run_speed, p_jump_initial_velocity, result); return result;"),
    ]),
    "fliproll.as": ("ae96bcf029b35fd16e262793dc6decad490abd8755218d8c12347968f1f1d68e", [
        (74, 80, "return LichFlipStart(old_angle);"),
        (183, 191, "LichFlipProgress(flip_progress, flipping, flipped, false, _flip_speed, ts.step());"),
        (212, 216, "LichFlipTuck(flip_vel, flip_progress, flipping, flip_tuck, target_flip_tuck, _flip_tuck_inertia);"),
        (220, 222, "LichFlipAngle(flip_angle, flip_vel, target_flip_angle, ts.step(), ts.frames(), _flip_accel, _flip_vel_inertia);"),
        (309, 312, "LichFlipProgress(flip_progress, flipping, flipped, true, _roll_speed, ts.step());"),
        (325, 327, "LichRollMotion(this_mo.velocity, adjusted_vel, _roll_ground_speed, ts.frames());"),
        (332, 338, "LichRollDuck(flip_progress, target_duck_amount, duck_vel, duck_amount);"),
        (342, 344, "LichRollAngle(flip_angle, flip_vel, target_flip_angle, ts.step(), ts.frames());"),
        (392, 392, "return LichBadLanding(flip_info.flip_angle);"),
    ]),
    "aschar.as": ("196f64e414334f6e618b201fb3c953e149ae16420ac1cb55cc608a4b3ccfbbf1", [
        (7851, 7852, """vec3 launch; LichTakeoff(target_velocity, this_mo.velocity, max_speed, launch);
                    jump_info.StartJump(launch, false);"""),
        (7756, 7770, "vec3 result; LichGroundSpace(world_space_vec, ground_normal, this_mo.controlled, result); return result;"),
        (7865, 7893, "LichSteer(target_velocity, this_mo.position, feet_moving, ground_normal, this_mo.velocity, this_mo.controlled, sliding, ts.step());"),
        (7909, 7909, ""),
        (7914, 7942, """max_speed = LichStride(this_mo.velocity, adjusted_vel, max_speed, true_max_speed,
        slope_cost, _walk_accel, run_phase, _duck_speed_mult, duck_amount, in_plant, ts.step(),
        this_mo.controlled, species == _wolf, character_getter.GetTag("species") == "cat");"""),
        (8847, 8855, "LichShape(on_ground, duck_amount, flip_info.GetTuck(), _bumper_size, _leg_sphere_size, offset, scale, size);"),
        (9261, 9298, """bool ragdoll, death;
        if(sphere_col.NumContacts() > 0) hit_anything = true;
        LichAirImpact(sphere_col, adjustment, ts.step(), this_mo.velocity, jump_info.jetpack_fuel, ragdoll, death);"""),
        (9323, 9367, """bool wallrunnable = LichAirSupport(sphere_col, adjusted_pos, _ground_normal_y_threshold,
            this_mo.velocity.y, air_time, landing, landing_normal, closest_point);"""),
        (9373, 9373, "if(wallrunnable) {"),
        (15853, 15873, """if(!on_ground) {
        LichAcceleration(this_mo.velocity, physics.gravity_vector, ts.step(), PvPFactor("gravity"));
    } else {
        max_speed = LichFriction(this_mo.velocity, feet_moving, max_speed, true_max_speed, _walk_accel, time_step, ts.frames());
    }"""),
    ]),
}


def patch(source):
    if sha256(source.encode()).hexdigest() != "64bf11e6e6f8f5852ac0c671d0641b4cda07b103d0ff59f582cbde470b1e2f3b":
        raise ValueError("Review the script loader against scripts.rs")
    return (source[:source.index("static bool AlreadyAddedIncludeFileInParentHierarchy")] +
            Path(__file__).with_name("scripts.inc").read_text())


def write_bindings(output):
    # A data table for scripts.rs. Never compile the text matching algorithm
    # or generated script snippets as part of the native adapter.
    blocks = ["&["]
    groups = [("traversal", GROUPS), ("combat", combat.GROUPS), ("tactics", tactics.GROUPS), ("ledge", ledge.GROUPS), ("player",player.GROUPS), ("defense",defense.GROUPS), ("awareness",awareness.GROUPS)]
    for label, name, (expected, items) in (
            (label, key, value) for label, group in groups for key, value in group.items()):
        path = ROOT / "Data/Scripts" / name
        print(f"cargo:rerun-if-changed={path}")
        original = path.read_text()
        lines = original.splitlines(keepends=True)
        inputs = ["".join(lines[first - 1:last]) for first, last, _ in items]
        if sha256("".join(inputs).encode()).hexdigest() != expected:
            raise ValueError(f"Review {label}.rs against {name} before changing the signature")
        blocks.append(f'    Group {{ name: b"{name}", label: "{label}", rules: &[')
        for old, (_, _, new) in zip(inputs, items):
            if original.count(old) != 1 or new.count("\n") >= old.count("\n"):
                raise ValueError(f"Ambiguous region or invalid line mapping in {name}")
            new = old[:len(old) - len(old.lstrip())] + new
            new += "\n" * (old.count("\n") - new.count("\n"))
            for code in (old, new):
                if '"####' in code:
                    raise ValueError(f"Invalid Rust string delimiter in {name}")
            blocks.append(f'        (r####"{old}"####.as_bytes(), r####"{new}"####.as_bytes()),')
        blocks.append("    ] },")
    blocks.append("]")
    content = "\n".join(blocks)
    if not output.exists() or output.read_text() != content:
        output.write_text(content)
