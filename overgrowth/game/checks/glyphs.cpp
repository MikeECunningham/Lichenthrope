// SPDX-License-Identifier: Apache-2.0
#include <Graphics/font_bitmap.h>
#include <cassert>
#include <cstdint>
#include <cstdio>
#include <vector>

extern "C" uint8_t rust_coverage(const FT_Bitmap*, int, int);
extern "C" int32_t rust_render(FT_Face, uint64_t);

static uint64_t samples;

static std::vector<int> image(const FT_Bitmap& map, bool rust) {
    std::vector<int> pixels;
    for (unsigned y = 0; y < map.rows; ++y) {
        for (unsigned x = 0; x < map.width; ++x) {
            pixels.push_back(rust ? rust_coverage(&map, x, y)
                                  : FontBitmap::Coverage(map, x, y));
            samples += rust;
        }
    }
    return pixels;
}

static void verify(FT_Face face, unsigned long codepoint) {
    FT_Matrix matrix{0, -65536, 65536, 0};
    FT_Vector delta{167, 217};
    FT_Set_Transform(face, &matrix, &delta);
    int error = FontBitmap::RenderAtlasGlyph(face, codepoint);
    auto slot = face->glyph;
    auto expected = image(slot->bitmap, false);
    int left = slot->bitmap_left, top = slot->bitmap_top;
    auto width = slot->bitmap.width, height = slot->bitmap.rows;
    FT_Set_Transform(face, &matrix, &delta);
    assert(error == rust_render(face, codepoint));
    assert(slot->bitmap_left == left && slot->bitmap_top == top);
    assert(slot->bitmap.width == width && slot->bitmap.rows == height);
    assert(image(slot->bitmap, true) == expected);
}

int main(int argc, char** argv) {
    assert(argc > 1);
    uint8_t buffer[256];
    for (unsigned i = 0; i < sizeof buffer; ++i) buffer[i] = (i * 157) ^ 41;
    FT_Bitmap bitmap{};
    for (int pitch : {-32, 32}) {
        bitmap.pitch = pitch;
        bitmap.buffer = buffer + (pitch < 0 ? 224 : 0);
        bitmap.rows = 8;
        for (auto mode : {FT_PIXEL_MODE_GRAY, FT_PIXEL_MODE_MONO}) {
            bitmap.pixel_mode = mode;
            bitmap.width = mode == FT_PIXEL_MODE_MONO ? 229 : 29;
            assert(image(bitmap, false) == image(bitmap, true));
        }
    }
    FT_Library library{};
    assert(FT_Init_FreeType(&library) == 0);
    for (int i = 1; i < argc; ++i) {
        FT_Face face{};
        assert(FT_New_Face(library, argv[i], 0, &face) == 0);
        for (unsigned size : {9, 18, 32, 50, 83}) {
            assert(FT_Set_Pixel_Sizes(face, 0, size) == 0);
            for (unsigned long c = 32; c < 256; ++c) verify(face, c);
            for (unsigned long c : {0x15Bu, 0x440u, 0x04e8u, 0x0608u,
                                    0x306Au, 0x4e0bu, 0x1f302u}) verify(face, c);
        }
        assert(FT_Done_Face(face) == 0);
    }
    FT_Done_FreeType(library);
    std::printf("%d font faces, %llu bitmap samples matched\n", argc - 1,
                static_cast<unsigned long long>(samples));
}
