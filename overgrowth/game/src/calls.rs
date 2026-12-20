//! Short forms of engine APIs used at the translated call sites.
//! Declare each omitted value here, including non-zero defaults. A string
//! taken by value is constructed at the call boundary and dropped after
//! the method returns, including if the callee exits early.
#[path = "calls/copied.rs"]
pub(crate) mod copied;
#[path = "calls/defaults.rs"]
pub(crate) mod defaults;
#[path = "calls/owned.rs"]
pub(crate) mod owned;
use crate::{NULL, Ptr, Storage, text};

/// Construct the SDK string at its final address for a synchronous call.
/// The callback must not destroy the string or retain any borrow of it.
pub(crate) unsafe fn with_text<R>(value: &[u8], read: impl FnOnce(Ptr) -> R) -> R {
    unsafe {
        let storage = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let input = storage
            .create(|dst| text::from_bytes(dst, value.as_ptr().cast_mut(), value.len() as u64));
        read(input)
    }
}

const ANY_PATH: u32 = 31;
const MDL_CENTER: i8 = 1;
const GL_FLOAT: u32 = 0x1406;
const GL_ONE: i32 = 1;
const GL_ONE_MINUS_SRC_ALPHA: i32 = 0x0303;

pub(crate) unsafe extern "C" fn as_context_call_script_function(context: Ptr, handle: i32) -> bool {
    unsafe {
        crate::scripting::angelscript::ascontext::as_context_call_script_function(
            context, handle, NULL, NULL,
        )
    }
}

pub(crate) unsafe extern "C" fn as_context_call_script_function_2(context: Ptr, name: Ptr) -> bool {
    unsafe {
        crate::scripting::angelscript::ascontext::as_context_call_script_function_2(
            context, name, NULL, NULL, true,
        )
    }
}

pub(crate) unsafe extern "C" fn as_context_call_script_function_2_with_args(
    context: Ptr,
    name: Ptr,
    args: Ptr,
) -> bool {
    unsafe {
        crate::scripting::angelscript::ascontext::as_context_call_script_function_2(
            context, name, args, NULL, true,
        )
    }
}

pub(crate) unsafe extern "C" fn as_context_call_script_function_2_with_args_reply(
    context: Ptr,
    name: Ptr,
    args: Ptr,
    reply: Ptr,
) -> bool {
    unsafe {
        crate::scripting::angelscript::ascontext::as_context_call_script_function_2(
            context, name, args, reply, true,
        )
    }
}

pub(crate) unsafe extern "C" fn as_context_call_script_function_with_args(
    context: Ptr,
    handle: i32,
    args: Ptr,
) -> bool {
    unsafe {
        crate::scripting::angelscript::ascontext::as_context_call_script_function(
            context, handle, args, NULL,
        )
    }
}

pub(crate) unsafe extern "C" fn asset(out: Ptr, path: Ptr) {
    unsafe {
        crate::internal::filesystem::find_file_path(out, path, ANY_PATH as i32, true);
    }
}

pub(crate) unsafe extern "C" fn asset_in(out: Ptr, path: Ptr, flags: i32) {
    unsafe {
        crate::internal::filesystem::find_file_path(out, path, flags, true);
    }
}

pub(crate) unsafe extern "C" fn asset_lookup(out: Ptr, path: Ptr, flags: i32, required: bool) {
    unsafe {
        crate::internal::filesystem::find_file_path(out, path, flags, required);
    }
}

pub(crate) unsafe extern "C" fn bullet_world_check_ray_collision(
    world: Ptr,
    start: Ptr,
    end: Ptr,
) -> Ptr {
    unsafe {
        crate::physics::bulletworld::bullet_world_check_ray_collision(
            world, start, end, NULL, NULL, true,
        )
    }
}

pub(crate) unsafe extern "C" fn bullet_world_check_ray_collision_with_point(
    world: Ptr,
    start: Ptr,
    end: Ptr,
    point: Ptr,
) -> Ptr {
    unsafe {
        crate::physics::bulletworld::bullet_world_check_ray_collision(
            world, start, end, point, NULL, true,
        )
    }
}

