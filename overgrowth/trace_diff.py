"""Locate the first difference in two --trace files without loading whole runs."""
import argparse
from itertools import zip_longest
import json
from pathlib import Path
import struct
import sys

CHARACTER = "id kind controlled stagger period state knockout on_ground target".split()
ITEM = "id kind controlled holder embedded_in in_flight straight unused1 unused2".split()
FLOATS = ("position.x position.y position.z velocity.x velocity.y velocity.z "
          "facing.x facing.y facing.z temp_health permanent_health blood_health").split()
DECISIONS = (
    "block_health ko_shield breath breath_bars time updated tethered tether_id "
    "primary_weapon_slot secondary_weapon_slot throw_weapon_time trying_to_get_weapon "
    "vision_check_time waypoint_target_id investigate_target_id enemy_seen startle_time "
    "suspicious_amount awake_time hostile ai_attacking going_to_block going_to_dodge "
    "combat_allowed chase_allowed dont_attack_before will_throw_counter ground_punish_decision "
    "target_attack_range get_weapon_time has_jump_target dialogue_control"
).split()
BODY = ("domain index activation position.x position.y position.z "
        "basis.xx basis.xy basis.xz basis.yx basis.yy basis.yz basis.zx basis.zy basis.zz "
        "velocity.x velocity.y velocity.z spin.x spin.y spin.z").split()


def number(bits):
    return f"{struct.unpack('<f', struct.pack('<I', bits))[0]:.9g} (0x{bits:08x})"


def frames(path):
    previous = -1
    with path.open("rb") as stream:
        for line_number, line in enumerate(stream, 1):
            try:
                tick, actors, fields, bodies = json.loads(line)
                if not isinstance(tick, int) or tick <= previous:
                    raise ValueError("expected increasing simulation ticks")
                if not isinstance(actors, list) or not isinstance(fields, dict):
                    raise ValueError("expected actor list and field dictionary")
            except (ValueError, TypeError) as exc:
                raise ValueError(f"{path} line {line_number} — {exc}") from exc
            previous = tick
            yield tick, actors, fields, bodies


def first_value(a, b, names, render=str):
    for i, (left, right) in enumerate(zip(a, b)):
        if left != right:
            field = names[i] if i < len(names) else f"field[{i}]"
            return f"{field} differs, {render(left)} vs {render(right)}"
    return f"length differs, {len(a)} vs {len(b)}"


def body_name(body):
    domain, index = body[:2]
    if domain == 0xFFFF_FFFF:
        return f"item {index} physics body"
    if domain < 2:
        world = "main" if domain == 0 else "abstract"
        return f"{world} physics body {index}"
    return f"character {domain - 2} bone {index}"


def explain(left, right):
    _, subjects, fields, bodies = left
    _, others, values, physical = right
    for a, b in zip_longest(subjects, others):
        if a == b:
            continue
        if a is None or b is None:
            return f"subject count differs, {len(subjects)} vs {len(others)}"
        kind, label = (ITEM, "item") if a["codes"][1] == 1 else (CHARACTER, "character")
        for key, names, render in [("codes", kind, str), ("bits", FLOATS, number),
                                   ("decisions", DECISIONS, hex)]:
            if a[key] != b[key]:
                return f"{label} {a['codes'][0]} " + first_value(a[key], b[key], names, render)
        return "subject metadata differs"
    if bodies is not None and physical is not None:
        if len(bodies) != len(physical):
            return f"physics body count differs, {len(bodies)} vs {len(physical)}"
        for a, b in zip(bodies, physical):
            if a == b:
                continue
            if a[:2] != b[:2]:
                return f"body order differs, {body_name(a)} vs {body_name(b)}"
            if len(a) == len(b) == 3:
                return f"{body_name(a)} differs. Use LICH_TRACE_BODIES=1 for full values."
            if len(a) == len(b) == len(BODY):
                return body_name(a) + " " + first_value(a, b, BODY, str if a[2] != b[2] else number)
            if "@physics" not in fields or "@physics" not in values:
                raise ValueError("incompatible physics detail levels")
            # Full and compact samples still share a whole-world fingerprint.
            break
    for key in sorted(fields.keys() | values.keys()):
        # Older traces only have the aggregate rule witness.
        if key.startswith("@rule:") and (key not in fields or key not in values):
            continue
        if fields.get(key) != values.get(key):
            hint = " Try LICH_TRACE_BODIES=hash on both runs." if key == "@physics" else ""
            return f"{key} differs, {fields.get(key)} vs {values.get(key)}.{hint}"
    return None


def compare(a, b, overlap=False):
    xs, ys = frames(a), frames(b)
    x, y = next(xs, None), next(ys, None)
    count = skipped = 0
    while x is not None and y is not None:
        if x[0] != y[0]:
            if not overlap:
                return False, f"Tick sequences diverge at {x[0]} vs {y[0]}"
            if x[0] < y[0]:
                x = next(xs, None)
            else:
                y = next(ys, None)
            skipped += 1
            continue
        difference = explain(x, y)
        if difference:
            return False, f"Tick {x[0]} — {difference}"
        count += 1
        x, y = next(xs, None), next(ys, None)
    if not count:
        raise ValueError("no shared ticks")
    if x is not None or y is not None:
        if not overlap:
            return False, f"Only one trace continues after {count} matching samples"
        skipped += 1 + sum(1 for _ in (xs if x is not None else ys))
    scope = f" ({skipped} unpaired samples skipped)" if skipped else ""
    return True, f"{count} matching trace samples{scope}"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("left", type=Path)
    parser.add_argument("right", type=Path)
    parser.add_argument("--overlap", action="store_true", help="compare shared ticks only, for seeks")
    args = parser.parse_args()
    try:
        matched, message = compare(args.left, args.right, args.overlap)
    except (OSError, ValueError, KeyError, TypeError, IndexError, struct.error) as exc:
        parser.error(str(exc))
    print(message)
    return 0 if matched else 1


if __name__ == "__main__":
    sys.exit(main())
