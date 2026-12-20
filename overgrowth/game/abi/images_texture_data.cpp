// ABI storage, native library calls and class dispatch for Images/texture_data.
// Game logic lives in ../src/images/texture_data.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: texture_data.cpp
//      Developer: Wolfire Games LLC
//         Author: Phillip Isola
//    Description: Generic storage texture image data.
//                 Reading and writing from/to various image formats.
//        License: Read below
//-----------------------------------------------------------------------------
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
#include "texture_data.h"

#include <Images/stbimage_wrapper.h>
#include <Images/image_export.hpp>

#include <Internal/common.h>
#include <Internal/datemodified.h>
#include <Internal/error.h>
#include <Internal/filesystem.h>
#include <Internal/profiler.h>

#include <Compat/fileio.h>
#include <Memory/allocation.h>
#include <Logging/logdata.h>
#include <Utility/assert.h>

#include <cstdlib>
#include <cstring>
#include <cmath>

using std::endl;
using std::min;
using std::string;
// TODO: avoid "using namespace" if possible
using namespace crnlib;

// TODO: this could be used elsewhere
// From http://graphics.stanford.edu/~seander/bithacks.html#DetermineIfPowerOf2


namespace { namespace check_TEXTURE_DATA_IS_CUBE { using lc_type=TextureData; static_assert(__builtin_offsetof(lc_type, is_cube)==33, "Check TEXTURE_DATA_IS_CUBE offset"); } }
namespace { namespace check_TEXTURE_DATA_IS_PACKED { using lc_type=TextureData; static_assert(__builtin_offsetof(lc_type, is_packed)==34, "Check TEXTURE_DATA_IS_PACKED offset"); } }
namespace { namespace check_TEXTURE_DATA_MIP_LEVELS { using lc_type=TextureData; static_assert(__builtin_offsetof(lc_type, mip_levels)==124, "Check TEXTURE_DATA_MIP_LEVELS offset"); } }
namespace { namespace check_TEXTURE_DATA_WIDTH { using lc_type=TextureData; static_assert(__builtin_offsetof(lc_type, width)==36, "Check TEXTURE_DATA_WIDTH offset"); } }
namespace { namespace check_TEXTURE_DATA_HEIGHT { using lc_type=TextureData; static_assert(__builtin_offsetof(lc_type, height)==40, "Check TEXTURE_DATA_HEIGHT offset"); } }
namespace { namespace check_TEXTURE_DATA_MIP_WIDTHS { using lc_type=TextureData; static_assert(__builtin_offsetof(lc_type, mip_widths)==48, "Check TEXTURE_DATA_MIP_WIDTHS offset"); } }
namespace { namespace check_TEXTURE_DATA_MIP_HEIGHTS { using lc_type=TextureData; static_assert(__builtin_offsetof(lc_type, mip_heights)==72, "Check TEXTURE_DATA_MIP_HEIGHTS offset"); } }
namespace { namespace check_TEXTURE_DATA_NUM_FACES { using lc_type=TextureData; static_assert(__builtin_offsetof(lc_type, num_faces)==120, "Check TEXTURE_DATA_NUM_FACES offset"); } }
namespace { namespace check_TEXTURE_DATA_GL_BASE_FORMAT { using lc_type=TextureData; static_assert(__builtin_offsetof(lc_type, gl_base_format)==128, "Check TEXTURE_DATA_GL_BASE_FORMAT offset"); } }
namespace { namespace check_TEXTURE_DATA_GL_INTERNAL_FORMAT { using lc_type=TextureData; static_assert(__builtin_offsetof(lc_type, gl_internal_format)==132, "Check TEXTURE_DATA_GL_INTERNAL_FORMAT offset"); } }
namespace { namespace check_TEXTURE_DATA_GL_TYPE { using lc_type=TextureData; static_assert(__builtin_offsetof(lc_type, gl_type)==136, "Check TEXTURE_DATA_GL_TYPE offset"); } }
namespace { namespace check_TEXTURE_DATA_MIP_DATA_SIZES { using lc_type=TextureData; static_assert(__builtin_offsetof(lc_type, mip_data_sizes)==96, "Check TEXTURE_DATA_MIP_DATA_SIZES offset"); } }
namespace { namespace check_TEXTURE_DATA_IS_LOADED { using lc_type=TextureData; static_assert(__builtin_offsetof(lc_type, is_loaded)==32, "Check TEXTURE_DATA_IS_LOADED offset"); } }
namespace { namespace check_TEXTURE_DATA_M_CRN_TEX { using lc_type=TextureData; static_assert(__builtin_offsetof(lc_type, m_crnTex)==144, "Check TEXTURE_DATA_M_CRN_TEX offset"); } }
namespace { namespace check_TEXTURE_DATA_SOURCE_PATH { using lc_type=TextureData; static_assert(__builtin_offsetof(lc_type, source_path)==0, "Check TEXTURE_DATA_SOURCE_PATH offset"); } }
namespace { namespace check_ALLOCATION_STACK { using lc_type=Allocation; static_assert(__builtin_offsetof(lc_type, stack)==0, "Check ALLOCATION_STACK offset"); } }
namespace { namespace check_TEXTURE_DATA_M_COLOR_SPACE { using lc_type=TextureData; static_assert(__builtin_offsetof(lc_type, m_colorSpace)==216, "Check TEXTURE_DATA_M_COLOR_SPACE offset"); } }
namespace { namespace check_PACK_PARAMS_M_QUALITY { using lc_type=crnlib::dxt_image::pack_params; static_assert(__builtin_offsetof(lc_type, m_quality)==8, "Check PACK_PARAMS_M_QUALITY offset"); } }
namespace { namespace check_PACK_PARAMS_M_COMPRESSOR { using lc_type=crnlib::dxt_image::pack_params; static_assert(__builtin_offsetof(lc_type, m_compressor)==12, "Check PACK_PARAMS_M_COMPRESSOR offset"); } }
namespace { namespace check_CRN_COMP_PARAMS_M_FORMAT { using lc_type=crn_comp_params; static_assert(__builtin_offsetof(lc_type, m_format)==24, "Check CRN_COMP_PARAMS_M_FORMAT offset"); } }
namespace { namespace check_CRN_COMP_PARAMS_M_QUALITY_LEVEL { using lc_type=crn_comp_params; static_assert(__builtin_offsetof(lc_type, m_quality_level)==812, "Check CRN_COMP_PARAMS_M_QUALITY_LEVEL offset"); } }
namespace { namespace check_CRN_COMP_PARAMS_M_DXT_QUALITY { using lc_type=crn_comp_params; static_assert(__builtin_offsetof(lc_type, m_dxt_quality)==820, "Check CRN_COMP_PARAMS_M_DXT_QUALITY offset"); } }
static_assert(std::has_virtual_destructor<crnlib::buffer_stream>::value, "Check crnlib::buffer_stream destruction");