pub(crate) unsafe extern "C" fn bullet_world_check_ray_collision_with_point_normal(
    world: Ptr,
    start: Ptr,
    end: Ptr,
    point: Ptr,
    normal: Ptr,
) -> Ptr {
    unsafe {
        crate::physics::bulletworld::bullet_world_check_ray_collision(
            world, start, end, point, normal, true,
        )
    }
}

pub(crate) unsafe extern "C" fn debug_draw_add_line(
    draw: Ptr,
    start: Ptr,
    end: Ptr,
    start_color: Ptr,
    end_color: Ptr,
    life: u32,
) -> i32 {
    unsafe {
        let mut flags = 0u32;
        crate::graphics::pxdebugdraw::debug_draw_add_line(
            draw,
            start,
            end,
            start_color,
            end_color,
            life,
            (&raw mut flags).cast(),
        )
    }
}

pub(crate) unsafe extern "C" fn debug_draw_add_line_2(
    draw: Ptr,
    start: Ptr,
    end: Ptr,
    color: Ptr,
    life: u32,
) -> i32 {
    unsafe {
        let mut flags = 0u32;
        crate::graphics::pxdebugdraw::debug_draw_add_line_2(
            draw,
            start,
            end,
            color,
            life,
            (&raw mut flags).cast(),
        )
    }
}

pub(crate) unsafe extern "C" fn filename(out: Ptr, path: Ptr) {
    unsafe {
        crate::internal::filesystem::find_file_path_2(out, path, ANY_PATH as i32, true);
    }
}

pub(crate) unsafe extern "C" fn filename_in(out: Ptr, path: Ptr, flags: i32) {
    unsafe {
        crate::internal::filesystem::find_file_path_2(out, path, flags, true);
    }
}

pub(crate) unsafe extern "C" fn filename_lookup(out: Ptr, path: Ptr, flags: i32, required: bool) {
    unsafe {
        crate::internal::filesystem::find_file_path_2(out, path, flags, required);
    }
}

pub(crate) unsafe extern "C" fn find_file_path_3(path: Ptr, buf: Ptr, len: i32, flags: i32) -> i32 {
    unsafe {
        crate::internal::filesystem::find_file_path_3(path, buf, len, flags, true, NULL, NULL)
    }
}

pub(crate) unsafe extern "C" fn find_file_path_3_with_required(
    path: Ptr,
    buf: Ptr,
    len: i32,
    flags: i32,
    required: bool,
) -> i32 {
    unsafe {
        crate::internal::filesystem::find_file_path_3(path, buf, len, flags, required, NULL, NULL)
    }
}

pub(crate) unsafe extern "C" fn find_file_path_3_with_required_source(
    path: Ptr,
    buf: Ptr,
    len: i32,
    flags: i32,
    required: bool,
    source: Ptr,
) -> i32 {
    unsafe {
        crate::internal::filesystem::find_file_path_3(path, buf, len, flags, required, source, NULL)
    }
}

pub(crate) unsafe extern "C" fn find_image_path_2(
    path: Ptr,
    buf: Ptr,
    len: i32,
    flags: i32,
) -> i32 {
    unsafe {
        crate::internal::filesystem::find_image_path_2(
            path, buf, len, flags, true, NULL, true, true, NULL,
        )
    }
}

pub(crate) unsafe extern "C" fn find_image_path_2_with_required(
    path: Ptr,
    buf: Ptr,
    len: i32,
    flags: i32,
    required: bool,
) -> i32 {
    unsafe {
        crate::internal::filesystem::find_image_path_2(
            path, buf, len, flags, required, NULL, true, true, NULL,
        )
    }
}

pub(crate) unsafe extern "C" fn graphics_set_blend_func(graphics: Ptr, source: i32, dest: i32) {
    unsafe {
        crate::graphics::graphics::graphics_set_blend_func(
            graphics,
            source,
            dest,
            GL_ONE,
            GL_ONE_MINUS_SRC_ALPHA,
        )
    }
}

