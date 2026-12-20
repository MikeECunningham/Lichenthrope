// ABI storage, native library calls and class dispatch for Graphics/text.
// Game logic lives in ../src/graphics/text.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: text.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------
#include "text.h"
#include <ft2build.h>
#include FT_FREETYPE_H

#include <Graphics/reversez.h>
#include <Graphics/textures.h>
#include <Graphics/graphics.h>
#include <Graphics/font_renderer.h>
#include <Graphics/shaders.h>
#include <Graphics/Billboard.h>
#include <Graphics/pxdebugdraw.h>
#include <Graphics/vbocontainer.h>

#include <Internal/error.h>
#include <Internal/profiler.h>

#include <Timing/timingevent.h>
#include <Timing/intel_gl_perf.h>

#include <Images/texture_data.h>
#include <Images/image_export.hpp>

#include <Memory/allocation.h>
#include <Compat/fileio.h>
#include <Scripting/angelscript/ascontext.h>
#include <Wrappers/glm.h>
#include <Logging/logdata.h>
#include <Utility/assert.h>

#include <SDL_assert.h>
#include <utf8/utf8.h>
#include <ft2build.h>
#include FT_FREETYPE_H

#include <vector>
#include <map>
#include <string>
#include <list>

extern TextAtlas g_text_atlas[kNumTextAtlas];
extern TextAtlasRenderer g_text_atlas_renderer;

// A rectangular image that accumulates Freetype bitmaps, and can be copied to
// an OpenGL texture
class TextCanvas {
   public:
    typedef std::vector<unsigned char> MemoryBlock;
    void Create(int width, int height);
    void AddBitmap(int x, int y, const FT_Bitmap& bitmap);
    void GetBGRA(MemoryBlock* mem_to_fill);
    void Clear();
    void SetPenColor(int r, int g, int b, int a);
    void RenderToConsole();
    int width();
    int height();

   private:
    struct PenColor {
        unsigned char r, g, b, a;
    };
    PenColor pen_color_;
    int width_, height_;
    std::vector<unsigned char> pixels_;
};

int mix(int a, int b, int amount);

void RenderCharacterToConsole(int face_id, uint32_t character);

TextureRef CreateTextureFromBGRABlock(const TextCanvas::MemoryBlock& bgra_block, int width, int height);

struct TextCanvasTextureImpl {
    TextCanvas::MemoryBlock bgra_block;
    TextureRef texture_ref;
    TextCanvas text_canvas;
    FT_Vector pen;
    float pen_rotation;
};

void FillTextureFromBGRABlock(const TextureRef& texture_ref, const TextCanvas::MemoryBlock& bgra_block, int width, int height);

// Get the coordinates of the cursor after a given letter in an edit field

// Get the cursor index given a mouse click position (text canvas space)

int ASGetFontFaceID(const std::string& path, int pixel_height);

// TODO: this should not be a global variable right here
extern ASTextContext g_as_text_context;



