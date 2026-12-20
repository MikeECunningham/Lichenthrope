"""Keep VFS/XML and cache ownership native. Decode PHXBN and bind skins in Rust."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Asset/Asset/skeletonasset.cpp"
_UPSTREAM = "8b0bbbadbd8d9fe098b14e7daa1b2dbe200563ca969f1bd328aebb92a1995fa8"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review the rig file adapter before building")
    prefix = source[:source.index("static const int _skeleton_version")]
    body = source[source.index("int SkeletonAsset::Load("):source.index("        int version = 5;")]
    body = body.replace("bool retry = true;", "sub_error = 0;\n    error_string.clear();")
    body = body.replace("if (rig) {", 'if (rig && rig->Attribute("bone_path") && rig->Attribute("model_path")) {')
    body = body.replace("            checksum_ += mass_path_ref->checksum();", """            if (!mass_path_ref.valid()) {
                sub_error = 6;
                return kLoadErrorMissingSubFile;
            }
            checksum_ += mass_path_ref->checksum();""")
    body += """        const auto* masses = mass_path_ref.valid() ? &mass_path_ref->GetData().bone_mass : nullptr;
        sub_error = ReadRig(file, model, masses, data, error_string);
        if (sub_error) return kLoadErrorCorruptFile;
"""
    tail = source[source.index("    } else {\n        sub_error = 2;"):]
    tail = tail.replace("Missing root Rig node in xml file.", "Missing rig node, bone_path or model_path.")
    tail = tail.replace("        default:", """        case 5:
            return "Truncated or invalid PHXBN skeleton.";
        case 6:
            return "Missing skeleton mass reference.";
        default:""")
    return prefix + Path(__file__).with_suffix(".inc").read_text() + "\n" + body + tail
