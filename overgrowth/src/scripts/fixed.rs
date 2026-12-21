//! Keep gameplay work off the presentation clock, including in mods that
//! inherit the original callbacks. Only exact, unambiguous source blocks are
//! transformed. A mod can supply its own fixed-step hook instead. Other mod
//! code, including combat and movement overrides, retains its normal path.
use super::{Group, Path, find};

// Overdone Data/Scripts/aschar.as, derived from Wolfire, Apache-2.0.
// A custom reset can use curr_game_time or other draw-local data. Never
// split that function unless the block being moved is the inherited one.
const RESET: &[u8] = br"void PreDrawCameraNoCull(float curr_game_time) {
    if(queue_fix_discontinuity) {
        Update(1);

        queue_reset_secondary_animation = 4;
        this_mo.FixDiscontinuity();
        FinalAnimationMatrixUpdate(1);

        if(this_mo.controlled && !dialogue_control) {
            Timestep ts(time_step, 100);
            ApplyCameraControls(ts);
            Timestep ts2(time_step, 1);
            ApplyCameraControls(ts2);
        }

        queue_fix_discontinuity = false;
    }

    if(this_mo.controlled) {";

// Accept either brace style and literal diagnostics in older copies of
// this callback. Match every statement before editing either boundary.
// Custom calls, logging expressions or draw-time data must stay in place.
fn bind_reset(text: &mut Vec<u8>) -> bool {
    const DRAW: &[u8] = b"void PreDrawCameraNoCull(float curr_game_time)";
    let Some(start) = find(text, DRAW) else {
        return false;
    };
    if find(text, b"LichFlushDiscontinuity").is_some()
        || find(&text[start + DRAW.len()..], DRAW).is_some()
        || !text[..start]
            .rsplit(|&b| b == b'\n')
            .next()
            .unwrap_or_default()
            .trim_ascii()
            .is_empty()
    {
        return false;
    }
    let mut actual = &text[start..];
    let mut split = 0;
    for expected in RESET
        .split(|&b| b == b'\n')
        .map(<[u8]>::trim_ascii)
        .filter(|s| !s.is_empty())
    {
        split = text.len() - actual.len();
        actual = actual.trim_ascii_start();
        if !expected.starts_with(b"if(this_mo.controlled) ") {
            while let Some(log) = actual.strip_prefix(b"Log(info, \"") {
                let Some(end) = log.iter().position(|&b| b == b'"') else {
                    return false;
                };
                if log[..end]
                    .iter()
                    .any(|&b| matches!(b, b'\\' | b'\r' | b'\n'))
                {
                    return false;
                }
                let Some(after) = log[end + 1..].strip_prefix(b");") else {
                    return false;
                };
                actual = after.trim_ascii_start();
            }
        }
        let brace = expected.strip_suffix(b" {");
        let Some(rest) = actual.strip_prefix(brace.unwrap_or(expected)) else {
            return false;
        };
        actual = if brace.is_some() {
            let Some(rest) = rest.trim_ascii_start().strip_prefix(b"{") else {
                return false;
            };
            rest
        } else {
            rest
        };
    }
    // The last line checked is the start of the camera effects. Leave it
    // and all subsequent author code inside the original camera callback.
    let resume = b"\n}\n\nvoid PreDrawCameraNoCull(float curr_game_time) {";
    text.splice(split..split, resume.iter().copied());
    text.splice(
        start..start + DRAW.len(),
        b"void LichFlushDiscontinuity()".iter().copied(),
    );
    true
}

// Only move the campaign outcome block when it is still the authored
// code. Its start and end alone cannot tell us if a mod uses draw-local
// variables in the middle. Other campaign functions can differ freely.
fn inherited_outcomes(text: &[u8]) -> bool {
    let Some(start) = find(text, b"void PreDraw(float curr_game_time) {") else {
        return false;
    };
    let Some(len) = find(&text[start..], b"\n\n    int num_player_spawn = 0;") else {
        return false;
    };
    find(text, b"LichCampaignTick").is_none()
        && super::stock(
            &text[start..start + len],
            "510f594d7a85dc92edd2e29b95f30f16257252be761b55b1e289839fb74193a5",
        )
}

pub(super) fn bind(path: &Path, text: &mut Vec<u8>, core: bool, log: impl FnMut(&[u8])) {
    if ![
        "Data/Scripts/aschar.as",
        "Data/Scripts/level.as",
        "Data/Scripts/hotspots/overgrowth_level.as",
    ]
    .iter()
    .any(|name| path.ends_with(name))
    {
        return;
    }
    // Mods are often edited on Windows. Translate only uniform CRLF
    // scripts, preserving the author's bytes and line endings elsewhere.
    if !core
        && text.windows(2).any(|w| w == b"\r\n")
        && !text.starts_with(b"\n")
        && !text.windows(2).any(|w| w[1] == b'\n' && w[0] != b'\r')
    {
        let mut lf = Vec::with_capacity(text.len());
        for (i, &b) in text.iter().enumerate() {
            if b != b'\r' || text.get(i + 1) != Some(&b'\n') {
                lf.push(b);
            }
        }
        bind_lf(path, &mut lf, false, log);
        text.clear();
        for b in lf {
            if b == b'\n' {
                text.push(b'\r');
            }
            text.push(b);
        }
    } else {
        bind_lf(path, text, core, log);
    }
}

// Only replace the original implementation. Preserve customized mode
// functions, the caller's budget, and row numbers in script diagnostics.
fn bind_animation_rates(text: &mut [u8]) -> bool {
    const DECL: &[u8] = b"void SetAnimUpdateFreqs() {";
    const BODY: &[u8] = b"LichUpdateAnimationRates(_max_anim_frames_per_second);";
    let Some(start) = find(text, DECL) else {
        return false;
    };
    if find(&text[start + DECL.len()..], DECL).is_some() {
        return false;
    }
    let Some(end) = find(&text[start..], b"\n}") else {
        return false;
    };
    if !super::stock(
        &text[start..start + end + 2],
        "f2182c786db7c7d062b09a31d45d31d7960191f93c117a31e1810cbf74e49539",
    ) {
        return false;
    }
    let section = &mut text[start + DECL.len()..start + end];
    // Write on a line long enough to hold the call and blank the other
    // statements without removing the line breaks.
    let mut inserted = false;
    for line in section.split_mut(|b| *b == b'\n') {
        line.fill(b' ');
        if !inserted && line.len() >= BODY.len() {
            line[..BODY.len()].copy_from_slice(BODY);
            inserted = true;
        }
    }
    debug_assert!(inserted);
    inserted
}

fn bind_lf(path: &Path, text: &mut Vec<u8>, core: bool, mut log: impl FnMut(&[u8])) {
    // The campaign's knockout and win handlers both used to run once
    // per rendered frame. Editor preview decoration can stay in PreDraw.
    if path.ends_with("Data/Scripts/hotspots/overgrowth_level.as")
        && (core || inherited_outcomes(text))
    {
        let campaign = Group {
            name: b"overgrowth_level.as",
            label: "campaign clock",
            rules: &[

            (b"void Update() {\n    CheckEncounterState();",b"void Update() {\n    CheckEncounterState();\n    LichCampaignTick();"),
            (b"void PreDraw(float curr_game_time) {\n    EnterTelemetryZone(\"Overgrowth Level PreDraw\");",b"void LichCampaignTick() {\n    EnterTelemetryZone(\"Campaign fixed step\");"),
            (b"\n\n    int num_player_spawn = 0;",b"\n    LeaveTelemetryZone();\n}\n\nvoid PreDraw(float curr_game_time) {\n    EnterTelemetryZone(\"Player spawn preview\");\n    int num_player_spawn = 0;"),
            ],
        };
        if campaign.bind(text) {
            log(b"Rust fixed-step campaign outcomes bound");
        }
    }
    // Water must test the head on the current skeleton, not a cached
    // interpolated skinning matrix from the last time this actor was drawn.
    if path.ends_with("Data/Scripts/aschar.as")
        && (core || find(text, b"void WaterIntersect(int id) {").is_some())
    {
        let water = Group {
            name: b"aschar.as",
            label: "water",
            rules: &[

            (b"BoneTransform head_transform = BoneTransform(rigged_object.GetDisplayBoneMatrix(head_bone));\n        BoneTransform bind_matrix = invert(skeleton_bind_transforms[head_bone]);",
             b"BoneTransform head_transform = BoneTransform(skeleton.GetBoneTransform(head_bone)) * skeleton_bind_transforms[head_bone];"),
            ],
        };
        if water.bind(text) {
            log(b"Rust fixed-step head transform bound");
        }
    }
    // PreDrawCameraNoCull used to run an extra full character update after
    // resets and teleports. The camera may be drawn once per local player
    // or skipped completely. Run this block on the tick that queues it.
    if path.ends_with("Data/Scripts/aschar.as") && bind_reset(text) {
        log(b"Rust fixed-step actor resets bound");
    }
    // A transition that releases a dialogue cannot wait for DrawGUI.
    // Advance its queue once at the end of the first eligible script tick.
    if path.ends_with("Data/Scripts/level.as")
        && (core || find(text, b"void Update(int paused) {").is_some())
    {
        if bind_animation_rates(text) {
            log(b"Rust party animation budget bound");
        }
        let fades = Group {
            name: b"level.as",
            label: "fixed-step fades",
            rules: &[

            (b"        if(fade_out_end <= the_time){\n            dialogue.UpdatedQueue();\n            fade_out_end = -1.0f;\n        }",b""),
            (b"        dialogue.Update();",b"        dialogue.Update();\n        if(fade_out_end != -1.0f && fade_out_end <= the_time && !Online_BuildMode()){\n            dialogue.UpdatedQueue();\n            fade_out_end = -1.0f;\n        }")
            ],
        };
        if fades.bind(text) {
            log(b"Rust fixed-step dialogue transitions bound");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn patched(source: &[u8]) -> Vec<u8> {
        let mut bytes = source.to_vec();
        bind(
            Path::new("Mods/custom/Data/Scripts/aschar.as"),
            &mut bytes,
            false,
            |_| {},
        );
        bytes
    }

    #[test]
    fn inherited_callback_keeps_mod_logic_and_uses_fixed_clock_once() {
        let prefix = b"// unrelated override \xff\nvoid CustomAbility() {}\n";
        let bytes = [prefix.as_slice(), RESET, b"\n        Tint();\n    }\n}\n"].concat();
        let fixed = patched(&bytes);
        assert!(fixed.starts_with(prefix));
        assert!(fixed.ends_with(b"        Tint();\n    }\n}\n"));
        assert!(find(&fixed, b"void LichFlushDiscontinuity()").is_some());
        assert!(find(&fixed, RESET).is_none());
        assert_eq!(patched(&fixed), fixed);
        let windows = |bytes: &[u8]| {
            let mut v = Vec::new();
            for &b in bytes {
                if b == b'\n' {
                    v.push(b'\r');
                }
                v.push(b);
            }
            v
        };
        assert_eq!(patched(&windows(&bytes)), windows(&fixed));
    }

    #[test]
    fn inert_reset_diagnostics_do_not_make_simulation_depend_on_drawing() {
        let sample = std::str::from_utf8(RESET).unwrap();
        let with_log =
            |body: &str| sample.replace("Update(1);", &format!("Update(1);\n        {body}"));
        let literal = with_log(r#"Log(info, "resetting");"#);
        let fixed = patched(literal.as_bytes());
        assert!(find(&fixed, b"void LichFlushDiscontinuity()").is_some());
        assert!(find(&fixed, br#"Log(info, "resetting");"#).is_some());
        for expression in [
            r#"Log(info, "clock " + curr_game_time);"#,
            r#"Log(info, ""); Custom(); Log(info, "");"#,
        ] {
            let custom = with_log(expression);
            assert_eq!(patched(custom.as_bytes()), custom.as_bytes());
        }
    }

    #[test]
    fn resets_allow_braces_on_separate_lines_without_moving_camera_code() {
        let inherited = std::str::from_utf8(RESET)
            .unwrap()
            .replace(" {", " \r\n\t{")
            .replace("Update(1);", "Update(1);\n\tLog(info, \"reset\");");
        let camera = "\n    ModTint(curr_game_time);\n}\n}";
        let source = format!("{inherited}{camera}");
        let fixed = patched(source.as_bytes());
        let fixed = std::str::from_utf8(&fixed).unwrap();
        let (reset, render) = fixed.split_once("void PreDrawCameraNoCull").unwrap();
        assert!(reset.starts_with("void LichFlushDiscontinuity()"));
        assert!(reset.contains("Update(1);"));
        assert!(!render.contains("Update(1);"));
        assert!(render.ends_with(camera));
        let changed = source.replace("Update(1);", "Update(1);\nUseTime(curr_game_time);");
        assert_eq!(patched(changed.as_bytes()), changed.as_bytes());
        let duplicate = format!("{source}{}", std::str::from_utf8(RESET).unwrap());
        assert_eq!(patched(duplicate.as_bytes()), duplicate.as_bytes());
    }

    #[test]
    fn missing_duplicate_or_custom_callbacks_stay_owned_by_the_mod() {
        let custom = String::from_utf8(RESET.to_vec())
            .unwrap()
            .replace("Update(1);", "OnReset(curr_game_time);");
        for source in [
            custom.into_bytes(),
            [RESET, RESET].concat(),
            [b"void LichFlushDiscontinuity() {}\n".as_slice(), RESET].concat(),
        ] {
            assert_eq!(patched(&source), source);
        }
        let mut other = RESET.to_vec();
        bind(
            Path::new("Mods/example/Data/Scripts/other.as"),
            &mut other,
            false,
            |_| {},
        );
        assert_eq!(other, RESET);
    }
}
