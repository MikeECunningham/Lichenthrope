// ABI storage, native library calls and class dispatch for Images/nv_image.
// Game logic lives in ../src/images/nv_image.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: nv_image.cpp
//      Developer: Wolfire Games LLC
//    Description: This is a file from an Nvidia image library, with some
//                 modification made by Wolfire.
//        License: Read below
//-----------------------------------------------------------------------------
//
// nvImage.cpp - Image support class
//
// The nvImage class implements an interface for a multipurpose image
// object. This class is useful for loading and formating images
// for use as textures. The class supports dds, png, and hdr formats.
//
// This file implements the format independent interface.
//
// Author: Evan Hart
// Email: sdkfeedback@nvidia.com
//
// Copyright (c) NVIDIA Corporation. All rights reserved.
////////////////////////////////////////////////////////////////////////////////
#include "nv_image.h"

#include <Utility/assert.h>

#include <cstring>
#include <algorithm>

using std::max;
using std::vector;

#ifdef WIN32
#define strcasecmp _stricmp
#endif

namespace nv2 {

static_assert(sizeof(Image)==72 && alignof(Image)==8);

//
//
////////////////////////////////////////////////////////////

//
//
////////////////////////////////////////////////////////////

//
//
////////////////////////////////////////////////////////////


//
//
////////////////////////////////////////////////////////////


//
//
////////////////////////////////////////////////////////////


//
//
////////////////////////////////////////////////////////////


//
//
////////////////////////////////////////////////////////////


//
//
////////////////////////////////////////////////////////////


//
//
////////////////////////////////////////////////////////////


//
//
////////////////////////////////////////////////////////////


//
//
////////////////////////////////////////////////////////////


}  // namespace nv2

namespace { namespace check_IMAGE_WIDTH { using lc_type=nv2::Image; static_assert(__builtin_offsetof(lc_type, _width)==8, "Check IMAGE_WIDTH offset"); } }
namespace { namespace check_IMAGE_HEIGHT { using lc_type=nv2::Image; static_assert(__builtin_offsetof(lc_type, _height)==12, "Check IMAGE_HEIGHT offset"); } }
namespace { namespace check_IMAGE_DEPTH { using lc_type=nv2::Image; static_assert(__builtin_offsetof(lc_type, _depth)==16, "Check IMAGE_DEPTH offset"); } }
namespace { namespace check_IMAGE_LEVEL_COUNT { using lc_type=nv2::Image; static_assert(__builtin_offsetof(lc_type, _levelCount)==20, "Check IMAGE_LEVEL_COUNT offset"); } }
namespace { namespace check_IMAGE_FACES { using lc_type=nv2::Image; static_assert(__builtin_offsetof(lc_type, _faces)==24, "Check IMAGE_FACES offset"); } }
namespace { namespace check_IMAGE_FORMAT { using lc_type=nv2::Image; static_assert(__builtin_offsetof(lc_type, _format)==28, "Check IMAGE_FORMAT offset"); } }
namespace { namespace check_IMAGE_INTERNAL_FORMAT { using lc_type=nv2::Image; static_assert(__builtin_offsetof(lc_type, _internalFormat)==32, "Check IMAGE_INTERNAL_FORMAT offset"); } }
namespace { namespace check_IMAGE_TYPE { using lc_type=nv2::Image; static_assert(__builtin_offsetof(lc_type, _type)==36, "Check IMAGE_TYPE offset"); } }
namespace { namespace check_IMAGE_ELEMENT_SIZE { using lc_type=nv2::Image; static_assert(__builtin_offsetof(lc_type, _elementSize)==40, "Check IMAGE_ELEMENT_SIZE offset"); } }
namespace { namespace check_IMAGE_DATA { using lc_type=nv2::Image; static_assert(__builtin_offsetof(lc_type, _data)==48, "Check IMAGE_DATA offset"); } }
namespace { namespace check_FORMAT_INFO_EXTENSION { using lc_type=nv2::Image::FormatInfo; static_assert(__builtin_offsetof(lc_type, extension)==0, "Check FORMAT_INFO_EXTENSION offset"); } }
namespace { namespace check_FORMAT_INFO_READER { using lc_type=nv2::Image::FormatInfo; static_assert(__builtin_offsetof(lc_type, reader)==8, "Check FORMAT_INFO_READER offset"); } }
namespace { namespace check_FORMAT_INFO_WRITER { using lc_type=nv2::Image::FormatInfo; static_assert(__builtin_offsetof(lc_type, writer)==16, "Check FORMAT_INFO_WRITER offset"); } }

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<unsigned char *>>(), "vector element requires destruction or custom allocation");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(unsigned char *) == 8, "Element size for unsigned char *");

static_assert(sizeof(unsigned char) == 1 && std::is_trivially_destructible<unsigned char>::value, "Rust allocation layout");
