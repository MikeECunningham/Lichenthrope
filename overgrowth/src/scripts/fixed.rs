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

fn inherited_reset(text: &[u8]) -> bool {
    find(text, RESET).is_some() && find(text, b"LichFlushDiscontinuity").is_none()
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
    if path.ends_with("Data/Scripts/aschar.as") && (core || inherited_reset(text)) {
        let discontinuities = Group {
            name: b"aschar.as",
            label: "fixed-step character reset",
            rules: &[

            (b"void PreDrawCameraNoCull(float curr_game_time) {\n    if(queue_fix_discontinuity) {",
             b"void LichFlushDiscontinuity() {\n    if(queue_fix_discontinuity) {"),
            (b"        queue_fix_discontinuity = false;\n    }\n\n    if(this_mo.controlled) {",
             b"        queue_fix_discontinuity = false;\n    }\n}\n\nvoid PreDrawCameraNoCull(float curr_game_time) {\n    if(this_mo.controlled) {"),
            ],
        };
        if discontinuities.bind(text) {
            log(b"Rust fixed-step actor resets bound");
        }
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
