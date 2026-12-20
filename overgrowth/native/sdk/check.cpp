// SPDX-License-Identifier: Apache-2.0
#include <angelscript.h>
#include <steamnetworkingsockets.h>
#include <imgui.h>
#include <tinyxml.h>
#include <DetourNavMesh.h>
#include <overgrowth_version.h>
#include <cstring>
extern "C" unsigned sdk_zstd_version();
int main() {
    if (!sdk_zstd_version() || std::strcmp(ImGui::GetVersion(), IMGUI_VERSION) != 0)
        return 1;
    static_assert(ANGELSCRIPT_VERSION == 23200 && sizeof(asPWORD) == 8,
                  "Lichenthrope requires the 64-bit AngelScript 2.32 headers");
    return 0;
}
