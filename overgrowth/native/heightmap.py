"""Keep the mod search path resolver and 16-bit PNG decoder."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Graphics/heightmap.cpp"
_DIGEST = "a2665e19b037eefc734b31b523144d4611c01957d887f2b3d3a565b2c2174a4b"


def patch(source):
    if sha256(source.encode()).hexdigest() != _DIGEST:
        raise ValueError("Review heightmap.rs against heightmap.cpp")
    load = source[source.index("bool HeightmapImage::LoadData"):source.index("float HeightmapImage::GetHeight(")]
    start = load.index("        int heightDataSize")
    end = load.index("            char path", start)
    load = load[:start] + """
        if (num_comp != 1 || !lich_decode_heights(data, img_width, img_height, width_, depth_, height_data_)) {
            stbi_image_free(data);
            FatalError("Error", "Expected a 16-bit grayscale heightmap with valid dimensions.");
            return false;
        } else {
            stbi_image_free(data);
""" + load[end:]
    return (source[:source.index("bool HeightmapImage::ReadCacheFile")] +
            Path(__file__).with_suffix(".inc").read_text() + load)
