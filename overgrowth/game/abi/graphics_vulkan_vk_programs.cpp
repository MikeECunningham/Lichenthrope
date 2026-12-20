// ABI storage, native library calls and class dispatch for Graphics/Vulkan/vk_programs.
// Game logic lives in ../src/graphics/vulkan/vk_programs.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: vk_programs.cpp
//      Developer: Overgrowth Online (crxhvrd)
//    Description: See vk_programs.h
//        License: Apache-2.0, like the rest of the engine (see LICENSE)
//-----------------------------------------------------------------------------
#include "vk_programs.h"

#include <Graphics/Vulkan/vk_backend.h>
#include <Graphics/Vulkan/vk_rt.h>
#include <Graphics/shaders.h>
#include <Logging/logdata.h>
#include <Internal/config.h>
#include <Compat/fileio.h>

#include <spirv_reflect.h>

#include <algorithm>
#include <fstream>
#include <iterator>
#include <map>
#include <memory>
#include <unordered_map>

namespace VkPrograms {
namespace {

static_assert(sizeof(std::unordered_map<GLuint, std::unique_ptr<Info> >) == 56, "Hash table layout");

// (my_fopen: the run-time compiled ones are in the write directory, whose path may not be ASCII)

// The GL type a default-block member had (what Shaders::ShadowWrite checks setters
// against). Bools are uints in a Vulkan uniform block: the shaders have no uint
// uniforms, so a uint is a bool

struct Member {
    GLint offset, array_stride, matrix_stride, size;
    GLenum type;
    bool is_bool;
};

}  // namespace

void DestroyAll();

extern std::function<void()> before_destroy;

}  // namespace VkPrograms

