"""Compare the Rust texture transfer paths to the reference C++ converter.

Run manually from the workspace with an Overdone checkout available. The
normal build and the exported client do not need C++ or graphics headers.
"""
import os
from pathlib import Path
import shlex
import subprocess
import tempfile


ROOT = Path(__file__).resolve().parents[2]
SOURCE = Path(os.environ.get("OVERDONE_SOURCE", ROOT.parent / "overgrowth-online"))
CODEC = SOURCE / "Source/Graphics/Vulkan"
VULKAN = next((SOURCE / "Libraries").glob("Vulkan-Headers-*/include"))


def main():
    with tempfile.TemporaryDirectory(prefix="pixel-check-") as folder:
        work = Path(folder)
        # Leave the conversion code unchanged. Replace the native app's
        # device query and diagnostic stream with a standalone test setup.
        header = (CODEC / "vk_formats.h").read_text()
        body = (CODEC / "vk_formats.cpp").read_text()
        code = """
#include <GL/glcorearb.h>
#include <GL/glext.h>
#include <vulkan/vulkan_core.h>
#include <fstream>
#include <iostream>
#include <vector>
#define LOGE std::cerr
"""
        code += header[header.index("namespace VkFormats"):]
        code += body[body.index("#include <algorithm>"):body.index("bool DepthUsable(")]
        code += "\nbool DepthUsable(VkFormat) { return false; }\n"
        code += body[body.index("uint16_t FloatToHalf("):]
        code += r"""
int main(int argc, char** argv) {
    using namespace VkFormats;
    std::ofstream out(argv[1], std::ios::binary);
    uint32_t x = 0x72ab141c;
    for (uint32_t id : {GL_RGBA8, GL_RGB8, GL_SRGB8, GL_SRGB8_ALPHA8,
            GL_R8, GL_RG8, GL_RGBA16, GL_RGBA16F, GL_RGB16F, GL_RG16F,
            GL_R16F, GL_RGBA32F, GL_RGB32F, GL_RG32F, GL_R32F,
            GL_DEPTH_COMPONENT16, GL_DEPTH_COMPONENT24, GL_DEPTH_COMPONENT32F,
            GL_R32UI, GL_RG32UI, GL_RGBA32UI}) {
        auto info = ForGL(id);
        for (uint32_t gl : {GL_RED, GL_DEPTH_COMPONENT, GL_RG, GL_RGB, GL_BGR,
             GL_RGBA, GL_BGRA, GL_RED_INTEGER, GL_RG_INTEGER, GL_RGBA_INTEGER}) {
            const bool integer = gl == GL_RED_INTEGER || gl == GL_RG_INTEGER || gl == GL_RGBA_INTEGER;
            if (integer != (info.kind == kColorUint)) continue;
            for (uint32_t ty : {GL_BYTE, GL_UNSIGNED_BYTE, GL_SHORT, GL_UNSIGNED_SHORT,
                    GL_INT, GL_UNSIGNED_INT, GL_HALF_FLOAT, GL_FLOAT,
                    GL_UNSIGNED_INT_8_8_8_8, GL_UNSIGNED_INT_8_8_8_8_REV}) {
                for (uint32_t w : {1, 3, 8, 21}) {
                    const uint32_t h=3, d=2;
                    const uint32_t n=ClientSize(gl,ty,w,h,d), bytes=Size(info,w,h,d);
                    std::vector<uint8_t> src(n), device(bytes), result(n+13, 0x7a);
                    for (auto& value : src) {
                        x = x*1664525u+1013904223u;
                        value = x >> 24;
                    }
                    if (!Convert(info,gl,ty,src.data(),w,h,d,device.data())) return 2;
                    if (!ConvertBack(info,device.data(),w,h,d,gl,ty,result.data(),result.size())) return 3;
                    uint32_t fields[] = {id,gl,ty,w,h,d,n,bytes,uint32_t(result.size())};
                    out.write((const char*)fields,sizeof fields);
                    for (auto* v : {&src,&device,&result}) out.write((const char*)v->data(),v->size());
                }
            }
        }
    }
    return out.good() ? 0 : 1;
}
"""
        exe = work / "reference"
        fixture = work / "transfers.bin"
        cxx = shlex.split(os.environ.get("CXX", "c++"))
        subprocess.run([*cxx, "-x", "c++", "-std=c++17", "-O2", "-I", VULKAN,
                        "-o", exe, "-"], text=True, input=code, check=True)
        subprocess.run([exe, fixture], check=True)
        subprocess.run(["cargo", "test", "--offline", "--locked", "--release",
                        "-p", "lichenthrope-game", "--lib", "reference_pixel_transfers",
                        "--", "--nocapture"], cwd=ROOT, check=True,
                       env=dict(os.environ, LICH_PIXEL_REFERENCE=str(fixture)))


if __name__ == "__main__":
    main()