pub(crate) unsafe extern "C" fn load_xml_retryable(doc: Ptr, path: Ptr, kind: Ptr) -> bool {
    unsafe {
        let temp = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let value = temp.create(|p| text::copy(p, kind));
        crate::xml::xml_helper::load_xml_retryable(doc, path, value)
    }
}

pub(crate) unsafe extern "C" fn model_load_obj(model: Ptr, path: Ptr) {
    unsafe {
        let buffer = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let empty = buffer.create(|p| text::empty(p));
        crate::graphics::model::model_load_obj(model, path, MDL_CENTER, empty, ANY_PATH)
    }
}

pub(crate) unsafe extern "C" fn model_load_obj_with_flags(model: Ptr, path: Ptr, flags: i8) {
    unsafe {
        let buffer = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let empty = buffer.create(|p| text::empty(p));
        crate::graphics::model::model_load_obj(model, path, flags, empty, ANY_PATH)
    }
}

pub(crate) unsafe extern "C" fn model_load_obj_with_flags_alternate(
    model: Ptr,
    path: Ptr,
    flags: i8,
    alternate: Ptr,
) {
    unsafe { crate::graphics::model::model_load_obj(model, path, flags, alternate, ANY_PATH) }
}

pub(crate) unsafe extern "C" fn models_load_model(models: Ptr, path: Ptr) -> i32 {
    unsafe {
        let buffer = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let empty = buffer.create(|p| text::empty(p));
        crate::graphics::models::models_load_model(models, path, 0, empty)
    }
}

pub(crate) unsafe extern "C" fn models_load_model_with_flags(
    models: Ptr,
    path: Ptr,
    flags: i8,
) -> i32 {
    unsafe {
        let buffer = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let empty = buffer.create(|p| text::empty(p));
        crate::graphics::models::models_load_model(models, path, flags, empty)
    }
}

pub(crate) unsafe extern "C" fn movement_object_execute(actor: Ptr, script: Ptr) {
    unsafe {
        let temp = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let value = temp.create(|p| text::move_to(p, script));
        crate::objects::movementobject::movement_object_execute(actor, value)
    }
}

pub(crate) unsafe extern "C" fn my_ofstream_open(stream: Ptr, path: Ptr) {
    unsafe { crate::compat::fileio::my_ofstream_open(stream, path, 16) }
}

pub(crate) unsafe extern "C" fn shaders_return_program(shaders: Ptr, name: Ptr) -> i32 {
    unsafe {
        let temp = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let value = temp.create(|p| text::move_to(p, name));
        crate::graphics::shaders::shaders_return_program(shaders, value, 0)
    }
}

pub(crate) unsafe extern "C" fn shaders_return_program_with_optional(
    shaders: Ptr,
    name: Ptr,
    optional: u32,
) -> i32 {
    unsafe {
        let temp = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let value = temp.create(|p| text::move_to(p, name));
        crate::graphics::shaders::shaders_return_program(shaders, value, optional)
    }
}

pub(crate) unsafe extern "C" fn shaders_set_uniform_int(shaders: Ptr, name: Ptr, data: Ptr) {
    unsafe { crate::graphics::shaders::shaders_set_uniform_int(shaders, name, data, 0) }
}

pub(crate) unsafe extern "C" fn shaders_set_uniform_int_2(shaders: Ptr, name: i32, data: Ptr) {
    unsafe { crate::graphics::shaders::shaders_set_uniform_int_2(shaders, name, data, 0) }
}

pub(crate) unsafe extern "C" fn textures_bind_texture(textures: Ptr, texture: Ptr) {
    unsafe { crate::graphics::textures::textures_bind_texture(textures, texture, 0) }
}

pub(crate) unsafe extern "C" fn textures_bind_texture_2(textures: Ptr, texture: Ptr) {
    unsafe { crate::graphics::textures::textures_bind_texture_2(textures, texture, 0) }
}

pub(crate) unsafe extern "C" fn vertex_layout_add(
    layout: Ptr,
    name: Ptr,
    binding: u32,
    components: i32,
) {
    unsafe {
        crate::graphics::graphics::vertex_layout_add(
            layout, name, binding, components, GL_FLOAT, 0, 0,
        )
    }
}