namespace { namespace check_SPV_REFLECT_TYPE_DESCRIPTION_TYPE_FLAGS { using lc_type=SpvReflectTypeDescription; static_assert(__builtin_offsetof(lc_type, type_flags)==28, "Check SPV_REFLECT_TYPE_DESCRIPTION_TYPE_FLAGS offset"); } }
namespace { namespace check_SPV_REFLECT_TYPE_DESCRIPTION_TRAITS { using lc_type=SpvReflectTypeDescription; static_assert(__builtin_offsetof(lc_type, traits)==36, "Check SPV_REFLECT_TYPE_DESCRIPTION_TRAITS offset"); } }
namespace { namespace check_TRAITS_NUMERIC { using lc_type=SpvReflectTypeDescription::Traits; static_assert(__builtin_offsetof(lc_type, numeric)==0, "Check TRAITS_NUMERIC offset"); } }
namespace { namespace check_SPV_REFLECT_NUMERIC_TRAITS_MATRIX { using lc_type=SpvReflectNumericTraits; static_assert(__builtin_offsetof(lc_type, matrix)==12, "Check SPV_REFLECT_NUMERIC_TRAITS_MATRIX offset"); } }
namespace { namespace check_MATRIX_COLUMN_COUNT { using lc_type=SpvReflectNumericTraits::Matrix; static_assert(__builtin_offsetof(lc_type, column_count)==0, "Check MATRIX_COLUMN_COUNT offset"); } }
namespace { namespace check_MATRIX_ROW_COUNT { using lc_type=SpvReflectNumericTraits::Matrix; static_assert(__builtin_offsetof(lc_type, row_count)==4, "Check MATRIX_ROW_COUNT offset"); } }
namespace { namespace check_SPV_REFLECT_NUMERIC_TRAITS_VECTOR { using lc_type=SpvReflectNumericTraits; static_assert(__builtin_offsetof(lc_type, vector)==8, "Check SPV_REFLECT_NUMERIC_TRAITS_VECTOR offset"); } }
namespace { namespace check_VECTOR_COMPONENT_COUNT { using lc_type=SpvReflectNumericTraits::Vector; static_assert(__builtin_offsetof(lc_type, component_count)==0, "Check VECTOR_COMPONENT_COUNT offset"); } }
namespace { namespace check_SPV_REFLECT_NUMERIC_TRAITS_SCALAR { using lc_type=SpvReflectNumericTraits; static_assert(__builtin_offsetof(lc_type, scalar)==0, "Check SPV_REFLECT_NUMERIC_TRAITS_SCALAR offset"); } }
namespace { namespace check_SCALAR_SIGNEDNESS { using lc_type=SpvReflectNumericTraits::Scalar; static_assert(__builtin_offsetof(lc_type, signedness)==4, "Check SCALAR_SIGNEDNESS offset"); } }
namespace { namespace check_SPV_REFLECT_IMAGE_TRAITS_DIM { using lc_type=SpvReflectImageTraits; static_assert(__builtin_offsetof(lc_type, dim)==0, "Check SPV_REFLECT_IMAGE_TRAITS_DIM offset"); } }
namespace { namespace check_SPV_REFLECT_IMAGE_TRAITS_ARRAYED { using lc_type=SpvReflectImageTraits; static_assert(__builtin_offsetof(lc_type, arrayed)==8, "Check SPV_REFLECT_IMAGE_TRAITS_ARRAYED offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const unsigned int, std::unique_ptr<VkPrograms::Info>>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_INFO_NAME { using lc_type=VkPrograms::Info; static_assert(__builtin_offsetof(lc_type, name)==0, "Check INFO_NAME offset"); } }
namespace { namespace check_PROGRAM_NAME { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, name)==8, "Check PROGRAM_NAME offset"); } }
namespace { namespace check_PROGRAM_OPTIONAL_SHADERS { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, optional_shaders)==112, "Check PROGRAM_OPTIONAL_SHADERS offset"); } }
namespace { namespace check_INFO_FLAGS { using lc_type=VkPrograms::Info; static_assert(__builtin_offsetof(lc_type, flags)==168, "Check INFO_FLAGS offset"); } }
namespace { namespace check_INFO_ID { using lc_type=VkPrograms::Info; static_assert(__builtin_offsetof(lc_type, id)==160, "Check INFO_ID offset"); } }
namespace { namespace check_SPV_REFLECT_DESCRIPTOR_BINDING_DESCRIPTOR_TYPE { using lc_type=SpvReflectDescriptorBinding; static_assert(__builtin_offsetof(lc_type, descriptor_type)==28, "Check SPV_REFLECT_DESCRIPTOR_BINDING_DESCRIPTOR_TYPE offset"); } }
namespace { namespace check_SPV_REFLECT_DESCRIPTOR_BINDING_SET { using lc_type=SpvReflectDescriptorBinding; static_assert(__builtin_offsetof(lc_type, set)==24, "Check SPV_REFLECT_DESCRIPTOR_BINDING_SET offset"); } }
namespace { namespace check_BINDING_TYPE { using lc_type=VkPrograms::Binding; static_assert(__builtin_offsetof(lc_type, type)==4, "Check BINDING_TYPE offset"); } }
namespace { namespace check_SPV_REFLECT_DESCRIPTOR_BINDING_BINDING { using lc_type=SpvReflectDescriptorBinding; static_assert(__builtin_offsetof(lc_type, binding)==16, "Check SPV_REFLECT_DESCRIPTOR_BINDING_BINDING offset"); } }
namespace { namespace check_BINDING_UNIT { using lc_type=VkPrograms::Binding; static_assert(__builtin_offsetof(lc_type, unit)==8, "Check BINDING_UNIT offset"); } }
namespace { namespace check_BINDING_BINDING { using lc_type=VkPrograms::Binding; static_assert(__builtin_offsetof(lc_type, binding)==0, "Check BINDING_BINDING offset"); } }
namespace { namespace check_SPV_REFLECT_DESCRIPTOR_BINDING_BLOCK { using lc_type=SpvReflectDescriptorBinding; static_assert(__builtin_offsetof(lc_type, block)==64, "Check SPV_REFLECT_DESCRIPTOR_BINDING_BLOCK offset"); } }
namespace { namespace check_SPV_REFLECT_BLOCK_VARIABLE_PADDED_SIZE { using lc_type=SpvReflectBlockVariable; static_assert(__builtin_offsetof(lc_type, padded_size)==28, "Check SPV_REFLECT_BLOCK_VARIABLE_PADDED_SIZE offset"); } }
namespace { namespace check_SPV_REFLECT_BLOCK_VARIABLE_SIZE { using lc_type=SpvReflectBlockVariable; static_assert(__builtin_offsetof(lc_type, size)==24, "Check SPV_REFLECT_BLOCK_VARIABLE_SIZE offset"); } }
namespace { namespace check_BINDING_BLOCK_SIZE { using lc_type=VkPrograms::Binding; static_assert(__builtin_offsetof(lc_type, block_size)==12, "Check BINDING_BLOCK_SIZE offset"); } }
namespace { namespace check_SPV_REFLECT_DESCRIPTOR_BINDING_IMAGE { using lc_type=SpvReflectDescriptorBinding; static_assert(__builtin_offsetof(lc_type, image)==36, "Check SPV_REFLECT_DESCRIPTOR_BINDING_IMAGE offset"); } }
namespace { namespace check_BINDING_VIEW { using lc_type=VkPrograms::Binding; static_assert(__builtin_offsetof(lc_type, view)==16, "Check BINDING_VIEW offset"); } }
namespace { namespace check_SPV_REFLECT_IMAGE_TRAITS_MS { using lc_type=SpvReflectImageTraits; static_assert(__builtin_offsetof(lc_type, ms)==12, "Check SPV_REFLECT_IMAGE_TRAITS_MS offset"); } }
namespace { namespace check_BINDING_MULTISAMPLED { using lc_type=VkPrograms::Binding; static_assert(__builtin_offsetof(lc_type, multisampled)==20, "Check BINDING_MULTISAMPLED offset"); } }
namespace { namespace check_SPV_REFLECT_IMAGE_TRAITS_DEPTH { using lc_type=SpvReflectImageTraits; static_assert(__builtin_offsetof(lc_type, depth)==4, "Check SPV_REFLECT_IMAGE_TRAITS_DEPTH offset"); } }
namespace { namespace check_BINDING_SHADOW { using lc_type=VkPrograms::Binding; static_assert(__builtin_offsetof(lc_type, shadow)==21, "Check BINDING_SHADOW offset"); } }
namespace { namespace check_SPV_REFLECT_DESCRIPTOR_BINDING_TYPE_DESCRIPTION { using lc_type=SpvReflectDescriptorBinding; static_assert(__builtin_offsetof(lc_type, type_description)==592, "Check SPV_REFLECT_DESCRIPTOR_BINDING_TYPE_DESCRIPTION offset"); } }
namespace { namespace check_BINDING_INTEGER { using lc_type=VkPrograms::Binding; static_assert(__builtin_offsetof(lc_type, integer)==22, "Check BINDING_INTEGER offset"); } }
namespace { namespace check_INFO_TRACES { using lc_type=VkPrograms::Info; static_assert(__builtin_offsetof(lc_type, traces)==153, "Check INFO_TRACES offset"); } }
namespace { namespace check_SPV_REFLECT_DESCRIPTOR_BINDING_WORD_OFFSET { using lc_type=SpvReflectDescriptorBinding; static_assert(__builtin_offsetof(lc_type, word_offset)==600, "Check SPV_REFLECT_DESCRIPTOR_BINDING_WORD_OFFSET offset"); } }
namespace { namespace check_SPV_REFLECT_DESCRIPTOR_BINDING_NAME { using lc_type=SpvReflectDescriptorBinding; static_assert(__builtin_offsetof(lc_type, name)==8, "Check SPV_REFLECT_DESCRIPTOR_BINDING_NAME offset"); } }
namespace { namespace check_SPV_REFLECT_DESCRIPTOR_BINDING_ACCESSED { using lc_type=SpvReflectDescriptorBinding; static_assert(__builtin_offsetof(lc_type, accessed)==560, "Check SPV_REFLECT_DESCRIPTOR_BINDING_ACCESSED offset"); } }
namespace { namespace check_BINDING_USED { using lc_type=VkPrograms::Binding; static_assert(__builtin_offsetof(lc_type, used)==23, "Check BINDING_USED offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const unsigned int, VkPrograms::Binding>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND offset"); } }
namespace { namespace check_INFO_BLOCKS { using lc_type=VkPrograms::Info; static_assert(__builtin_offsetof(lc_type, blocks)==80, "Check INFO_BLOCKS offset"); } }
namespace { namespace check_BLOCK_UNIT { using lc_type=VkPrograms::Block; static_assert(__builtin_offsetof(lc_type, unit)==32, "Check BLOCK_UNIT offset"); } }
namespace { namespace check_SPV_REFLECT_TYPE_DESCRIPTION_TYPE_NAME { using lc_type=SpvReflectTypeDescription; static_assert(__builtin_offsetof(lc_type, type_name)==8, "Check SPV_REFLECT_TYPE_DESCRIPTION_TYPE_NAME offset"); } }
namespace { namespace check_BLOCK_NAME { using lc_type=VkPrograms::Block; static_assert(__builtin_offsetof(lc_type, name)==0, "Check BLOCK_NAME offset"); } }
namespace { namespace check_BLOCK_SIZE { using lc_type=VkPrograms::Block; static_assert(__builtin_offsetof(lc_type, size)==36, "Check BLOCK_SIZE offset"); } }
namespace { namespace check_SPV_REFLECT_BLOCK_VARIABLE_MEMBER_COUNT { using lc_type=SpvReflectBlockVariable; static_assert(__builtin_offsetof(lc_type, member_count)==328, "Check SPV_REFLECT_BLOCK_VARIABLE_MEMBER_COUNT offset"); } }
namespace { namespace check_SPV_REFLECT_BLOCK_VARIABLE_MEMBERS { using lc_type=SpvReflectBlockVariable; static_assert(__builtin_offsetof(lc_type, members)==336, "Check SPV_REFLECT_BLOCK_VARIABLE_MEMBERS offset"); } }
namespace { namespace check_SPV_REFLECT_BLOCK_VARIABLE_NAME { using lc_type=SpvReflectBlockVariable; static_assert(__builtin_offsetof(lc_type, name)==8, "Check SPV_REFLECT_BLOCK_VARIABLE_NAME offset"); } }
namespace { namespace check_SPV_REFLECT_BLOCK_VARIABLE_ARRAY { using lc_type=SpvReflectBlockVariable; static_assert(__builtin_offsetof(lc_type, array)==60, "Check SPV_REFLECT_BLOCK_VARIABLE_ARRAY offset"); } }
namespace { namespace check_SPV_REFLECT_ARRAY_TRAITS_DIMS_COUNT { using lc_type=SpvReflectArrayTraits; static_assert(__builtin_offsetof(lc_type, dims_count)==0, "Check SPV_REFLECT_ARRAY_TRAITS_DIMS_COUNT offset"); } }
namespace { namespace check_BLOCK_MEMBERS { using lc_type=VkPrograms::Block; static_assert(__builtin_offsetof(lc_type, members)==40, "Check BLOCK_MEMBERS offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<std::string, unsigned int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_SPV_REFLECT_BLOCK_VARIABLE_OFFSET { using lc_type=SpvReflectBlockVariable; static_assert(__builtin_offsetof(lc_type, offset)==16, "Check SPV_REFLECT_BLOCK_VARIABLE_OFFSET offset"); } }
namespace { namespace check_MEMBER_OFFSET { using lc_type=VkPrograms::Member; static_assert(__builtin_offsetof(lc_type, offset)==0, "Check MEMBER_OFFSET offset"); } }
namespace { namespace check_SPV_REFLECT_ARRAY_TRAITS_DIMS { using lc_type=SpvReflectArrayTraits; static_assert(__builtin_offsetof(lc_type, dims)==4, "Check SPV_REFLECT_ARRAY_TRAITS_DIMS offset"); } }
namespace { namespace check_MEMBER_SIZE { using lc_type=VkPrograms::Member; static_assert(__builtin_offsetof(lc_type, size)==12, "Check MEMBER_SIZE offset"); } }
namespace { namespace check_SPV_REFLECT_ARRAY_TRAITS_STRIDE { using lc_type=SpvReflectArrayTraits; static_assert(__builtin_offsetof(lc_type, stride)==260, "Check SPV_REFLECT_ARRAY_TRAITS_STRIDE offset"); } }
namespace { namespace check_MEMBER_ARRAY_STRIDE { using lc_type=VkPrograms::Member; static_assert(__builtin_offsetof(lc_type, array_stride)==4, "Check MEMBER_ARRAY_STRIDE offset"); } }
namespace { namespace check_SPV_REFLECT_BLOCK_VARIABLE_NUMERIC { using lc_type=SpvReflectBlockVariable; static_assert(__builtin_offsetof(lc_type, numeric)==36, "Check SPV_REFLECT_BLOCK_VARIABLE_NUMERIC offset"); } }
namespace { namespace check_MATRIX_STRIDE { using lc_type=SpvReflectNumericTraits::Matrix; static_assert(__builtin_offsetof(lc_type, stride)==8, "Check MATRIX_STRIDE offset"); } }
namespace { namespace check_MEMBER_MATRIX_STRIDE { using lc_type=VkPrograms::Member; static_assert(__builtin_offsetof(lc_type, matrix_stride)==8, "Check MEMBER_MATRIX_STRIDE offset"); } }
namespace { namespace check_SPV_REFLECT_BLOCK_VARIABLE_TYPE_DESCRIPTION { using lc_type=SpvReflectBlockVariable; static_assert(__builtin_offsetof(lc_type, type_description)==344, "Check SPV_REFLECT_BLOCK_VARIABLE_TYPE_DESCRIPTION offset"); } }
namespace { namespace check_MEMBER_IS_BOOL { using lc_type=VkPrograms::Member; static_assert(__builtin_offsetof(lc_type, is_bool)==20, "Check MEMBER_IS_BOOL offset"); } }
namespace { namespace check_MEMBER_TYPE { using lc_type=VkPrograms::Member; static_assert(__builtin_offsetof(lc_type, type)==16, "Check MEMBER_TYPE offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const std::string, VkPrograms::Member>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_SPV_REFLECT_INTERFACE_VARIABLE_BUILT_IN { using lc_type=SpvReflectInterfaceVariable; static_assert(__builtin_offsetof(lc_type, built_in)==44, "Check SPV_REFLECT_INTERFACE_VARIABLE_BUILT_IN offset"); } }
namespace { namespace check_SPV_REFLECT_INTERFACE_VARIABLE_NAME { using lc_type=SpvReflectInterfaceVariable; static_assert(__builtin_offsetof(lc_type, name)==8, "Check SPV_REFLECT_INTERFACE_VARIABLE_NAME offset"); } }
namespace { namespace check_INPUT_NAME { using lc_type=VkPrograms::Input; static_assert(__builtin_offsetof(lc_type, name)==0, "Check INPUT_NAME offset"); } }
namespace { namespace check_SPV_REFLECT_INTERFACE_VARIABLE_LOCATION { using lc_type=SpvReflectInterfaceVariable; static_assert(__builtin_offsetof(lc_type, location)==16, "Check SPV_REFLECT_INTERFACE_VARIABLE_LOCATION offset"); } }
namespace { namespace check_INPUT_LOCATION { using lc_type=VkPrograms::Input; static_assert(__builtin_offsetof(lc_type, location)==32, "Check INPUT_LOCATION offset"); } }
namespace { namespace check_SPV_REFLECT_INTERFACE_VARIABLE_FORMAT { using lc_type=SpvReflectInterfaceVariable; static_assert(__builtin_offsetof(lc_type, format)==352, "Check SPV_REFLECT_INTERFACE_VARIABLE_FORMAT offset"); } }
namespace { namespace check_INPUT_FORMAT { using lc_type=VkPrograms::Input; static_assert(__builtin_offsetof(lc_type, format)==36, "Check INPUT_FORMAT offset"); } }
namespace { namespace check_INFO_INPUTS { using lc_type=VkPrograms::Info; static_assert(__builtin_offsetof(lc_type, inputs)==104, "Check INFO_INPUTS offset"); } }
namespace { namespace check_INFO_COLOR_OUTPUTS { using lc_type=VkPrograms::Info; static_assert(__builtin_offsetof(lc_type, color_outputs)==128, "Check INFO_COLOR_OUTPUTS offset"); } }
namespace { namespace check_INFO_TESSELLATION { using lc_type=VkPrograms::Info; static_assert(__builtin_offsetof(lc_type, tessellation)==152, "Check INFO_TESSELLATION offset"); } }
namespace { namespace check_VK_SHADER_MODULE_CREATE_INFO_S_TYPE { using lc_type=VkShaderModuleCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_SHADER_MODULE_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_SHADER_MODULE_CREATE_INFO_CODE_SIZE { using lc_type=VkShaderModuleCreateInfo; static_assert(__builtin_offsetof(lc_type, codeSize)==24, "Check VK_SHADER_MODULE_CREATE_INFO_CODE_SIZE offset"); } }
namespace { namespace check_VK_SHADER_MODULE_CREATE_INFO_P_CODE { using lc_type=VkShaderModuleCreateInfo; static_assert(__builtin_offsetof(lc_type, pCode)==32, "Check VK_SHADER_MODULE_CREATE_INFO_P_CODE offset"); } }
namespace { namespace check_VK_PIPELINE_SHADER_STAGE_CREATE_INFO_S_TYPE { using lc_type=VkPipelineShaderStageCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PIPELINE_SHADER_STAGE_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_PIPELINE_SHADER_STAGE_CREATE_INFO_STAGE { using lc_type=VkPipelineShaderStageCreateInfo; static_assert(__builtin_offsetof(lc_type, stage)==20, "Check VK_PIPELINE_SHADER_STAGE_CREATE_INFO_STAGE offset"); } }
namespace { namespace check_VK_PIPELINE_SHADER_STAGE_CREATE_INFO_MODULE { using lc_type=VkPipelineShaderStageCreateInfo; static_assert(__builtin_offsetof(lc_type, module)==24, "Check VK_PIPELINE_SHADER_STAGE_CREATE_INFO_MODULE offset"); } }
namespace { namespace check_VK_PIPELINE_SHADER_STAGE_CREATE_INFO_P_NAME { using lc_type=VkPipelineShaderStageCreateInfo; static_assert(__builtin_offsetof(lc_type, pName)==32, "Check VK_PIPELINE_SHADER_STAGE_CREATE_INFO_P_NAME offset"); } }
namespace { namespace check_INFO_STAGES { using lc_type=VkPrograms::Info; static_assert(__builtin_offsetof(lc_type, stages)==32, "Check INFO_STAGES offset"); } }
namespace { namespace check_PAIR_FIRST_3 { using lc_type=std::pair<const unsigned int, VkPrograms::Binding>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_3 offset"); } }
namespace { namespace check_VK_DESCRIPTOR_SET_LAYOUT_BINDING_BINDING { using lc_type=VkDescriptorSetLayoutBinding; static_assert(__builtin_offsetof(lc_type, binding)==0, "Check VK_DESCRIPTOR_SET_LAYOUT_BINDING_BINDING offset"); } }
namespace { namespace check_VK_DESCRIPTOR_SET_LAYOUT_BINDING_DESCRIPTOR_TYPE { using lc_type=VkDescriptorSetLayoutBinding; static_assert(__builtin_offsetof(lc_type, descriptorType)==4, "Check VK_DESCRIPTOR_SET_LAYOUT_BINDING_DESCRIPTOR_TYPE offset"); } }
namespace { namespace check_VK_DESCRIPTOR_SET_LAYOUT_BINDING_DESCRIPTOR_COUNT { using lc_type=VkDescriptorSetLayoutBinding; static_assert(__builtin_offsetof(lc_type, descriptorCount)==8, "Check VK_DESCRIPTOR_SET_LAYOUT_BINDING_DESCRIPTOR_COUNT offset"); } }
namespace { namespace check_VK_DESCRIPTOR_SET_LAYOUT_BINDING_STAGE_FLAGS { using lc_type=VkDescriptorSetLayoutBinding; static_assert(__builtin_offsetof(lc_type, stageFlags)==12, "Check VK_DESCRIPTOR_SET_LAYOUT_BINDING_STAGE_FLAGS offset"); } }
namespace { namespace check_INFO_BINDINGS { using lc_type=VkPrograms::Info; static_assert(__builtin_offsetof(lc_type, bindings)==56, "Check INFO_BINDINGS offset"); } }
namespace { namespace check_VK_DESCRIPTOR_SET_LAYOUT_CREATE_INFO_S_TYPE { using lc_type=VkDescriptorSetLayoutCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_DESCRIPTOR_SET_LAYOUT_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_DESCRIPTOR_SET_LAYOUT_CREATE_INFO_FLAGS { using lc_type=VkDescriptorSetLayoutCreateInfo; static_assert(__builtin_offsetof(lc_type, flags)==16, "Check VK_DESCRIPTOR_SET_LAYOUT_CREATE_INFO_FLAGS offset"); } }
namespace { namespace check_VK_DESCRIPTOR_SET_LAYOUT_CREATE_INFO_BINDING_COUNT { using lc_type=VkDescriptorSetLayoutCreateInfo; static_assert(__builtin_offsetof(lc_type, bindingCount)==20, "Check VK_DESCRIPTOR_SET_LAYOUT_CREATE_INFO_BINDING_COUNT offset"); } }
namespace { namespace check_VK_DESCRIPTOR_SET_LAYOUT_CREATE_INFO_P_BINDINGS { using lc_type=VkDescriptorSetLayoutCreateInfo; static_assert(__builtin_offsetof(lc_type, pBindings)==24, "Check VK_DESCRIPTOR_SET_LAYOUT_CREATE_INFO_P_BINDINGS offset"); } }
namespace { namespace check_INFO_SET_LAYOUT { using lc_type=VkPrograms::Info; static_assert(__builtin_offsetof(lc_type, set_layout)==136, "Check INFO_SET_LAYOUT offset"); } }
namespace { namespace check_VK_PIPELINE_LAYOUT_CREATE_INFO_S_TYPE { using lc_type=VkPipelineLayoutCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PIPELINE_LAYOUT_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_PIPELINE_LAYOUT_CREATE_INFO_SET_LAYOUT_COUNT { using lc_type=VkPipelineLayoutCreateInfo; static_assert(__builtin_offsetof(lc_type, setLayoutCount)==20, "Check VK_PIPELINE_LAYOUT_CREATE_INFO_SET_LAYOUT_COUNT offset"); } }
namespace { namespace check_VK_PIPELINE_LAYOUT_CREATE_INFO_P_SET_LAYOUTS { using lc_type=VkPipelineLayoutCreateInfo; static_assert(__builtin_offsetof(lc_type, pSetLayouts)==24, "Check VK_PIPELINE_LAYOUT_CREATE_INFO_P_SET_LAYOUTS offset"); } }
namespace { namespace check_INFO_LAYOUT { using lc_type=VkPrograms::Info; static_assert(__builtin_offsetof(lc_type, layout)==144, "Check INFO_LAYOUT offset"); } }
namespace { namespace check_PROGRAM_SHADOW_DATA { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, shadow_data)==120, "Check PROGRAM_SHADOW_DATA offset"); } }
namespace { namespace check_PROGRAM_SHADOW_MEMBERS { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, shadow_members)==144, "Check PROGRAM_SHADOW_MEMBERS offset"); } }
namespace { namespace check_PROGRAM_SHADOW_MEMBER_IDS { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, shadow_member_ids)==168, "Check PROGRAM_SHADOW_MEMBER_IDS offset"); } }
namespace { namespace check_PROGRAM_SHADOW_DIRTY { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, shadow_dirty)==200, "Check PROGRAM_SHADOW_DIRTY offset"); } }
namespace { namespace check_PROGRAM_SHADOW_SENT_FRAME { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, shadow_sent_frame)==208, "Check PROGRAM_SHADOW_SENT_FRAME offset"); } }
namespace { namespace check_PAIR_FIRST_4 { using lc_type=std::pair<const std::string, VkPrograms::Member>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_4 offset"); } }
namespace { namespace check_SHADOW_MEMBER_OFFSET { using lc_type=Program::ShadowMember; static_assert(__builtin_offsetof(lc_type, offset)==0, "Check SHADOW_MEMBER_OFFSET offset"); } }
namespace { namespace check_SHADOW_MEMBER_ARRAY_STRIDE { using lc_type=Program::ShadowMember; static_assert(__builtin_offsetof(lc_type, array_stride)==4, "Check SHADOW_MEMBER_ARRAY_STRIDE offset"); } }
namespace { namespace check_SHADOW_MEMBER_MATRIX_STRIDE { using lc_type=Program::ShadowMember; static_assert(__builtin_offsetof(lc_type, matrix_stride)==8, "Check SHADOW_MEMBER_MATRIX_STRIDE offset"); } }
namespace { namespace check_SHADOW_MEMBER_SIZE { using lc_type=Program::ShadowMember; static_assert(__builtin_offsetof(lc_type, size)==12, "Check SHADOW_MEMBER_SIZE offset"); } }
namespace { namespace check_SHADOW_MEMBER_TYPE { using lc_type=Program::ShadowMember; static_assert(__builtin_offsetof(lc_type, type)==16, "Check SHADOW_MEMBER_TYPE offset"); } }
namespace { namespace check_SHADOW_MEMBER_IS_BOOL { using lc_type=Program::ShadowMember; static_assert(__builtin_offsetof(lc_type, is_bool)==20, "Check SHADOW_MEMBER_IS_BOOL offset"); } }
namespace { namespace check_SHADOW_MEMBER_REFUSED_LOGGED { using lc_type=Program::ShadowMember; static_assert(__builtin_offsetof(lc_type, refused_logged)==21, "Check SHADOW_MEMBER_REFUSED_LOGGED offset"); } }
namespace { namespace check_PROGRAM_TEX_UNIFORM { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, tex_uniform)==64, "Check PROGRAM_TEX_UNIFORM offset"); } }
namespace { namespace check_PROGRAM_SAMPLER_UNITS { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, sampler_units)==88, "Check PROGRAM_SAMPLER_UNITS offset"); } }
namespace { namespace check_PROGRAM_ATTRIB_ADDRESS_CACHE { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, attrib_address_cache)==312, "Check PROGRAM_ATTRIB_ADDRESS_CACHE offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const unsigned int, std::unique_ptr<VkPrograms::Info>>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_PAIR_SECOND_4 { using lc_type=std::pair<std::string, unsigned int>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_4 offset"); } }
static_assert(
    sizeof(VkPrograms::Binding)==24 &&
    __builtin_offsetof(VkPrograms::Binding,type)==4 &&
    sizeof(decltype(VkPrograms::Binding::type))==4 &&
    __builtin_offsetof(VkPrograms::Binding,view)==16 &&
    sizeof(decltype(VkPrograms::Binding::view))==4, "Check binding defaults");
