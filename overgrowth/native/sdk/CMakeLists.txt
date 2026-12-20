# SPDX-License-Identifier: Apache-2.0
# Build just the dependencies of Lichenthrope. Do not configure, compile or
# import a C++ engine, simulation, Bullet library or original game executable.
cmake_minimum_required(VERSION 3.18)
project(LichenthropeSDK LANGUAGES C CXX)
if(NOT CMAKE_SYSTEM_NAME STREQUAL "Linux" OR NOT CMAKE_SIZEOF_VOID_P EQUAL 8
   OR NOT CMAKE_SYSTEM_PROCESSOR MATCHES "^(x86_64|amd64|AMD64)$")
    message(FATAL_ERROR "This storage ABI requires Linux x86_64")
endif()
if(NOT CMAKE_GENERATOR STREQUAL "Unix Makefiles")
    message(FATAL_ERROR "Use the Unix Makefiles generator")
endif()
set(OVERDONE_SOURCE "" CACHE PATH "Overdone header and library checkout")
set(NRD_SDK "" CACHE PATH "Optional NRD 4.18 SDK with embedded SPIR-V")
set(OVERGROWTH_SHADER_RUNTIME_DIR "" CACHE PATH "Optional local glslang runtime")
set(P "${OVERDONE_SOURCE}/Projects")
set(L "${OVERDONE_SOURCE}/Libraries")
set(S "${OVERDONE_SOURCE}/Source")
list(APPEND CMAKE_MODULE_PATH "${P}/cmake")
# Overdone still ships pre-3.5 externals. Keep their policies local.
set(CMAKE_POLICY_VERSION_MINIMUM 3.5)
set(CMAKE_POSITION_INDEPENDENT_CODE ON)
set(CMAKE_CXX_STANDARD 14)
set(CMAKE_CXX_EXTENSIONS OFF)
set(CMAKE_CXX_FLAGS "${CMAKE_CXX_FLAGS} -fno-strict-aliasing -ffp-contract=off")
set(CMAKE_C_FLAGS "${CMAKE_C_FLAGS} -ffp-contract=off")
set(BUILD_SHARED_LIBS OFF CACHE BOOL "" FORCE)
add_compile_definitions(_LARGEFILE64_SOURCE=1)
find_package(PkgConfig REQUIRED)
pkg_check_modules(PLATFORM REQUIRED IMPORTED_TARGET gtk+-2.0 sdl2 SDL2_net openal vorbisfile vorbis ogg gl)
include(OvergrowthGameNetworkingSockets)
overgrowth_configure_gns()
add_subdirectory("${L}/crunch-r319" crnlib EXCLUDE_FROM_ALL)
add_subdirectory("${L}/glad" glad EXCLUDE_FROM_ALL)
set(ZSTD_BUILD_PROGRAMS OFF CACHE BOOL "" FORCE)
set(ZSTD_BUILD_STATIC ON CACHE BOOL "" FORCE)
set(ZSTD_BUILD_SHARED OFF CACHE BOOL "" FORCE)
add_subdirectory("${L}/zstd-1.5.0/build/cmake" zstd EXCLUDE_FROM_ALL)
add_subdirectory("${L}/freetype-2.12.1" freetype EXCLUDE_FROM_ALL)
set(AS "${P}/angelscript_2_32_0_sdk")
option(LICH_REFERENCE_SCRIPTS "Build the upstream interpreter for differential tests" OFF)
if(LICH_REFERENCE_SCRIPTS)
    if(NOT EXISTS "${AS}/angelscript/source/as_compiler.cpp")
        message(FATAL_ERROR "Reference scripts require a full checkout or a snapshot made with --reference-scripts")
    endif()
    add_subdirectory("${AS}/angelscript/projects/cmake" angelscript EXCLUDE_FROM_ALL)
endif()
set(I "${L}/imgui-1.85")
add_library(imgui STATIC "${I}/imgui.cpp" "${I}/imgui_demo.cpp" "${I}/imgui_draw.cpp"
    "${I}/imgui_widgets.cpp" "${I}/imgui_tables.cpp" "${I}/imgui_color_picker.cpp"
    "${I}/implot.cpp" "${I}/implot_items.cpp" "${I}/misc/freetype/imgui_freetype.cpp")
target_include_directories(imgui PUBLIC "${I}" "${I}/misc/freetype")
target_compile_definitions(imgui PUBLIC IMGUI_ENABLE_FREETYPE)
target_link_libraries(imgui PUBLIC freetype)
set(XML "${L}/tinyxml")
set(nav "${L}/recastnavigation")

# The probe checks the same headers and transitive SDK flags used by the
# bindings. It never links to game code. Cargo reads the final linker order.
file(STRINGS "${OVERDONE_SOURCE}/VERSION" OVERGROWTH_FORK_VERSION LIMIT_COUNT 1)
set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS "${OVERDONE_SOURCE}/VERSION")
set(OVERGROWTH_SOURCE_REVISION "Lichenthrope")
configure_file("${S}/Version/overgrowth_version.h.in" generated/overgrowth_version.h @ONLY)
add_executable(LichSdk check.cpp check.c)
target_include_directories(LichSdk PRIVATE "${nav}/Recast/Include" "${nav}/Detour/Include" "${nav}/DetourCrowd/Include"
    "${nav}/DetourTileCache/Include" "${S}" "${L}" "${L}/Vulkan-Headers-1.4.350/include"
    "${L}/volk-1.4.350" "${L}/vma-3.3.0/include" "${L}/SPIRV-Reflect-1.4.350"
    "${L}/glslang-1.4.350/include" "${L}/ovr_sdk_win_1.12.0_public/OculusSDK/LibOVR/Include"
    "${L}/openvr-master/headers" "${L}/glm-0.9.4.2" "${P}/bullet3-2.89/src"
    "${AS}/angelscript/include" "${AS}" "${L}/stb" "${XML}" "${L}/nvapi"
    "${L}/tclap/include" "${L}/tut-framework/include" "${L}/zstd-1.5.0/lib"
    "${L}/binn-3.0/src" "${L}/freetype-2.12.1/include"
    "${L}/GameNetworkingSockets-1.4.0/include/steam" "${P}/LinuxInclude"
    "${L}/Linux/include" "${L}/Linux/include/AL" "${CMAKE_CURRENT_BINARY_DIR}/generated")
target_compile_definitions(LichSdk PRIVATE TIXML_USE_STL BT_THREADSAFE=1 HAVE_MIXCFG_H LINUX LOG_LEVEL=4
    NTELEMETRY OPEN_WIN32_CONSOLE=1 POSIX UNIT_TESTS USE_GNS_NETWORK_FRAMEWORK VK_NO_PROTOTYPES)
target_link_options(LichSdk PRIVATE -rdynamic)
target_link_libraries(LichSdk PRIVATE glad imgui
    crnlib freetype libzstd_static
    PkgConfig::PLATFORM pthread bz2 png jpeg z dl Overgrowth::GameNetworkingSockets)
target_include_directories(LichSdk SYSTEM PRIVATE "${L}/crunch-r319/crnlib" "${L}/crunch-r319/inc")
