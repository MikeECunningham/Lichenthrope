// Same caller for the CMake objects and the direct Rust exports.
#include <Graphics/ColorWheel.h>
#include <Graphics/atlasnodetree.h>
#include <Graphics/bytecolor.h>
#include <Graphics/glstate.h>
#include <Graphics/render_backend.h>
#include <Images/texture_data.h>
#include <Logging/logdata.h>

#include <cstdlib>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <random>

// This overload has no declaration in ColorWheel.h, but is externally visible.
vec3 HSVtoRGB(const vec3&);

// The image loader and logging system are not under test here.
static unsigned texture_width;
unsigned TextureData::GetWidth() const {
    return texture_width;
}
LogSystem::LogData::LogData(LogType, const char*, const char*, int) {
}
LogSystem::LogData::~LogData() {
}
LogSystem::LogData& operator<<(const LogSystem::LogData& d, StandardEndLine) {
    return const_cast<LogSystem::LogData&>(d);
}
LogSystem::LogData& operator<<(const LogSystem::LogData& d, const char*) {
    return const_cast<LogSystem::LogData&>(d);
}

static void require(bool condition) {
    if (!condition)
        std::abort();
}

template <class T> static void emit(const T& value) {
    require(fwrite(&value, 1, sizeof(value), stdout) == sizeof(value));
}

using Node = AtlasNodeTree::AtlasNode;
using Ref = AtlasNodeTree::AtlasNodeRef;
static_assert(sizeof(Node) == 88 && sizeof(Ref) == 16 && sizeof(AtlasNodeTree) == 24, "Atlas ABI");
static_assert(sizeof(ByteColor) == 3 && sizeof(GLState) == 20, "Colour and GL state ABI");

static void dump_node(Node& n) {
    emit(n.id);
    emit(n.pos.entries);
    emit(n.dim.entries);
    emit(n.uv_start.entries);
    emit(n.uv_end.entries);
    emit(n.IsUsed());
}

static void atlas(std::minstd_rand& rng) {
    Ref missing;
    require(!missing.valid());
    Node root;
    dump_node(root);
    Node children[20];
    root = Node(ivec2(8, 16), ivec2(64), ivec2(512), children, 20, nullptr, &root);
    children[5].SinkAllocation();
    children[5].LiftSubAllocation();
    dump_node(root);
    for (auto& node : children)
        dump_node(node);

    for (int size : {32, 64, 128, 256, 512, 1024, 2048, 4096, 8192}) {
        AtlasNodeTree tree(ivec2(size), 32);
        Node* data = tree.GetNodeRoot();
        const int count = tree.GetNodeCount();
        emit(count);
        for (int j = 0; j < count; ++j) {
            require(data[j].id == data[0].id + j);
            dump_node(data[j]);
        }
        // Vary exact and rectangular requests. Exercise full and partially
        // occupied trees, individual releases, duplicate releases and clear.
        std::vector<Ref> occupied;
        for (int i = 0; i < 1536; i++) {
            if (i % 257 == 0) {
                tree.Clear();
                occupied.clear();
            }
            if (i % 5 == 0 && !occupied.empty()) {
                const size_t index = rng() % occupied.size();
                tree.FreeNode(occupied[index]);
                if (i % 15 == 0)
                    tree.FreeNode(occupied[index]);
                occupied.erase(occupied.begin() + index);
            }
            int width = 32 << (rng() % 6);
            int height = 32 << (rng() % 6);
            if (i % 2 == 0)
                height = width;
            if (i % 3 == 0)
                width -= rng() % 31;
            if (i % 7 == 0)
                height -= rng() % 31;
            Ref slot = tree.RetrieveNode(ivec2(width, height));
            emit(slot.treeid);
            emit(slot.valid());
            if (slot.valid()) {
                require(slot.node->IsUsed());
                require(slot.node >= data && slot.node < data + count);
                require(slot.node->dim[0] >= width && slot.node->dim[1] >= height);
                Ref copy(slot.treeid, slot.node);
                occupied.push_back(copy);
                const int index = int(slot.node - data);
                emit(index);
                dump_node(*slot.node);
            }
        }
        tree.Clear();
        Ref whole = tree.RetrieveNode(ivec2(size));
        require(whole.node == data);
        require(!tree.RetrieveNode(ivec2(1)).valid());
        tree.FreeNode(whole);
        require(tree.RetrieveNode(ivec2(size)).node == data);
    }
}

static void colours(std::minstd_rand& rng) {
    require(!UseVulkan());
    g_render_backend = RenderBackend::kVulkan;
    emit(UseVulkan());
    for (unsigned i = 0; i < 4096; i++)
        emit(VkStub::NewId());
    g_render_backend = RenderBackend::kGL;
    emit(UseVulkan());
    GLState state;
    emit(state);
    TextureData data;
    ByteColor zero;
    emit(zero);
    for (unsigned i = 0; i < 65536; i++) {
        const uint32_t x = rng(), y = rng();
        ByteColor a(x, x >> 8, x >> 16), b;
        b.Set(y, y >> 8, y >> 16);
        if (i % 127 == 0)
            a.Set(i, i, i);
        if (i % 128 == 0)
            b.Set(0, 0, 0);
        ByteColor copy;
        require(&(copy = a) == &copy);
        copy = copy;
        emit(copy);
        emit(distance_squared(copy, b));
        emit(hue_saturation_distance_squared(a, b));
        texture_width = 1u << (i % 15);
        emit(WeightIndex(data, i % 1024 - 12, i % 131 - 34));
        vec3 rgb(a.color[0] / 255.f, a.color[1] / 255.f, a.color[2] / 255.f);
        vec3 hsv = RGBtoHSV(rgb);
        emit(hsv.entries);
        emit(HSVtoRGB(hsv).entries);
        const float degrees = static_cast<int>(i % 2161) - 1080.f + float(y % 16) / 16;
        emit(HSVtoRGB(degrees, hsv[1], hsv[2]).entries);
        vec4 rgba(rgb, 0.75f);
        emit(GetComplementRGB(rgba).entries);
        emit(RotateHueRGB(rgba, degrees).entries);
        float h, s, v;
        RGBtoHSV(rgba, h, s, v);
        RotateHueHSV(h, degrees);
        GetComplementHSV(h, s, v);
        emit(h);
        emit(s);
        emit(v);
        RGBtoHSV(rgba, rgba[0], rgba[1], rgba[2]);
        emit(rgba.entries);
    }
}
int main() {
    std::minstd_rand rng(11781);
    atlas(rng);
    colours(rng);
}
