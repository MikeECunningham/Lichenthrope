"""Keep original image ownership and cache format. Sample via detail.rs."""
from hashlib import sha256

SOURCE = "Source/Asset/Asset/image_sampler.cpp"
_UPSTREAM = "8b15f9201dd7c35a68721f36d887b58aaf62cb58dd5acfb2be9e43decf89ebe3"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review image sampling before building")
    start = source.index("vec4 ImageSampler::GetInterpolatedColorUV(")
    end = source.index("int ImageSampler::Load(")
    return source[:start] + """extern "C" void lich_detail_sample(const void*, size_t, int, int, float, float, bool, vec4&);
vec4 ImageSampler::GetInterpolatedColorUV(float x, float y) const {
    static_assert(sizeof(byte4) == 4 && sizeof(vec4) == 16);
    vec4 color;
    lich_detail_sample(pixels_.data(), pixels_.size(), width_, height_, x, y, true, color);
    return color;
}

vec4 ImageSampler::GetInterpolatedColor(float x, float y) const {
    vec4 color;
    lich_detail_sample(pixels_.data(), pixels_.size(), width_, height_, x, y, false, color);
    return color;
}

""" + source[end:]