namespace { namespace check_TEXT_CANVAS_WIDTH { using lc_type=TextCanvas; static_assert(__builtin_offsetof(lc_type, width_)==4, "Check TEXT_CANVAS_WIDTH offset"); } }
namespace { namespace check_TEXT_CANVAS_HEIGHT { using lc_type=TextCanvas; static_assert(__builtin_offsetof(lc_type, height_)==8, "Check TEXT_CANVAS_HEIGHT offset"); } }
namespace { namespace check_TEXT_CANVAS_PIXELS { using lc_type=TextCanvas; static_assert(__builtin_offsetof(lc_type, pixels_)==16, "Check TEXT_CANVAS_PIXELS offset"); } }
namespace { namespace check_TEXT_CANVAS_PEN_COLOR { using lc_type=TextCanvas; static_assert(__builtin_offsetof(lc_type, pen_color_)==0, "Check TEXT_CANVAS_PEN_COLOR offset"); } }
namespace { namespace check_PEN_COLOR_R { using lc_type=TextCanvas::PenColor; static_assert(__builtin_offsetof(lc_type, r)==0, "Check PEN_COLOR_R offset"); } }
namespace { namespace check_PEN_COLOR_G { using lc_type=TextCanvas::PenColor; static_assert(__builtin_offsetof(lc_type, g)==1, "Check PEN_COLOR_G offset"); } }
namespace { namespace check_PEN_COLOR_B { using lc_type=TextCanvas::PenColor; static_assert(__builtin_offsetof(lc_type, b)==2, "Check PEN_COLOR_B offset"); } }
namespace { namespace check_PEN_COLOR_A { using lc_type=TextCanvas::PenColor; static_assert(__builtin_offsetof(lc_type, a)==3, "Check PEN_COLOR_A offset"); } }
namespace { namespace check_FT_BITMAP_WIDTH { using lc_type=FT_Bitmap_; static_assert(__builtin_offsetof(lc_type, width)==4, "Check FT_BITMAP_WIDTH offset"); } }
namespace { namespace check_FT_BITMAP_ROWS { using lc_type=FT_Bitmap_; static_assert(__builtin_offsetof(lc_type, rows)==0, "Check FT_BITMAP_ROWS offset"); } }
namespace { namespace check_FT_GLYPH_SLOT_REC_BITMAP { using lc_type=FT_GlyphSlotRec_; static_assert(__builtin_offsetof(lc_type, bitmap)==152, "Check FT_GLYPH_SLOT_REC_BITMAP offset"); } }
namespace { namespace check_FT_BITMAP_BUFFER { using lc_type=FT_Bitmap_; static_assert(__builtin_offsetof(lc_type, buffer)==16, "Check FT_BITMAP_BUFFER offset"); } }
namespace { namespace check_TEXT_CANVAS_TEXTURE_IMPL_PEN_ROTATION { using lc_type=TextCanvasTextureImpl; static_assert(__builtin_offsetof(lc_type, pen_rotation)==88, "Check TEXT_CANVAS_TEXTURE_IMPL_PEN_ROTATION offset"); } }
namespace { namespace check_TEXT_CANVAS_TEXTURE_IMPL_PEN { using lc_type=TextCanvasTextureImpl; static_assert(__builtin_offsetof(lc_type, pen)==72, "Check TEXT_CANVAS_TEXTURE_IMPL_PEN offset"); } }
namespace { namespace check_FT_VECTOR_X { using lc_type=FT_Vector_; static_assert(__builtin_offsetof(lc_type, x)==0, "Check FT_VECTOR_X offset"); } }
namespace { namespace check_FT_VECTOR_Y { using lc_type=FT_Vector_; static_assert(__builtin_offsetof(lc_type, y)==8, "Check FT_VECTOR_Y offset"); } }
namespace { namespace check_TEXT_CANVAS_TEXTURE_IMPL { using lc_type=TextCanvasTexture; static_assert(__builtin_offsetof(lc_type, impl_)==0, "Check TEXT_CANVAS_TEXTURE_IMPL offset"); } }
namespace { namespace check_TEXT_CANVAS_TEXTURE_IMPL_TEXT_CANVAS { using lc_type=TextCanvasTextureImpl; static_assert(__builtin_offsetof(lc_type, text_canvas)==32, "Check TEXT_CANVAS_TEXTURE_IMPL_TEXT_CANVAS offset"); } }
namespace { namespace check_TEXT_CANVAS_TEXTURE_IMPL_BGRA_BLOCK { using lc_type=TextCanvasTextureImpl; static_assert(__builtin_offsetof(lc_type, bgra_block)==0, "Check TEXT_CANVAS_TEXTURE_IMPL_BGRA_BLOCK offset"); } }
namespace { namespace check_TEXT_CANVAS_TEXTURE_IMPL_TEXTURE_REF { using lc_type=TextCanvasTextureImpl; static_assert(__builtin_offsetof(lc_type, texture_ref)==24, "Check TEXT_CANVAS_TEXTURE_IMPL_TEXTURE_REF offset"); } }
namespace { namespace check_FT_MATRIX_XX { using lc_type=FT_Matrix_; static_assert(__builtin_offsetof(lc_type, xx)==0, "Check FT_MATRIX_XX offset"); } }
namespace { namespace check_FT_MATRIX_XY { using lc_type=FT_Matrix_; static_assert(__builtin_offsetof(lc_type, xy)==8, "Check FT_MATRIX_XY offset"); } }
namespace { namespace check_FT_MATRIX_YX { using lc_type=FT_Matrix_; static_assert(__builtin_offsetof(lc_type, yx)==16, "Check FT_MATRIX_YX offset"); } }
namespace { namespace check_FT_MATRIX_YY { using lc_type=FT_Matrix_; static_assert(__builtin_offsetof(lc_type, yy)==24, "Check FT_MATRIX_YY offset"); } }
namespace { namespace check_TEXT_METRICS_ADVANCE { using lc_type=TextMetrics; static_assert(__builtin_offsetof(lc_type, advance)==0, "Check TEXT_METRICS_ADVANCE offset"); } }
namespace { namespace check_TEXT_METRICS_BOUNDS { using lc_type=TextMetrics; static_assert(__builtin_offsetof(lc_type, bounds)==8, "Check TEXT_METRICS_BOUNDS offset"); } }
namespace { namespace check_FT_GLYPH_SLOT_REC_METRICS { using lc_type=FT_GlyphSlotRec_; static_assert(__builtin_offsetof(lc_type, metrics)==48, "Check FT_GLYPH_SLOT_REC_METRICS offset"); } }
namespace { namespace check_FT_GLYPH_METRICS_HORI_BEARING_X { using lc_type=FT_Glyph_Metrics_; static_assert(__builtin_offsetof(lc_type, horiBearingX)==16, "Check FT_GLYPH_METRICS_HORI_BEARING_X offset"); } }
namespace { namespace check_FT_GLYPH_METRICS_WIDTH { using lc_type=FT_Glyph_Metrics_; static_assert(__builtin_offsetof(lc_type, width)==0, "Check FT_GLYPH_METRICS_WIDTH offset"); } }
namespace { namespace check_FT_GLYPH_METRICS_HORI_BEARING_Y { using lc_type=FT_Glyph_Metrics_; static_assert(__builtin_offsetof(lc_type, horiBearingY)==24, "Check FT_GLYPH_METRICS_HORI_BEARING_Y offset"); } }
namespace { namespace check_FT_GLYPH_METRICS_HEIGHT { using lc_type=FT_Glyph_Metrics_; static_assert(__builtin_offsetof(lc_type, height)==8, "Check FT_GLYPH_METRICS_HEIGHT offset"); } }
namespace { namespace check_FT_GLYPH_SLOT_REC_ADVANCE { using lc_type=FT_GlyphSlotRec_; static_assert(__builtin_offsetof(lc_type, advance)==128, "Check FT_GLYPH_SLOT_REC_ADVANCE offset"); } }
namespace { namespace check_CANVAS_TEXT_STYLE_FONT_FACE_ID { using lc_type=CanvasTextStyle; static_assert(__builtin_offsetof(lc_type, font_face_id)==0, "Check CANVAS_TEXT_STYLE_FONT_FACE_ID offset"); } }
namespace { namespace check_CANVAS_TEXT_STYLE_ALIGNMENT { using lc_type=CanvasTextStyle; static_assert(__builtin_offsetof(lc_type, alignment)==4, "Check CANVAS_TEXT_STYLE_ALIGNMENT offset"); } }
namespace { namespace check_FT_GLYPH_SLOT_REC_BITMAP_LEFT { using lc_type=FT_GlyphSlotRec_; static_assert(__builtin_offsetof(lc_type, bitmap_left)==192, "Check FT_GLYPH_SLOT_REC_BITMAP_LEFT offset"); } }
namespace { namespace check_FT_GLYPH_SLOT_REC_BITMAP_TOP { using lc_type=FT_GlyphSlotRec_; static_assert(__builtin_offsetof(lc_type, bitmap_top)==196, "Check FT_GLYPH_SLOT_REC_BITMAP_TOP offset"); } }
namespace { namespace check_TEXT_CANVAS_TEXTURE_DEBUG_DRAW_BILLBOARD_ID { using lc_type=TextCanvasTexture; static_assert(__builtin_offsetof(lc_type, debug_draw_billboard_id)==8, "Check TEXT_CANVAS_TEXTURE_DEBUG_DRAW_BILLBOARD_ID offset"); } }
namespace { namespace check_AS_TEXT_CONTEXT_TEXT_ATLAS_RENDERER_SETUP { using lc_type=ASTextContext; static_assert(__builtin_offsetof(lc_type, text_atlas_renderer_setup)==108216, "Check AS_TEXT_CONTEXT_TEXT_ATLAS_RENDERER_SETUP offset"); } }
namespace { namespace check_AS_TEXT_CONTEXT_TEXT_ATLAS_RENDERER { using lc_type=ASTextContext; static_assert(__builtin_offsetof(lc_type, text_atlas_renderer)==17944, "Check AS_TEXT_CONTEXT_TEXT_ATLAS_RENDERER offset"); } }
namespace { namespace check_AS_TEXT_CONTEXT_ATLASES { using lc_type=ASTextContext; static_assert(__builtin_offsetof(lc_type, atlases)==16, "Check AS_TEXT_CONTEXT_ATLASES offset"); } }
namespace { namespace check_CACHED_TEXT_ATLASES_NUM_ATLASES { using lc_type=CachedTextAtlases; static_assert(__builtin_offsetof(lc_type, num_atlases)==0, "Check CACHED_TEXT_ATLASES_NUM_ATLASES offset"); } }
namespace { namespace check_CACHED_TEXT_ATLASES_CACHED { using lc_type=CachedTextAtlases; static_assert(__builtin_offsetof(lc_type, cached)==8, "Check CACHED_TEXT_ATLASES_CACHED offset"); } }
namespace { namespace check_CACHED_TEXT_ATLAS_PATH { using lc_type=CachedTextAtlas; static_assert(__builtin_offsetof(lc_type, path)==0, "Check CACHED_TEXT_ATLAS_PATH offset"); } }
namespace { namespace check_CACHED_TEXT_ATLAS_PIXEL_HEIGHT { using lc_type=CachedTextAtlas; static_assert(__builtin_offsetof(lc_type, pixel_height)==512, "Check CACHED_TEXT_ATLAS_PIXEL_HEIGHT offset"); } }
namespace { namespace check_CACHED_TEXT_ATLAS_FLAGS { using lc_type=CachedTextAtlas; static_assert(__builtin_offsetof(lc_type, flags)==516, "Check CACHED_TEXT_ATLAS_FLAGS offset"); } }
namespace { namespace check_CACHED_TEXT_ATLAS_ATLAS { using lc_type=CachedTextAtlas; static_assert(__builtin_offsetof(lc_type, atlas)==520, "Check CACHED_TEXT_ATLAS_ATLAS offset"); } }
namespace { namespace check_AS_TEXT_CONTEXT_FONT_RENDERER { using lc_type=ASTextContext; static_assert(__builtin_offsetof(lc_type, font_renderer)==0, "Check AS_TEXT_CONTEXT_FONT_RENDERER offset"); } }
namespace { namespace check_TEXT_ATLAS_RENDERER_NUM_CHARACTERS { using lc_type=TextAtlasRenderer; static_assert(__builtin_offsetof(lc_type, num_characters)==0, "Check TEXT_ATLAS_RENDERER_NUM_CHARACTERS offset"); } }
namespace { namespace check_AS_TEXT_CONTEXT_GRAPHICS { using lc_type=ASTextContext; static_assert(__builtin_offsetof(lc_type, graphics)==8, "Check AS_TEXT_CONTEXT_GRAPHICS offset"); } }
namespace { namespace check_TEXT_METRICS_ASCENDER_RATIO { using lc_type=TextMetrics; static_assert(__builtin_offsetof(lc_type, ascenderRatio)==24, "Check TEXT_METRICS_ASCENDER_RATIO offset"); } }
namespace { namespace check_CHARACTER_INFO_LOWERCASE { using lc_type=CharacterInfo; static_assert(__builtin_offsetof(lc_type, lowercase)==4, "Check CHARACTER_INFO_LOWERCASE offset"); } }
namespace { namespace check_CHARACTER_INFO_CODEPOINT { using lc_type=CharacterInfo; static_assert(__builtin_offsetof(lc_type, codepoint)==0, "Check CHARACTER_INFO_CODEPOINT offset"); } }
namespace { namespace check_CHARACTER_INFO_WIDTH { using lc_type=CharacterInfo; static_assert(__builtin_offsetof(lc_type, width)==8, "Check CHARACTER_INFO_WIDTH offset"); } }
namespace { namespace check_CHARACTER_INFO_POS { using lc_type=CharacterInfo; static_assert(__builtin_offsetof(lc_type, pos)==20, "Check CHARACTER_INFO_POS offset"); } }
namespace { namespace check_CHARACTER_INFO_HEIGHT { using lc_type=CharacterInfo; static_assert(__builtin_offsetof(lc_type, height)==12, "Check CHARACTER_INFO_HEIGHT offset"); } }
namespace { namespace check_TEXT_ATLAS_ALPHABET { using lc_type=TextAtlas; static_assert(__builtin_offsetof(lc_type, alphabet)==8, "Check TEXT_ATLAS_ALPHABET offset"); } }
namespace { namespace check_FT_GLYPH_METRICS_HORI_ADVANCE { using lc_type=FT_Glyph_Metrics_; static_assert(__builtin_offsetof(lc_type, horiAdvance)==32, "Check FT_GLYPH_METRICS_HORI_ADVANCE offset"); } }
namespace { namespace check_CHARACTER_INFO_ADVANCE_X { using lc_type=CharacterInfo; static_assert(__builtin_offsetof(lc_type, advance_x)==16, "Check CHARACTER_INFO_ADVANCE_X offset"); } }
namespace { namespace check_CHARACTER_INFO_BEARING { using lc_type=CharacterInfo; static_assert(__builtin_offsetof(lc_type, bearing)==28, "Check CHARACTER_INFO_BEARING offset"); } }
namespace { namespace check_TEXT_ATLAS_ATLAS_DIMS { using lc_type=TextAtlas; static_assert(__builtin_offsetof(lc_type, atlas_dims)==0, "Check TEXT_ATLAS_ATLAS_DIMS offset"); } }
namespace { namespace check_TEXT_ATLAS_TEXTURE { using lc_type=TextAtlas; static_assert(__builtin_offsetof(lc_type, texture)==32, "Check TEXT_ATLAS_TEXTURE offset"); } }
namespace { namespace check_TEXT_ATLAS_PIXEL_HEIGHT { using lc_type=TextAtlas; static_assert(__builtin_offsetof(lc_type, pixel_height)==36, "Check TEXT_ATLAS_PIXEL_HEIGHT offset"); } }
namespace { namespace check_TEXT_ATLAS_RENDERER_SHADER_ID { using lc_type=TextAtlasRenderer; static_assert(__builtin_offsetof(lc_type, shader_id)==90248, "Check TEXT_ATLAS_RENDERER_SHADER_ID offset"); } }
namespace { namespace check_TEXT_ATLAS_RENDERER_SHADER_ATTRIB_VERT_COORD { using lc_type=TextAtlasRenderer; static_assert(__builtin_offsetof(lc_type, shader_attrib_vert_coord)==90252, "Check TEXT_ATLAS_RENDERER_SHADER_ATTRIB_VERT_COORD offset"); } }
namespace { namespace check_TEXT_ATLAS_RENDERER_SHADER_ATTRIB_TEX_COORD { using lc_type=TextAtlasRenderer; static_assert(__builtin_offsetof(lc_type, shader_attrib_tex_coord)==90256, "Check TEXT_ATLAS_RENDERER_SHADER_ATTRIB_TEX_COORD offset"); } }
namespace { namespace check_TEXT_ATLAS_RENDERER_UNIFORM_MVP_MAT { using lc_type=TextAtlasRenderer; static_assert(__builtin_offsetof(lc_type, uniform_mvp_mat)==90260, "Check TEXT_ATLAS_RENDERER_UNIFORM_MVP_MAT offset"); } }
namespace { namespace check_TEXT_ATLAS_RENDERER_UNIFORM_COLOR { using lc_type=TextAtlasRenderer; static_assert(__builtin_offsetof(lc_type, uniform_color)==90264, "Check TEXT_ATLAS_RENDERER_UNIFORM_COLOR offset"); } }
namespace { namespace check_TEXT_ATLAS_RENDERER_INDEX_VBO { using lc_type=TextAtlasRenderer; static_assert(__builtin_offsetof(lc_type, index_vbo)==90184, "Check TEXT_ATLAS_RENDERER_INDEX_VBO offset"); } }
namespace { namespace check_TEXT_ATLAS_RENDERER_VERT_VBO { using lc_type=TextAtlasRenderer; static_assert(__builtin_offsetof(lc_type, vert_vbo)==90120, "Check TEXT_ATLAS_RENDERER_VERT_VBO offset"); } }
namespace { namespace check_TEXT_ATLAS_RENDERER_VERTS { using lc_type=TextAtlasRenderer; static_assert(__builtin_offsetof(lc_type, verts)==24580, "Check TEXT_ATLAS_RENDERER_VERTS offset"); } }
namespace { namespace check_TEXT_ATLAS_RENDERER_INDICES { using lc_type=TextAtlasRenderer; static_assert(__builtin_offsetof(lc_type, indices)==4, "Check TEXT_ATLAS_RENDERER_INDICES offset"); } }
namespace { namespace check_GL_STATE_BLEND { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend)==2, "Check GL_STATE_BLEND offset"); } }
namespace { namespace check_GL_STATE_CULL_FACE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, cull_face)==1, "Check GL_STATE_CULL_FACE offset"); } }
namespace { namespace check_GL_STATE_DEPTH_WRITE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_write)==3, "Check GL_STATE_DEPTH_WRITE offset"); } }
namespace { namespace check_GL_STATE_DEPTH_TEST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_test)==0, "Check GL_STATE_DEPTH_TEST offset"); } }
namespace { namespace check_GRAPHICS_WINDOW_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, window_dims)==1748, "Check GRAPHICS_WINDOW_DIMS offset"); } }
static_assert(
    sizeof(CanvasTextStyle)==8 &&
    __builtin_offsetof(CanvasTextStyle,font_face_id)==0 &&
    sizeof(decltype(CanvasTextStyle::font_face_id))==4 &&
    __builtin_offsetof(CanvasTextStyle,alignment)==4 &&
    sizeof(decltype(CanvasTextStyle::alignment))==4, "Check canvas_text_style defaults");
