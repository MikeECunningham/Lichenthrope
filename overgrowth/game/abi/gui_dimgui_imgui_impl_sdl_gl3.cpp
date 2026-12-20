// ABI storage, native library calls and class dispatch for GUI/dimgui/imgui_impl_sdl_gl3.
// Game logic lives in ../src/gui/dimgui/imgui_impl_sdl_gl3.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: imgui_impl_sdl_gl3.cpp
//      Developer: Wolfire Games LLC
//    Description: This is the OpenGL 3 rendering implementation from the Dear IMGUI
//                 projects with some minor modifications for use in Overgrowth.
//        License: MIT, see below
//-----------------------------------------------------------------------------
//
//  The MIT License (MIT)
//
//  Copyright(c) 2014 - 2022 Omar Cornut
//
//  Permission is hereby granted, free of charge, to any person obtaining a copy
//  of this software and associated documentation files(the "Software"), to deal
//  in the Software without restriction, including without limitation the rights
//  to use, copy, modify, merge, publish, distribute, sublicense, and /or sell
//  copies of the Software, and to permit persons to whom the Software is
//  furnished to do so, subject to the following conditions :
//
//  The above copyright noticeand this permission notice shall be included in all
//  copies or substantial portions of the Software.
//
//  THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
//  IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
//  FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.IN NO EVENT SHALL THE
//  AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
//  LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
//  OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
//  SOFTWARE.
//-----------------------------------------------------------------------------
// ImGui SDL2 binding with OpenGL3
// In this binding, ImTextureID is used to store an OpenGL 'GLuint' texture identifier. Read the FAQ about ImTextureID in imgui.cpp.

// You can copy and use unmodified imgui_impl_* files in your project. See main.cpp for an example of using this.
// If you use this binding you'll need to call 4 functions: ImGui_ImplXXXX_Init(), ImGui_ImplXXXX_NewFrame(), ImGui::Render() and ImGui_ImplXXXX_Shutdown().
// If you are new to ImGui, see examples/README.txt and documentation at the top of imgui.cpp.
// https://github.com/ocornut/imgui

#include "imgui.h"
#include "imgui_impl_sdl_gl3.h"

#include <imgui-1.85/implot.h>
#include <imgui-1.85/implot_internal.h>

#include <Online/online.h>
#include <SDL.h>
#include <SDL_syswm.h>
#include <Graphics/graphics.h>
#include <Graphics/render_backend.h>
#include <Graphics/reversez.h>
#include <Graphics/Vulkan/vk_backend.h>
#include <Graphics/shaders.h>
#include <Graphics/textures.h>
#include <Graphics/vboringcontainer.h>
#include <UserInput/input.h>
#include <UserInput/window_pointer.h>
#include <Internal/filesystem.h>
#include <Internal/config.h>

#include <glm/glm.hpp>
#include <glm/gtc/type_ptr.hpp>

#include <algorithm>
#include <cstddef>
#include <iterator>

// Data

static_assert(sizeof(TextureRef)==4, "Texture reference");

// This is the main rendering function that you have to implement and provide to ImGui (via setting up 'RenderDrawListsFn' in the ImGuiIO structure)
// If text or lines are blurry when integrating ImGui in your engine:
// - in your Render function, try translating your projection matrix by (0.5f,0.5f) or (0.375f,0.375f)
//
// Overgrowth Online (GL 4.6 stage 5.0): drawn through the engine (the imgui shader in
// Data/GLSL, vertices and indices in the frame ring, state through Graphics, textures
// through Textures), so the same code draws on the Vulkan backend. A texture id is a
// Textures slot + 1 (Textures::ImGuiTextureID)

int KeyRemap(int key);

void ImGui_ImplSdlGL3_CreateFontsTexture();

