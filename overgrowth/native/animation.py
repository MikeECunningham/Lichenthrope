"""Replace the fork's animation reader logic with the Rust implementation."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Graphics/animationreader.cpp"
# Verify the whole unit before splicing body ranges. A change to the reader
# (including a new caller of ActivateEventsInRange) needs a fresh comparison.
_UPSTREAM = "cbf6132b523cf94d6b1a15ae41f42ce7a090d391d9c1c32e49fae0b1a604a43b"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review the animation port before building")

    def replace(start, end, replacement=""):
        nonlocal source
        left = source.index(start)
        right = source.index(end, left)
        source = source[:left] + replacement + source[right:]

    replace("float AnimationReader::GetSpeedNormalized", "void AnimationReader::GetMatrices")
    replace("void AnimationReader::SetTime(", "void AnimationReader::AttachTo")
    replace("bool AnimationReader::Finished()", "const std::string &AnimationReader::GetPath()")
    replace("void AnimationReader::GetPrevEvents", "void AnimationReader::SetSpeedMult")
    # An empty reader may be queried before AttachTo. The Rust query receives
    # its time by value even when there are no events to inspect.
    replace("AnimationReader::AnimationReader() : mobile(false),", "                                     speed_mult(1.0f)",
            """AnimationReader::AnimationReader() : normalized_time(0.0f),
                                     next_event(0),
                                     mobile(false),
                                     super_mobile(false),
                                     mirrored(false),
                                     last_rotation(0.0f),
                                     skip_offset(false),
""")
    replace("    next_event = 0;\n    while", "\n}\n\nbool AnimationReader::valid()",
            "    next_event = lich_anim_attach(events);")
    replace("    if (!skip_offset) {", "    if (blend_anim.valid())", """    anim_output.delta_rotation = lich_anim_motion(
        anim_output.center_offset.entries, anim_output.rotation, skip_offset,
        last_offset.entries, last_rotation, anim_output.delta_offset.entries);

""")
    replace("    if (!super_mobile) {", "\n}\n\nfloat AnimationReader::GetTime()", """    PoseView pose{anim_output, anim_input.parents};
    const size_t bones = anim_output.matrices.size();
    if (!super_mobile && pose.parents && pose.parents->size() < bones) {
        // Preserve vector::at's range check on the C++ side of the ABI.
        (void)pose.parents->at(pose.parents->size());
    }
    lich_anim_offsets(mobile, super_mobile, anim_output.center_offset.entries,
                      anim_output.delta_offset.entries, &pose,
                      bones + anim_output.ik_bones.size(), bone_origin);""")
    replace("void AnimationReader::ActivateEventsInRange",
            "std::queue<AnimationEvent> &AnimationReader::GetActiveEvents",
            Path(__file__).with_suffix(".inc").read_text() + "\n")
    return source