static_assert(sizeof(g_as_text_context) == 108224, "Global layout of g_as_text_context");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(CharacterInfo)==36, "Rust element width");
static_assert(sizeof(unsigned char) == 1, "Element size for unsigned char");
static_assert(sizeof(vec4) == 16 && alignof(vec4) <= 16 &&
              std::is_trivially_copy_constructible<vec4>::value && std::is_trivially_destructible<vec4>::value);

static_assert(std::is_trivially_destructible<CanvasTextStyle>::value, "Rust static storage lifetime");

static_assert(sizeof(TextMetrics) == 28 && std::is_trivially_copyable<TextMetrics>::value, "Rust value assignment");

static_assert(offsetof(FT_Bitmap, pitch)==8 && sizeof(FT_Bitmap::pitch)==4);
static_assert(offsetof(FT_Bitmap, buffer)==16 && offsetof(FT_Bitmap, pixel_mode)==26);
static_assert(FT_PIXEL_MODE_MONO==1 && FT_LOAD_DEFAULT==0 && FT_RENDER_MODE_NORMAL==0);

static_assert(sizeof(TextCanvasTextureImpl)==96 && sizeof(TextCanvas)==40 &&
             sizeof(CharacterInfo)==36 && sizeof(CachedTextAtlas)==560 &&
             sizeof(TextAtlas)==40 && sizeof(TextAtlasRenderer)==90272 &&
             CachedTextAtlases::kMaxAtlases==32 && kNumTextAtlas==2,
             "Rust font cache storage");