namespace { namespace check_IM_GUI_IO_DISPLAY_SIZE { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, DisplaySize)==8, "Check IM_GUI_IO_DISPLAY_SIZE offset"); } }
namespace { namespace check_IM_VEC2_X { using lc_type=ImVec2; static_assert(__builtin_offsetof(lc_type, x)==0, "Check IM_VEC2_X offset"); } }
namespace { namespace check_IM_GUI_IO_DISPLAY_FRAMEBUFFER_SCALE { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, DisplayFramebufferScale)==192, "Check IM_GUI_IO_DISPLAY_FRAMEBUFFER_SCALE offset"); } }
namespace { namespace check_IM_VEC2_Y { using lc_type=ImVec2; static_assert(__builtin_offsetof(lc_type, y)==4, "Check IM_VEC2_Y offset"); } }
namespace { namespace check_SHADERS_BOUND_PROGRAM { using lc_type=Shaders; static_assert(__builtin_offsetof(lc_type, bound_program)==48, "Check SHADERS_BOUND_PROGRAM offset"); } }
namespace { namespace check_GL_STATE_BLEND { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend)==2, "Check GL_STATE_BLEND offset"); } }
namespace { namespace check_GL_STATE_BLEND_SRC { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend_src)==4, "Check GL_STATE_BLEND_SRC offset"); } }
namespace { namespace check_GL_STATE_BLEND_DST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend_dst)==8, "Check GL_STATE_BLEND_DST offset"); } }
namespace { namespace check_GL_STATE_BLEND_ALPHA_SRC { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend_alpha_src)==16, "Check GL_STATE_BLEND_ALPHA_SRC offset"); } }
namespace { namespace check_GL_STATE_BLEND_ALPHA_DST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend_alpha_dst)==12, "Check GL_STATE_BLEND_ALPHA_DST offset"); } }
namespace { namespace check_GL_STATE_CULL_FACE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, cull_face)==1, "Check GL_STATE_CULL_FACE offset"); } }
namespace { namespace check_GL_STATE_DEPTH_TEST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_test)==0, "Check GL_STATE_DEPTH_TEST offset"); } }
namespace { namespace check_GL_STATE_DEPTH_WRITE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_write)==3, "Check GL_STATE_DEPTH_WRITE offset"); } }
namespace { namespace check_IM_DRAW_DATA_CMD_LISTS_COUNT { using lc_type=ImDrawData; static_assert(__builtin_offsetof(lc_type, CmdListsCount)==4, "Check IM_DRAW_DATA_CMD_LISTS_COUNT offset"); } }
namespace { namespace check_IM_DRAW_DATA_CMD_LISTS { using lc_type=ImDrawData; static_assert(__builtin_offsetof(lc_type, CmdLists)==16, "Check IM_DRAW_DATA_CMD_LISTS offset"); } }
namespace { namespace check_IM_DRAW_LIST_VTX_BUFFER { using lc_type=ImDrawList; static_assert(__builtin_offsetof(lc_type, VtxBuffer)==32, "Check IM_DRAW_LIST_VTX_BUFFER offset"); } }
namespace { namespace check_IM_VECTOR_SIZE { using lc_type=ImVector<ImDrawVert>; static_assert(__builtin_offsetof(lc_type, Size)==0, "Check IM_VECTOR_SIZE offset"); } }
namespace { namespace check_IM_DRAW_LIST_IDX_BUFFER { using lc_type=ImDrawList; static_assert(__builtin_offsetof(lc_type, IdxBuffer)==16, "Check IM_DRAW_LIST_IDX_BUFFER offset"); } }
namespace { namespace check_IM_VECTOR_SIZE_2 { using lc_type=ImVector<unsigned short>; static_assert(__builtin_offsetof(lc_type, Size)==0, "Check IM_VECTOR_SIZE_2 offset"); } }
namespace { namespace check_ALLOCATION_PTR { using lc_type=FrameRing::Allocation; static_assert(__builtin_offsetof(lc_type, ptr)==8, "Check ALLOCATION_PTR offset"); } }
namespace { namespace check_IM_VECTOR_DATA { using lc_type=ImVector<ImDrawVert>; static_assert(__builtin_offsetof(lc_type, Data)==8, "Check IM_VECTOR_DATA offset"); } }
namespace { namespace check_IM_VECTOR_DATA_2 { using lc_type=ImVector<unsigned short>; static_assert(__builtin_offsetof(lc_type, Data)==8, "Check IM_VECTOR_DATA_2 offset"); } }
namespace { namespace check_ALLOCATION_BUFFER { using lc_type=FrameRing::Allocation; static_assert(__builtin_offsetof(lc_type, buffer)==0, "Check ALLOCATION_BUFFER offset"); } }
namespace { namespace check_ALLOCATION_OFFSET { using lc_type=FrameRing::Allocation; static_assert(__builtin_offsetof(lc_type, offset)==4, "Check ALLOCATION_OFFSET offset"); } }
namespace { namespace check_IM_DRAW_LIST_CMD_BUFFER { using lc_type=ImDrawList; static_assert(__builtin_offsetof(lc_type, CmdBuffer)==0, "Check IM_DRAW_LIST_CMD_BUFFER offset"); } }
namespace { namespace check_IM_VECTOR_SIZE_3 { using lc_type=ImVector<ImDrawCmd>; static_assert(__builtin_offsetof(lc_type, Size)==0, "Check IM_VECTOR_SIZE_3 offset"); } }
namespace { namespace check_IM_DRAW_CMD_USER_CALLBACK { using lc_type=ImDrawCmd; static_assert(__builtin_offsetof(lc_type, UserCallback)==40, "Check IM_DRAW_CMD_USER_CALLBACK offset"); } }
namespace { namespace check_IM_DRAW_CMD_TEXTURE_ID { using lc_type=ImDrawCmd; static_assert(__builtin_offsetof(lc_type, TextureId)==16, "Check IM_DRAW_CMD_TEXTURE_ID offset"); } }
namespace { namespace check_IM_DRAW_CMD_CLIP_RECT { using lc_type=ImDrawCmd; static_assert(__builtin_offsetof(lc_type, ClipRect)==0, "Check IM_DRAW_CMD_CLIP_RECT offset"); } }
namespace { namespace check_IM_VEC4_X { using lc_type=ImVec4; static_assert(__builtin_offsetof(lc_type, x)==0, "Check IM_VEC4_X offset"); } }
namespace { namespace check_IM_VEC4_W { using lc_type=ImVec4; static_assert(__builtin_offsetof(lc_type, w)==12, "Check IM_VEC4_W offset"); } }
namespace { namespace check_IM_VEC4_Z { using lc_type=ImVec4; static_assert(__builtin_offsetof(lc_type, z)==8, "Check IM_VEC4_Z offset"); } }
namespace { namespace check_IM_VEC4_Y { using lc_type=ImVec4; static_assert(__builtin_offsetof(lc_type, y)==4, "Check IM_VEC4_Y offset"); } }
namespace { namespace check_IM_DRAW_CMD_ELEM_COUNT { using lc_type=ImDrawCmd; static_assert(__builtin_offsetof(lc_type, ElemCount)==32, "Check IM_DRAW_CMD_ELEM_COUNT offset"); } }
namespace { namespace check_SDL_EVENT_TYPE { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, type)==0, "Check SDL_EVENT_TYPE offset"); } }
namespace { namespace check_SDL_EVENT_WHEEL { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, wheel)==0, "Check SDL_EVENT_WHEEL offset"); } }
namespace { namespace check_SDL_MOUSE_WHEEL_EVENT_Y { using lc_type=SDL_MouseWheelEvent; static_assert(__builtin_offsetof(lc_type, y)==20, "Check SDL_MOUSE_WHEEL_EVENT_Y offset"); } }
namespace { namespace check_SDL_EVENT_BUTTON { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, button)==0, "Check SDL_EVENT_BUTTON offset"); } }
namespace { namespace check_SDL_MOUSE_BUTTON_EVENT_BUTTON { using lc_type=SDL_MouseButtonEvent; static_assert(__builtin_offsetof(lc_type, button)==16, "Check SDL_MOUSE_BUTTON_EVENT_BUTTON offset"); } }
namespace { namespace check_SDL_EVENT_TEXT { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, text)==0, "Check SDL_EVENT_TEXT offset"); } }
namespace { namespace check_SDL_TEXT_INPUT_EVENT_TEXT { using lc_type=SDL_TextInputEvent; static_assert(__builtin_offsetof(lc_type, text)==12, "Check SDL_TEXT_INPUT_EVENT_TEXT offset"); } }
namespace { namespace check_SDL_EVENT_KEY { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, key)==0, "Check SDL_EVENT_KEY offset"); } }
namespace { namespace check_SDL_KEYBOARD_EVENT_KEYSYM { using lc_type=SDL_KeyboardEvent; static_assert(__builtin_offsetof(lc_type, keysym)==16, "Check SDL_KEYBOARD_EVENT_KEYSYM offset"); } }
namespace { namespace check_SDL_KEYSYM_SYM { using lc_type=SDL_Keysym; static_assert(__builtin_offsetof(lc_type, sym)==4, "Check SDL_KEYSYM_SYM offset"); } }
namespace { namespace check_SDL_KEYBOARD_EVENT_REPEAT { using lc_type=SDL_KeyboardEvent; static_assert(__builtin_offsetof(lc_type, repeat)==13, "Check SDL_KEYBOARD_EVENT_REPEAT offset"); } }
namespace { namespace check_IM_GUI_IO_KEYS_DOWN { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, KeysDown)==324, "Check IM_GUI_IO_KEYS_DOWN offset"); } }
namespace { namespace check_IM_GUI_IO_KEY_SHIFT { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, KeyShift)==321, "Check IM_GUI_IO_KEY_SHIFT offset"); } }
namespace { namespace check_IM_GUI_IO_KEY_CTRL { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, KeyCtrl)==320, "Check IM_GUI_IO_KEY_CTRL offset"); } }
namespace { namespace check_IM_GUI_IO_KEY_ALT { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, KeyAlt)==322, "Check IM_GUI_IO_KEY_ALT offset"); } }
namespace { namespace check_IM_GUI_IO_KEY_SUPER { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, KeySuper)==323, "Check IM_GUI_IO_KEY_SUPER offset"); } }
namespace { namespace check_IM_GUI_IO_FONTS { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, Fonts)==168, "Check IM_GUI_IO_FONTS offset"); } }
namespace { namespace check_IM_FONT_ATLAS_TEX_ID { using lc_type=ImFontAtlas; static_assert(__builtin_offsetof(lc_type, TexID)==8, "Check IM_FONT_ATLAS_TEX_ID offset"); } }
namespace { namespace check_IM_GUI_IO_FONT_DEFAULT { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, FontDefault)==184, "Check IM_GUI_IO_FONT_DEFAULT offset"); } }
namespace { namespace check_IM_GUI_IO_CONFIG_FLAGS { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, ConfigFlags)==0, "Check IM_GUI_IO_CONFIG_FLAGS offset"); } }
namespace { namespace check_IM_GUI_IO_KEY_MAP { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, KeyMap)==52, "Check IM_GUI_IO_KEY_MAP offset"); } }
namespace { namespace check_IM_GUI_IO_SET_CLIPBOARD_TEXT_FN { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, SetClipboardTextFn)==264, "Check IM_GUI_IO_SET_CLIPBOARD_TEXT_FN offset"); } }
namespace { namespace check_IM_GUI_IO_GET_CLIPBOARD_TEXT_FN { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, GetClipboardTextFn)==256, "Check IM_GUI_IO_GET_CLIPBOARD_TEXT_FN offset"); } }
namespace { namespace check_IM_GUI_IO_CLIPBOARD_USER_DATA { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, ClipboardUserData)==272, "Check IM_GUI_IO_CLIPBOARD_USER_DATA offset"); } }
namespace { namespace check_PLAYER_INPUT_KEY_DOWN { using lc_type=PlayerInput; static_assert(__builtin_offsetof(lc_type, key_down)==8, "Check PLAYER_INPUT_KEY_DOWN offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, KeyState>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_KEY_STATE_COUNT { using lc_type=KeyState; static_assert(__builtin_offsetof(lc_type, count)==0, "Check KEY_STATE_COUNT offset"); } }
namespace { namespace check_KEY_STATE_DEPTH { using lc_type=KeyState; static_assert(__builtin_offsetof(lc_type, depth)==8, "Check KEY_STATE_DEPTH offset"); } }
namespace { namespace check_IM_GUI_IO_NAV_INPUTS { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, NavInputs)==836, "Check IM_GUI_IO_NAV_INPUTS offset"); } }
namespace { namespace check_IM_GUI_IO_BACKEND_FLAGS { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, BackendFlags)==4, "Check IM_GUI_IO_BACKEND_FLAGS offset"); } }
namespace { namespace check_IM_GUI_CONTEXT_NAV_WINDOWING_TARGET { using lc_type=ImGuiContext; static_assert(__builtin_offsetof(lc_type, NavWindowingTarget)==7992, "Check IM_GUI_CONTEXT_NAV_WINDOWING_TARGET offset"); } }
namespace { namespace check_IM_GUI_CONTEXT_NAV_WINDOWING_TOGGLE_LAYER { using lc_type=ImGuiContext; static_assert(__builtin_offsetof(lc_type, NavWindowingToggleLayer)==8024, "Check IM_GUI_CONTEXT_NAV_WINDOWING_TOGGLE_LAYER offset"); } }
namespace { namespace check_IM_GUI_IO_NAV_INPUTS_DOWN_DURATION { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, NavInputsDownDuration)==5284, "Check IM_GUI_IO_NAV_INPUTS_DOWN_DURATION offset"); } }
namespace { namespace check_IM_GUI_CONTEXT_NAV_DISABLE_MOUSE_HOVER { using lc_type=ImGuiContext; static_assert(__builtin_offsetof(lc_type, NavDisableMouseHover)==7771, "Check IM_GUI_CONTEXT_NAV_DISABLE_MOUSE_HOVER offset"); } }
namespace { namespace check_IM_GUI_CONTEXT_NAV_DISABLE_HIGHLIGHT { using lc_type=ImGuiContext; static_assert(__builtin_offsetof(lc_type, NavDisableHighlight)==7770, "Check IM_GUI_CONTEXT_NAV_DISABLE_HIGHLIGHT offset"); } }
namespace { namespace check_IM_GUI_CONTEXT_ACTIVE_ID { using lc_type=ImGuiContext; static_assert(__builtin_offsetof(lc_type, ActiveId)==7268, "Check IM_GUI_CONTEXT_ACTIVE_ID offset"); } }
namespace { namespace check_IM_GUI_CONTEXT_INPUT_TEXT_STATE { using lc_type=ImGuiContext; static_assert(__builtin_offsetof(lc_type, InputTextState)==8424, "Check IM_GUI_CONTEXT_INPUT_TEXT_STATE offset"); } }
namespace { namespace check_IM_GUI_INPUT_TEXT_STATE_ID { using lc_type=ImGuiInputTextState; static_assert(__builtin_offsetof(lc_type, ID)==0, "Check IM_GUI_INPUT_TEXT_STATE_ID offset"); } }
namespace { namespace check_PLAYER_INPUT_ENABLED { using lc_type=PlayerInput; static_assert(__builtin_offsetof(lc_type, enabled)==0, "Check PLAYER_INPUT_ENABLED offset"); } }
namespace { namespace check_PLAYER_INPUT_REMOTE_CONTROLLED { using lc_type=PlayerInput; static_assert(__builtin_offsetof(lc_type, remote_controlled)==1, "Check PLAYER_INPUT_REMOTE_CONTROLLED offset"); } }
namespace { namespace check_IM_GUI_CONTEXT_NAV_WINDOW { using lc_type=ImGuiContext; static_assert(__builtin_offsetof(lc_type, NavWindow)==7696, "Check IM_GUI_CONTEXT_NAV_WINDOW offset"); } }
namespace { namespace check_IM_GUI_WINDOW_SCROLL_MAX { using lc_type=ImGuiWindow; static_assert(__builtin_offsetof(lc_type, ScrollMax)==100, "Check IM_GUI_WINDOW_SCROLL_MAX offset"); } }
namespace { namespace check_IM_GUI_WINDOW_PARENT_WINDOW { using lc_type=ImGuiWindow; static_assert(__builtin_offsetof(lc_type, ParentWindow)==824, "Check IM_GUI_WINDOW_PARENT_WINDOW offset"); } }
namespace { namespace check_IM_GUI_WINDOW_WAS_ACTIVE { using lc_type=ImGuiWindow; static_assert(__builtin_offsetof(lc_type, WasActive)==143, "Check IM_GUI_WINDOW_WAS_ACTIVE offset"); } }
namespace { namespace check_IM_GUI_WINDOW_FLAGS { using lc_type=ImGuiWindow; static_assert(__builtin_offsetof(lc_type, Flags)==12, "Check IM_GUI_WINDOW_FLAGS offset"); } }
namespace { namespace check_IM_GUI_WINDOW_SCROLL { using lc_type=ImGuiWindow; static_assert(__builtin_offsetof(lc_type, Scroll)==92, "Check IM_GUI_WINDOW_SCROLL offset"); } }
namespace { namespace check_IM_GUI_IO_DELTA_TIME { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, DeltaTime)==16, "Check IM_GUI_IO_DELTA_TIME offset"); } }
namespace { namespace check_IM_GUI_IO_MOUSE_DOWN { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, MouseDown)==304, "Check IM_GUI_IO_MOUSE_DOWN offset"); } }
namespace { namespace check_IM_GUI_IO_MOUSE_POS { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, MousePos)==296, "Check IM_GUI_IO_MOUSE_POS offset"); } }
namespace { namespace check_IM_GUI_IO_MOUSE_WHEEL { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, MouseWheel)==312, "Check IM_GUI_IO_MOUSE_WHEEL offset"); } }
namespace { namespace check_WINDOW_POINTER_BUTTONS { using lc_type=WindowPointer; static_assert(__builtin_offsetof(lc_type, buttons)==8, "Check WINDOW_POINTER_BUTTONS offset"); } }
namespace { namespace check_WINDOW_POINTER_AVAILABLE { using lc_type=WindowPointer; static_assert(__builtin_offsetof(lc_type, available)==12, "Check WINDOW_POINTER_AVAILABLE offset"); } }
namespace { namespace check_WINDOW_POINTER_X { using lc_type=WindowPointer; static_assert(__builtin_offsetof(lc_type, x)==0, "Check WINDOW_POINTER_X offset"); } }
namespace { namespace check_WINDOW_POINTER_Y { using lc_type=WindowPointer; static_assert(__builtin_offsetof(lc_type, y)==4, "Check WINDOW_POINTER_Y offset"); } }
static_assert(sizeof(bool[512])==512,"array extent");
static_assert(sizeof(float[20])==80,"array extent");

static_assert(sizeof(ImVec2) == 8 && std::is_trivially_copyable<ImVec2>::value, "Rust value assignment");