// Rust borrows these Crunch buffers only for the duration of a read.
namespace {
using namespace crnlib;
#define CRN_FIELD(type, field, offset) static_assert(__builtin_offsetof(type, field)==offset, #type "." #field)
static_assert(sizeof(mipmapped_texture)==72 && sizeof(dynamic_string)==16, "CRN texture");
CRN_FIELD(mipmapped_texture,m_name,0);
CRN_FIELD(mipmapped_texture,m_width,16);
CRN_FIELD(mipmapped_texture,m_height,20);
CRN_FIELD(mipmapped_texture,m_format,28);
CRN_FIELD(mipmapped_texture,m_faces,32);
CRN_FIELD(mipmapped_texture,m_last_error,56);
CRN_FIELD(dynamic_string,m_len,2);
CRN_FIELD(dynamic_string,m_pStr,8);
static_assert(sizeof(face_vec)==16 && sizeof(mip_ptr_vec)==16, "CRN vectors");
CRN_FIELD(face_vec,m_p,0);
CRN_FIELD(face_vec,m_size,8);
CRN_FIELD(mip_ptr_vec,m_p,0);
CRN_FIELD(mip_ptr_vec,m_size,8);
CRN_FIELD(mip_level,m_width,0);
CRN_FIELD(mip_level,m_height,4);
CRN_FIELD(mip_level,m_pImage,16);
CRN_FIELD(mip_level,m_pDXTImage,24);
CRN_FIELD(dxt_image,m_elements,0);
CRN_FIELD(dxt_image,m_pElements,16);
CRN_FIELD(dxt_image::element_vec,m_size,8);
CRN_FIELD(image_u8,m_width,0);
CRN_FIELD(image_u8,m_height,4);
CRN_FIELD(image_u8,m_pitch,8);
CRN_FIELD(image_u8,m_total,12);
CRN_FIELD(image_u8,m_pPixels,24);
static_assert(sizeof(dxt_image::element)==8 && sizeof(color_quad_u8)==4, "CRN block and RGBA");
static_assert((cUnpackFlagUncook | cUnpackFlagUnflip)==3, "default decode flags");
CRN_FIELD(data_stream,m_name,8);
CRN_FIELD(data_stream_serializer,m_pStream,0);
CRN_FIELD(data_stream_serializer,m_little_endian,8);
static_assert(sizeof(buffer_stream)==48 && sizeof(image_u8)==48, "CRN scratch");
static_assert(sizeof(mipmapped_texture::generate_mipmap_params)==32 && sizeof(dxt_image::pack_params)==72, "CRN inputs");
static_assert(sizeof(crn_comp_params)==888, "CRN parameters");
CRN_FIELD(buffer_stream,m_pBuf,32);
CRN_FIELD(buffer_stream,m_size,40);
CRN_FIELD(data_stream,m_attribs,24);
CRN_FIELD(image_u8,m_pixel_buf,32);
CRN_FIELD(mipmapped_texture::generate_mipmap_params,m_min_mip_size,24);
CRN_FIELD(mipmapped_texture::generate_mipmap_params,m_filter_scale,12);
CRN_FIELD(mipmapped_texture::generate_mipmap_params,m_multithreaded,20);
CRN_FIELD(dxt_image::pack_params,m_perceptual,16);
CRN_FIELD(dxt_image::pack_params,m_endpoint_caching,20);
CRN_FIELD(dxt_image::pack_params,m_progress_range,44);
CRN_FIELD(dxt_image::pack_params,m_color_weights,56);
CRN_FIELD(crn_comp_params,m_pImages,40);
CRN_FIELD(crn_comp_params,m_flags,32);
CRN_FIELD(crn_comp_params,m_crn_adaptive_tile_color_psnr_derating,832);
#undef CRN_FIELD
}

static_assert(sizeof(TextureData) == 224 && sizeof(crnlib::mipmapped_texture) == 72 &&
              static_cast<unsigned>(TextureData::Linear)==0, "TextureData ownership");
