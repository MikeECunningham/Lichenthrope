// Modified for compile-time storage checks. No code is linked.
//-----------------------------------------------------------------------------
//           Name: nv_image_dds.h
//      Developer: Wolfire Games LLC
//    Description: This is a file from an Nvidia image library, with some
//                 modification made by Wolfire.
//        License: Read below
//-----------------------------------------------------------------------------
//
// nvImageDDS.cpp - Image support class
//
// The nvImage class implements an interface for a multipurpose image
// object. This class is useful for loading and formating images
// for use as textures. The class supports dds, png, and hdr formats.
//
// This file implements the DDS specific functionality.
//
// Author: Evan Hart
// Email: sdkfeedback@nvidia.com
//
// Copyright (c) NVIDIA Corporation. All rights reserved.
////////////////////////////////////////////////////////////////////////////////

#include <Images/nv_image.h>
#include <Compat/fileio.h>
#include <Internal/integer.h>

#include <cstdio>
#include <cstring>

using std::vector;

namespace nv2 {

//
//  Structure defines and constants from nvdds
//
//////////////////////////////////////////////////////////////////////

// surface description flags
const uint32_t DDSF_CAPS = 0x00000001l;
const uint32_t DDSF_HEIGHT = 0x00000002l;
const uint32_t DDSF_WIDTH = 0x00000004l;
const uint32_t DDSF_PITCH = 0x00000008l;
const uint32_t DDSF_PIXELFORMAT = 0x00001000l;
const uint32_t DDSF_MIPMAPCOUNT = 0x00020000l;
const uint32_t DDSF_LINEARSIZE = 0x00080000l;
const uint32_t DDSF_DEPTH = 0x00800000l;

// pixel format flags
const uint32_t DDSF_ALPHAPIXELS = 0x00000001l;
const uint32_t DDSF_FOURCC = 0x00000004l;
const uint32_t DDSF_RGB = 0x00000040l;
const uint32_t DDSF_RGBA = 0x00000041l;

// dwCaps1 flags
const uint32_t DDSF_COMPLEX = 0x00000008l;
const uint32_t DDSF_TEXTURE = 0x00001000l;
const uint32_t DDSF_MIPMAP = 0x00400000l;

// dwCaps2 flags
const uint32_t DDSF_CUBEMAP = 0x00000200l;
const uint32_t DDSF_CUBEMAP_POSITIVEX = 0x00000400l;
const uint32_t DDSF_CUBEMAP_NEGATIVEX = 0x00000800l;
const uint32_t DDSF_CUBEMAP_POSITIVEY = 0x00001000l;
const uint32_t DDSF_CUBEMAP_NEGATIVEY = 0x00002000l;
const uint32_t DDSF_CUBEMAP_POSITIVEZ = 0x00004000l;
const uint32_t DDSF_CUBEMAP_NEGATIVEZ = 0x00008000l;
const uint32_t DDSF_CUBEMAP_ALL_FACES = 0x0000FC00l;
const uint32_t DDSF_VOLUME = 0x00200000l;

// compressed texture types
const uint32_t FOURCC_UNKNOWN = 0;

#ifndef MAKEFOURCC
#define MAKEFOURCC(c0, c1, c2, c3)           \
    ((uint32_t)(unsigned char)(c0) |         \
     ((uint32_t)(unsigned char)(c1) << 8) |  \
     ((uint32_t)(unsigned char)(c2) << 16) | \
     ((uint32_t)(unsigned char)(c3) << 24))
#endif

const uint32_t FOURCC_R8G8B8 = 20;
const uint32_t FOURCC_A8R8G8B8 = 21;
const uint32_t FOURCC_X8R8G8B8 = 22;
const uint32_t FOURCC_R5G6B5 = 23;
const uint32_t FOURCC_X1R5G5B5 = 24;
const uint32_t FOURCC_A1R5G5B5 = 25;
const uint32_t FOURCC_A4R4G4B4 = 26;
const uint32_t FOURCC_R3G3B2 = 27;
const uint32_t FOURCC_A8 = 28;
const uint32_t FOURCC_A8R3G3B2 = 29;
const uint32_t FOURCC_X4R4G4B4 = 30;
const uint32_t FOURCC_A2B10G10R10 = 31;
const uint32_t FOURCC_A8B8G8R8 = 32;
const uint32_t FOURCC_X8B8G8R8 = 33;
const uint32_t FOURCC_G16R16 = 34;
const uint32_t FOURCC_A2R10G10B10 = 35;
const uint32_t FOURCC_A16B16G16R16 = 36;

const uint32_t FOURCC_L8 = 50;
const uint32_t FOURCC_A8L8 = 51;
const uint32_t FOURCC_A4L4 = 52;
const uint32_t FOURCC_DXT1 = 0x31545844l;  //(MAKEFOURCC('D','X','T','1'))
const uint32_t FOURCC_DXT2 = 0x32545844l;  //(MAKEFOURCC('D','X','T','1'))
const uint32_t FOURCC_DXT3 = 0x33545844l;  //(MAKEFOURCC('D','X','T','3'))
const uint32_t FOURCC_DXT4 = 0x34545844l;  //(MAKEFOURCC('D','X','T','3'))
const uint32_t FOURCC_DXT5 = 0x35545844l;  //(MAKEFOURCC('D','X','T','5'))
const uint32_t FOURCC_ATI1 = MAKEFOURCC('A', 'T', 'I', '1');
const uint32_t FOURCC_ATI2 = MAKEFOURCC('A', 'T', 'I', '2');

const uint32_t FOURCC_D16_LOCKABLE = 70;
const uint32_t FOURCC_D32 = 71;
const uint32_t FOURCC_D24X8 = 77;
const uint32_t FOURCC_D16 = 80;

const uint32_t FOURCC_D32F_LOCKABLE = 82;

const uint32_t FOURCC_L16 = 81;

// Floating point surface formats

// s10e5 formats (16-bits per channel)
const uint32_t FOURCC_R16F = 111;
const uint32_t FOURCC_G16R16F = 112;
const uint32_t FOURCC_A16B16G16R16F = 113;

// IEEE s23e8 formats (32-bits per channel)
const uint32_t FOURCC_R32F = 114;
const uint32_t FOURCC_G32R32F = 115;
const uint32_t FOURCC_A32B32G32R32F = 116;

struct DXTColBlock {
    GLushort col0;
    GLushort col1;

    GLubyte row[4];
};

struct DXT3AlphaBlock {
    GLushort row[4];
};

struct DXT5AlphaBlock {
    GLubyte alpha0;
    GLubyte alpha1;

    GLubyte row[6];
};

struct DDS_PIXELFORMAT {
    uint32_t dwSize;
    uint32_t dwFlags;
    uint32_t dwFourCC;
    uint32_t dwRGBBitCount;
    uint32_t dwRBitMask;
    uint32_t dwGBitMask;
    uint32_t dwBBitMask;
    uint32_t dwABitMask;
};

struct DDS_HEADER {
    uint32_t dwSize;
    uint32_t dwFlags;
    uint32_t dwHeight;
    uint32_t dwWidth;
    uint32_t dwPitchOrLinearSize;
    uint32_t dwDepth;
    uint32_t dwMipMapCount;
    uint32_t dwReserved1[11];
    DDS_PIXELFORMAT ddspf;
    uint32_t dwCaps1;
    uint32_t dwCaps2;
    uint32_t dwReserved2[3];
};
} // namespace nv2
