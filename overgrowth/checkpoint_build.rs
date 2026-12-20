//! Generate Rust checkpoint borrows from the runtime storage contract.
//! The standalone layout probe independently measures the same fields
//! against the reference SDK. A host compiler is never a source of offsets.
use std::{env, fmt::Write, fs, path::PathBuf};

fn update(path: PathBuf, contents: String) {
    if fs::read_to_string(&path).ok().as_ref() != Some(&contents) {
        fs::write(path, contents).expect("checkpoint view output");
    }
}
pub(super) fn emit(measure_layout: bool) {
    let source = "src/chronicle/checkpoint/views.def";
    println!("cargo:rerun-if-changed={source}");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let spec = fs::read_to_string(source).expect("checkpoint storage descriptions");
    let mut header = String::from("// Generated SDK layout constants.\n");
    let mut rust = String::new();
    let mut names = std::collections::BTreeSet::new();
    for line in spec
        .lines()
        .map(|l| l.split('#').next().unwrap().trim())
        .filter(|s| !s.is_empty())
    {
        let mut columns = line.split_ascii_whitespace();
        let view = columns.next().unwrap();
        assert!(names.insert(view), "duplicate view {view}");
        let owner = columns.next().expect("owner type");
        let symbol = format!("lich_checkpoint_{view}");
        writeln!(header, "extern \"C\" const LichMember {symbol}[] = {{").unwrap();
        writeln!(rust, "struct {view} {{").unwrap();
        let mut borrows = Vec::new();
        for member in columns {
            let (member, width) = member.rsplit_once(':').expect("field width");
            let (member, offset) = member.rsplit_once(':').expect("field offset");
            let width: u32 = width.parse().expect("invalid field width");
            let offset: u32 = offset.parse().expect("invalid field offset");
            assert!(width != 0 && offset.checked_add(width).is_some());
            let (attribute, key) =
                if member.starts_with(['+', '-', '*', '&', '?', '~', '%', '@', '$', '^', '!']) {
                    member.split_at(1)
                } else {
                    ("", member)
                };
            let (field, path) = key.split_once('=').unwrap_or((key, key));
            let ty = format!("decltype(std::declval<{owner}&>().{path})");
            let loc = format!("p.byte_add({offset})");
            let width_ok = match attribute {
                "*" | "?" => width == 8 && offset.is_multiple_of(8),
                "~" => width == 32 && offset.is_multiple_of(8),
                "" => matches!(width, 1 | 4 | 8 | 12 | 16 | 28 | 64),
                "&" => width >= 8,
                _ => offset.is_multiple_of(8),
            };
            assert!(width_ok, "invalid layout for {view}.{field}");
            let (check, rs, read) = match attribute {
                "+" | "-" | "%" => {
                    let (check, kind) = if attribute == "%" {
                        (format!("ck_flat<{ty}>()"), "Plain")
                    } else {
                        let (item, kind) = match (attribute, view, field) {
                            ("-", "Scene", "actors" | "items" | "hotspots") => ("Object*", "Fixed"),
                            ("-", "LevelState", "scripts") => ("Level::HookedASContext", "Fixed"),
                            ("-", "SkeletonState", "bones") => ("PhysicsBone", "Fixed"),
                            ("-", "SkeletonState", "joints") => ("PhysicsJoint", "Fixed"),
                            ("-", "SkeletonState", "extra") => ("btTypedConstraint*", "Fixed"),
                            ("+", "Clock", "layers") => ("TimedSlowMotionLayer", "Plain"),
                            ("+", "Rig", "blended_bone_paths") => ("BlendedBonePath", "BonePaths"),
                            ("+", "Playback", "layers") => ("AnimationLayer", "Layers"),
                            ("+", "Fades", "fade_out") => ("AnimationFadeOut", "Fades"),
                            _ => panic!("unknown checkpoint sequence {view}.{field}"),
                        };
                        (format!("ck_vector<{ty},{item}>()"), kind)
                    };
                    (
                        check,
                        "Sequence",
                        format!("Sequence::get({loc}, {width}, SequenceKind::{kind})"),
                    )
                }
                "@" | "$" | "^" | "!" => {
                    let expected = match (attribute, field) {
                        ("^", "coop_regroup_waiting") => "std::set<int>",
                        ("@", "last_safe_ground") => "std::unordered_map<int,vec3>",
                        ("@", "coop_cutscene_players") => {
                            "std::map<int,Online::CutscenePlayerState>"
                        }
                        ("@", "weap_anim_info_map") => "std::map<int,WeapAnimInfo>",
                        ("@", "weapon_offset" | "weapon_offset_retarget") => "std::map<int,mat4>",
                        ("$", "hulls") => "std::map<std::string,btConvexHullShape*>",
                        ("$", "blendmap" | "status_keys") => "std::map<std::string,float>",
                        ("!", "pending_revives") => "std::vector<Online::PendingRevive>",
                        ("!", "soft_ik_bones") => "std::vector<SoftIKBone>",
                        _ => panic!("unknown checkpoint member {view}.{field}"),
                    };
                    (format!("ck_expect<{ty},{expected}>()"), "Handle", loc)
                }
                "*" => (
                    format!("ck_pointer<{ty}>()"),
                    "Handle",
                    format!("{loc}.cast::<Handle>().read()"),
                ),
                "?" => (
                    format!("ck_unique<{ty}>()"),
                    "Handle",
                    format!("{loc}.cast::<Handle>().read()"),
                ),
                "&" => (format!("sizeof({ty})"), "Handle", loc),
                "~" => (
                    format!("ck_expect<{ty},std::string>()"),
                    "*mut Text",
                    format!("{loc}.cast()"),
                ),
                _ => (
                    format!("ck_scalar<typename std::remove_reference<{ty}>::type>()"),
                    "Field",
                    format!("Field {{ptr:{loc}, bytes:{width}}}"),
                ),
            };
            writeln!(
                header,
                "    {{__builtin_offsetof({owner},{path}), {check}}},"
            )
            .unwrap();
            writeln!(rust, "    {field}:{rs},").unwrap();
            borrows.push(format!("{field}:{read}"));
        }
        writeln!(header, "}};").unwrap();
        writeln!(
            rust,
            "}}\nimpl {view} {{unsafe fn get(p:Handle)->Self {{unsafe {{ Self {{ {} }} }} }} }}",
            borrows.join(",")
        )
        .unwrap();
    }
    if measure_layout {
        update(out.join("checkpoint_views.h"), header);
    }
    update(out.join("checkpoint_views.rs"), rust);
}