static_assert(
    sizeof(VkPrograms::Block)==64 &&
    __builtin_offsetof(VkPrograms::Block,name)==0 &&
    sizeof(decltype(VkPrograms::Block::name))==32, "Check block defaults");
static_assert(
    sizeof(VkPrograms::Block)==64 &&
    __builtin_offsetof(VkPrograms::Block,name)==0 &&
    std::is_same<decltype(VkPrograms::Block::name),std::string>::value &&
    __builtin_offsetof(VkPrograms::Block,members)==40 &&
    std::is_same<decltype(VkPrograms::Block::members),std::vector<std::pair<std::string,unsigned int>>>::value &&
    sizeof(std::pair<std::string,unsigned int>)==40, "Check VkPrograms::Block destruction");
static_assert(
    sizeof(VkPrograms::Input)==40 &&
    __builtin_offsetof(VkPrograms::Input,name)==0 &&
    std::is_same<decltype(VkPrograms::Input::name),std::string>::value, "Check VkPrograms::Input destruction");
static_assert(
    sizeof(VkPrograms::Input)==40 &&
    __builtin_offsetof(VkPrograms::Input,name)==0 &&
    sizeof(decltype(VkPrograms::Input::name))==32, "Check input defaults");
static_assert(sizeof(VkPrograms::before_destroy) == 32, "Global layout of VkPrograms::before_destroy");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<Program::ShadowMember>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<SpvReflectDescriptorBinding *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<SpvReflectInterfaceVariable *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VkDescriptorSetLayoutBinding>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::map<std::string, VkPrograms::Member>) == 48, "container ABI");
static_assert(sizeof(std::map<unsigned int, VkPrograms::Binding>) == 48, "container ABI");
static_assert(sizeof(std::vector<VkDescriptorSetLayoutBinding>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(SpvReflectDescriptorBinding *) == 8, "Element size for SpvReflectDescriptorBinding *");
static_assert(sizeof(SpvReflectInterfaceVariable *) == 8, "Element size for SpvReflectInterfaceVariable *");

#include "tree_node.h"
static_assert(sizeof(VkPrograms::Binding)==24 && sizeof(lc::TreeLayout<std::map<unsigned int, VkPrograms::Binding>>::Node)==64 && __builtin_offsetof(lc::TreeLayout<std::map<unsigned int, VkPrograms::Binding>>::Value, second)==4, "Renderer cache node");
static_assert(sizeof(VkPrograms::Member)==24 && sizeof(lc::TreeLayout<std::map<std::string, VkPrograms::Member>>::Node)==88 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, VkPrograms::Member>>::Value, second)==32, "Renderer cache node");

#include "hash_node.h"
static_assert(sizeof(std::unique_ptr<VkPrograms::Info>)==1*sizeof(void*),"deleter layout");

static_assert(sizeof(VkPrograms::Binding) == 24 && std::is_trivially_copyable<VkPrograms::Binding>::value, "Rust value assignment");
static_assert(sizeof(VkPrograms::Member) == 24 && std::is_trivially_copyable<VkPrograms::Member>::value, "Rust value assignment");

static_assert(sizeof(Program::ShadowMember)==24 &&
    sizeof(VkDescriptorSetLayoutBinding)==24 && sizeof(VkPipelineShaderStageCreateInfo)==48 &&
    sizeof(VkPrograms::Block)==64 && offsetof(VkPrograms::Block,members)==40 &&
    sizeof(VkPrograms::Input)==40 && sizeof(VkPrograms::Info)==176);
