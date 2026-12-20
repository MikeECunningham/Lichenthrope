// Both interfaces must produce the same clipped images and quad UVs.
// Each library has its own fonts, antialiasing and triangle tessellation.
#include <set>
#include <tuple>
#include <imgui.h>
#include <imgui_internal.h>
#include <cassert>
#include <cstdio>
#include <cstring>
#include <vector>

using Corner = std::tuple<float,float,float,float,unsigned>;
static std::set<Corner> submitted;
static void sample(float x, float y, float u, float v, unsigned color) {
    submitted.emplace(x,y,u,v,color);
}
extern "C" void rust_commands(ImTextureID, const char*, ImVec2*, int, ImVec2*, decltype(&sample));

static ImVec2 commands(ImDrawList& list, ImFont* font, ImTextureID texture, const char* text, ImVec2* p, int count) {
    ImVec2 size = font->CalcTextSizeA(16.f, 320.f, 57.f, text);
    list.PushClipRect(p[0], p[2], true);
    list.AddRectFilled(p[0], p[2], 0xff336699);
    list.AddRectFilled(p[1], p[3], 0xffac5500, 2.25f);
    list.AddText(p[0], ~0u, text);
    list.AddText(font, 16.f, p[2], ~0u, text, nullptr, 57.f);
    list.AddText(font, 12.f, p[3], 0xff11ee22, text);
    list.AddLine(p[2], p[0], ~0u);
    list.AddImage(texture, p[0], p[2], p[4], p[6]);
    list.AddImageQuad(texture, p[0], p[1], p[2], p[3], p[4], p[5], p[6], p[7]);
    list.PathLineTo(p[0]);
    list.PathClear();
    for (int i = 0; i < 4; ++i) list.PathLineTo(p[i]);
    list.PathFillConvex(0xff113355);
    for (int i = 4; i < count; ++i) {
        list.PathLineToMergeDuplicate(p[i]);
        list.PathLineToMergeDuplicate(p[i]);
    }
    list.PathStroke(0xffbbccdd, 1, 1.5f);
    return size;
}

int main() {
    ImGui::CreateContext();
    ImGuiIO& io = ImGui::GetIO();
    io.IniFilename = io.LogFilename = nullptr;
    io.DisplaySize = ImVec2(1240, 720);
    unsigned char* pixels;
    int width, height;
    ImFont* font = io.Fonts->AddFontDefault();
    io.Fonts->GetTexDataAsRGBA32(&pixels, &width, &height);
    assert(font && pixels && width && height);
    io.Fonts->SetTexID(pixels);
    ImGui::NewFrame();
    ImGui::Begin("Draw");
    size_t vertices = 0, indices = 0;
    const char* text = "Overdone score 20";
    for (int n : {10,12,13,24,65,302,2048}) {
        ImDrawList native(ImGui::GetDrawListSharedData());
        {
            auto* list=&native;
            list->_ResetForNewFrame();
            list->PushTextureID(pixels);
            list->PushClipRectFullScreen();
        }
        std::vector<ImVec2> p{{5.f,5.f}, {230.f,6.f}, {241.f,176.f}, {9.f,171.f},
                             {0.f,0.f},{1.f,0.f},{1.f,1.f},{0.f,1.f},{0.f,0.f},{-0.f,0.f}};
        for (int i=10; i<n; ++i) p.emplace_back(float(i % 147), float(i * i % 255));
        ImVec2 size = commands(native, font, &p, text, p.data(), n), size2;
        submitted.clear();
        rust_commands(&p, text, p.data(), n, &size2, sample);
        assert(size.x>0 && size.y>0 && size2.x>0 && size2.y>0);
        std::set<Corner> expected;
        size_t textured=0;
        for (const auto& cmd : native.CmdBuffer) {
            if (cmd.TextureId != &p) continue;
            assert(cmd.ClipRect.x==5 && cmd.ClipRect.y==5 && cmd.ClipRect.z==241 && cmd.ClipRect.w==176);
            for(unsigned j=0; j<cmd.ElemCount; ++j) {
                auto& v=native.VtxBuffer[cmd.VtxOffset+native.IdxBuffer[cmd.IdxOffset+j]];
                expected.emplace(v.pos.x,v.pos.y,v.uv.x,v.uv.y,v.col);
                ++textured;
            }
        }
        assert(textured==12 && expected==submitted);
        vertices += expected.size();
        indices += textured;
        native.PopClipRect();
    }
    ImGui::End();
    ImGui::EndFrame();
    ImGui::DestroyContext();
    std::printf("%zu clipped image corners and %zu indices checked across seven paths and two UI backends\n",
                vertices,indices);
}
