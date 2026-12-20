// Test-only consumer of the public texture API and the installed codec.
// Compile against the same SDK twice. Do not link this into the client.
#include <Images/texture_data.h>
#include <cassert>
#include <cstdint>
#include <cstdio>
#include <vector>
#include <new>

// The Rust implementation owns its texture storage. Feed its driver the
// same dimensions, format, color spaces and deterministic byte stream.
#ifdef LICH_TEST_TEXTURE
extern "C" void trace_texture(unsigned, unsigned, unsigned, unsigned, unsigned, unsigned*);
#else
static void init_texture(TextureData* p) { new (p) TextureData(); }
static void copy_texture(TextureData* p, const TextureData* src) { new (p) TextureData(*src); }
static void drop_texture(TextureData* p) { p->~TextureData(); }
#endif

static uint32_t state = 0xa463d18f;
static void record(uint32_t n) { fwrite(&n, sizeof(n), 1, stdout); }

static void check(crnlib::pixel_format fmt, unsigned width, unsigned height, unsigned levels,
                  unsigned faces, crnlib::orientation_flags_t orientation) {
#ifdef LICH_TEST_TEXTURE
    trace_texture(fmt,width,height,levels,faces,&state);
#else
    alignas(TextureData) unsigned char first[sizeof(TextureData)], second[sizeof(TextureData)];
    auto *original = reinterpret_cast<TextureData*>(first);
    auto *copy = reinterpret_cast<TextureData*>(second);
    init_texture(original);
    auto &t = *original;
    assert(t.GetColorSpace() == TextureData::Linear && !t.is_loaded);
    t.source_path = width == 1 ? "short" : "original asset with a heap-allocated source path";
    t.mip_widths = {13, 7, 2};
    t.mip_heights = {50, 25, 12};
    t.mip_data_sizes = {100, 24, 6};
    t.m_crnTex.init(width, height, levels, faces, fmt, "fixture", orientation);
    t.is_loaded = true;
    for (unsigned face = 0; face < faces; ++face) {
        for (unsigned mip = 0; mip < levels; ++mip) {
            auto *level = t.m_crnTex.get_level(face, mip);
            void *data;
            unsigned bytes;
            if (level->is_packed()) {
                auto *dxt = level->get_dxt_image();
                bytes = dxt->get_size_in_bytes();
                data = dxt->get_element_ptr();
            } else {
                auto *rgba = level->get_image();
                bytes = rgba->get_size_in_bytes();
                data = rgba->get_pixels();
            }
            assert(data && bytes > 0);
            for (unsigned i = 0; i < bytes; ++i) {
                state = state * 1664525u + 1013904223u;
                static_cast<unsigned char *>(data)[i] = state >> 24;
            }
        }
    }
    copy_texture(copy, original);
    assert(copy->source_path == original->source_path);
    assert(copy->source_path.data() != original->source_path.data());
    assert(copy->mip_widths == original->mip_widths);
    assert(copy->mip_widths.data() != original->mip_widths.data());
    assert(copy->mip_heights.data() != original->mip_heights.data());
    assert(copy->mip_data_sizes.data() != original->mip_data_sizes.data());
    drop_texture(original);
    for (auto space : {TextureData::sRGB, TextureData::Linear}) {
        auto &t = *copy;
        t.SetColorSpace(space);
        record(t.GetWidth()); record(t.GetHeight()); record(t.GetNumFaces()); record(t.GetMipLevels());
        record(t.IsCompressed()); record(t.IsCube()); record(t.HasMipmaps());
        record(t.GetGLBaseFormat()); record(t.GetGLInternalFormat()); record(t.GetGLType());
        for (unsigned face = 0; face < faces; ++face) {
            for (unsigned mip = 0; mip < levels; ++mip) {
                record(t.GetMipWidth(mip)); record(t.GetMipHeight(mip));
                const unsigned bytes = t.GetMipDataSize(face, mip);
                assert(bytes != 0);
                record(bytes);
                fwrite(t.GetMipData(face, mip), 1, bytes, stdout);
            }
        }
        std::vector<unsigned char> output(width * height * 4, 0xca);
        t.GetUncompressedData(output.data());
        // The control API unflips its readback for flagged KTX faces.
        // Normalize the control to the physical row order of the mip data.
        for (unsigned y=0; y<height; ++y) {
            for (unsigned x=0; x<width; ++x) {
                unsigned u = orientation & crnlib::cOrientationFlagXFlipped ? width-1-x : x;
                unsigned v = orientation & crnlib::cOrientationFlagYFlipped ? height-1-y : y;
                fwrite(output.data()+4*(v*width+u),1,4,stdout);
            }
        }
    }
    drop_texture(copy);
#endif
}

int main() {
    using namespace crnlib;
    for (auto fmt : {PIXEL_FMT_DXT1, PIXEL_FMT_DXT1A, PIXEL_FMT_DXT3, PIXEL_FMT_DXT5,
                     PIXEL_FMT_R8G8B8, PIXEL_FMT_A8R8G8B8}) {
        for (auto flags : {cDefaultOrientationFlags, cOrientationFlagYFlipped, cOrientationFlagXFlipped}) {
            for (unsigned count : {1u, 6u}) {
                check(fmt, 1, 1, 1, count, flags);
                check(fmt, 15, 15, 4, count, flags);
                check(fmt, 64, 64, 7, count, flags);
            }
            check(fmt, 3, 19, 5, 1, flags);
        }
    }
}
