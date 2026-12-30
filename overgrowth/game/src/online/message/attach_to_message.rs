//! Online/Message/attach_to_message from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: attach_to_message.cpp
//      Developer: Wolfire Games LLC
//    Description:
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

#[rustfmt::skip]
#[path = "bindings/attach_to_message.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text, view, zero_bytes};

const ATTACH_TO_MESSAGE_WEARABLE_SOCKET: usize = 24;
const ATTACH_TO_MESSAGE_BONE_ID: usize = 16;
const ATTACH_TO_MESSAGE_ATTACH: usize = 20;
const ATTACH_TO_MESSAGE_MIRRORED: usize = 21;
const ATTACH_TO_MESSAGE_PARENT_ID: usize = 8;
const ATTACH_TO_MESSAGE_CHILD_ID: usize = 12;
const ATTACH_TO_MESSAGE_EXACT_ENV: usize = 22;
const ATTACH_TO_MESSAGE_ENV_SCALE: usize = 344;
const ATTACH_TO_MESSAGE_ENV_REGION: usize = 356;
const ATTACH_TO_MESSAGE_MATERIAL_TIER: usize = 360;
const ATTACH_TO_MESSAGE_RUNTIME_ITEM: usize = 23;
const ATTACHED_ENV_OBJECT_BONE_CONNECTS: usize = 20;
const ATTACH_TO_MESSAGE_ENV_BONES: usize = 56;
const BONE_CONNECT_BONE_ID: usize = 0;
const BONE_CONNECT_NUM_CONNECTIONS: usize = 4;
const BONE_CONNECT_REL_MAT: usize = 8;
const PEER_CONN_ID: usize = 1;
const RIGGED_OBJECT_ATTACHED_ITEMS: usize = 2512;
const ATTACHED_ITEMS_ITEMS: usize = 0;
const ATTACHED_ITEM_ITEM: usize = 8;
const ITEM_OBJECT_SCRIPT_READER_HOLDING: usize = 89;
const ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE: usize = 96;
const ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_REF: usize = 104;
const ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR: usize = 120;
const ASSET_PATH: usize = 16;
const RIGGED_OBJECT_SKELETON: usize = 2744;
const SKELETON_PHYSICS_BONES: usize = 112;
const RIGGED_OBJECT_CHILDREN: usize = 6120;
const ATTACHED_ENV_OBJECT_DIRECT_PTR: usize = 8;
const ATTACHED_ENV_OBJECT_LEGACY_OBJ_ID: usize = 16;
const ATTACHED_ENV_OBJECT_BONE_CONNECTION_DIRTY: usize = 0;
const OBJECT_OBJ_FILE: usize = 144;
const OBJECT_EXCLUDE_FROM_SAVE: usize = 228;
const OBJECT_EXCLUDE_FROM_UNDO: usize = 227;
const ATTACHMENT_SLOT_TYPE: usize = 12;
const ATTACHMENT_SLOT_MIRRORED: usize = 32;
const ATTACHMENT_SLOT_ATTACHMENT_REF: usize = 16;
const OBJECT_PARENT: usize = 240;
const ITEM_OBJECT: u32 = 32u32;
const MOVEMENT_OBJECT: u32 = 21u32;
const AT_ATTACHMENT: u32 = 2u32;
const WARNING: u32 = 8u32;
const ENV_OBJECT: u32 = 20u32;
const GREY: u32 = 4u32;
const AT_GRIP: u32 = 0u32;
const AT_SHEATHE: u32 = 1u32;

// ArmorProtection::MaterialTier
pub(crate) unsafe extern "C" fn armor_protection_material_tier(name: Ptr, fallback: i32) -> i32 {
    unsafe {
        ffi::armor_protection_lich_material(
            view::characters(name).first,
            view::characters(name).len() as usize,
            fallback,
        )
    }
}

// Receive, socket and exact-attachment sends all use the same defaults.
// The global message pool reuses slots across unrelated message types.
const TYPE_ATTACHMENT: u32 = 2;
const LEVEL_PERSISTENT: i32 = 2;
const ATTACH_BYTES: usize = 368;

unsafe fn defaults(dst: Ptr, parent: i32, child: i32, bone: u32, attach: bool, mirrored: bool) {
    let mut scale = [1.0_f32; 3];
    unsafe {
        init(
            dst,
            parent,
            child,
            bone,
            attach,
            mirrored,
            NULL,
            scale.as_mut_ptr().cast(),
            0,
            false,
            0,
        )
    }
}

pub(crate) unsafe fn socket_init(this: Ptr, parent: i32, child: i32, mirrored: bool, socket: Ptr) {
    unsafe {
        defaults(this, parent, child, TYPE_ATTACHMENT, true, mirrored);
        ffi::basic_string_assign(this.add(ATTACH_TO_MESSAGE_WEARABLE_SOCKET), socket);
    }
}

pub(crate) unsafe fn init(
    this: Ptr,
    parent_id: i32,
    child_id: i32,
    bone_id: u32,
    attach: bool,
    mirrored: bool,
    exact_attachment: Ptr,
    scale: Ptr,
    armor_region: i32,
    runtime_item: bool,
    material_tier: i32,
) {
    unsafe {
        this.write_bytes(0, ATTACH_BYTES);
        this.cast::<bool>().write(true);
        this.add(4).cast::<i32>().write(LEVEL_PERSISTENT);
        crate::text::empty(this.add(ATTACH_TO_MESSAGE_WEARABLE_SOCKET));
        if exact_attachment.is_null() {
            for index in 0..4 {
                crate::math::mat4::mat4_load_identity(
                    this.add(ATTACH_TO_MESSAGE_ENV_BONES + 72 * index + 8),
                );
            }
        }
        *this.add(ATTACH_TO_MESSAGE_BONE_ID).cast::<u32>() = bone_id;
        *this.add(ATTACH_TO_MESSAGE_ATTACH).cast::<bool>() = attach;
        *this.add(ATTACH_TO_MESSAGE_MIRRORED).cast::<bool>() = mirrored;
        *this.add(ATTACH_TO_MESSAGE_PARENT_ID).cast::<i32>() =
            ffi::online_get_original_id(ffi::online_instance(), parent_id);
        *this.add(ATTACH_TO_MESSAGE_CHILD_ID).cast::<i32>() =
            ffi::online_get_original_id(ffi::online_instance(), child_id);
        *this.add(ATTACH_TO_MESSAGE_EXACT_ENV).cast::<bool>() = exact_attachment != NULL;
        view::Components::<3>::load(scale).store(this.add(ATTACH_TO_MESSAGE_ENV_SCALE));
        *this.add(ATTACH_TO_MESSAGE_ENV_REGION).cast::<i32>() = armor_region;
        *this.add(ATTACH_TO_MESSAGE_MATERIAL_TIER).cast::<i32>() = material_tier;
        *this.add(ATTACH_TO_MESSAGE_RUNTIME_ITEM).cast::<bool>() = runtime_item;
        if !exact_attachment.is_null() {
            ffi::std_copy(
                ffi::std_begin(exact_attachment.add(ATTACHED_ENV_OBJECT_BONE_CONNECTS)),
                ffi::std_end(exact_attachment.add(ATTACHED_ENV_OBJECT_BONE_CONNECTS)),
                this.add(ATTACH_TO_MESSAGE_ENV_BONES),
            );
        }
    }
}

// Typed view of the message slot. The owner constructs and retires
// the in-place socket string at its final address.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct Bone {
    id: i32,
    count: i32,
    matrix: [f32; 16],
}
#[repr(C)]
struct Attachment {
    header: [u8; 8],
    parent: i32,
    child: i32,
    bone: u32,
    attach: bool,
    mirrored: bool,
    exact_env: bool,
    runtime_item: bool,
    socket: crate::EngineText,
    bones: [Bone; 4],
    scale: [f32; 3],
    region: i32,
    material: i32,
}
const _: () = {
    assert!(size_of::<Attachment>() == ATTACH_BYTES);
    assert!(size_of::<Bone>() == 72);
    assert!(std::mem::offset_of!(Attachment, socket) == ATTACH_TO_MESSAGE_WEARABLE_SOCKET);
    assert!(std::mem::offset_of!(Attachment, bones) == ATTACH_TO_MESSAGE_ENV_BONES);
    assert!(std::mem::offset_of!(Attachment, scale) == ATTACH_TO_MESSAGE_ENV_SCALE);
    assert!(std::mem::offset_of!(Attachment, material) == ATTACH_TO_MESSAGE_MATERIAL_TIER);
};

const BONE_KEYS: [[&std::ffi::CStr; 3]; 4] = [
    [c"env0b", c"env0n", c"env0m"],
    [c"env1b", c"env1n", c"env1m"],
    [c"env2b", c"env2n", c"env2m"],
    [c"env3b", c"env3n", c"env3m"],
];

fn write_bones(out: &mut super::wire::Writer, bones: &[Bone; 4]) {
    for (bone, [id, n, matrix]) in bones.iter().zip(BONE_KEYS) {
        out.set(id, bone.id);
        out.set(n, bone.count);
        out.floats(matrix, &bone.matrix);
    }
}
fn read_bones(data: super::wire::Reader<'_>) -> Option<[Bone; 4]> {
    let mut out = [Bone::default(); 4];
    for (bone, [id, n, matrix]) in out.iter_mut().zip(BONE_KEYS) {
        bone.id = data.get(id)?;
        bone.count = data.get(n)?;
        bone.matrix = data.list(matrix)?.floats()?;
    }
    Some(out)
}

pub(crate) unsafe fn attach_to_message_serialize(object: Ptr) -> super::wire::Writer {
    let a = unsafe { &*object.cast::<Attachment>() };
    let mut out = super::wire::Writer::object();
    out.set(c"parent_id", a.parent);
    out.set(c"child_id", a.child);
    out.set(c"bone_id", a.bone);
    out.set(c"attach", a.attach);
    out.set(c"mirrored", a.mirrored);
    if a.runtime_item {
        out.set(c"runtime_item", true);
    }
    if !a.socket.bytes().is_empty() {
        out.text(c"wearable_socket", a.socket.bytes());
    }
    if a.exact_env {
        out.floats(c"env_scale", &a.scale);
        out.set(c"env_region", a.region);
        if a.material != 0 {
            out.set(c"material_tier", a.material);
        }
        write_bones(&mut out, &a.bones);
    }
    out
}

pub(crate) unsafe fn attach_to_message_deserialize(object: Ptr, data: super::wire::Reader<'_>) {
    let a = unsafe { &mut *object.cast::<Attachment>() };
    a.parent = data.get(c"parent_id").unwrap_or_default();
    a.child = data.get(c"child_id").unwrap_or_default();
    a.bone = data.get(c"bone_id").unwrap_or_default();
    a.attach = data.get(c"attach").unwrap_or_default();
    a.mirrored = data.get(c"mirrored").unwrap_or_default();
    a.runtime_item = data.get(c"runtime_item").unwrap_or_default();
    a.socket
        .set(data.text(c"wearable_socket").unwrap_or_default());
    a.exact_env = false;
    a.region = 0;
    a.material = 0;
    // Commit the transform only if all four connections decoded.
    if let Some(scale) = data.list(c"env_scale").and_then(|s| s.floats())
        && let Some(bones) = read_bones(data)
    {
        a.scale = scale;
        a.bones = bones;
        a.region = data.get(c"env_region").unwrap_or_default();
        a.material = data.get(c"material_tier").unwrap_or_default();
        a.exact_env = true;
    }
}

#[test]
fn attachment_transforms_require_all_bones_in_native_matrix_order() {
    let bones = std::array::from_fn(|i| Bone {
        id: i as i32 - 1,
        count: i as i32,
        matrix: std::array::from_fn(|j| (i * 16 + j) as f32 - 11.25),
    });
    let mut writer = super::wire::Writer::object();
    write_bones(&mut writer, &bones);
    let body = writer.reader();
    assert_eq!(
        body.list(c"env2m").unwrap().floats::<16>(),
        Some(bones[2].matrix)
    );
    assert_eq!(read_bones(body), Some(bones));
    let mut writer = super::wire::Writer::object();
    for [id, n, m] in BONE_KEYS {
        writer.set(id, -1);
        writer.set(n, 2);
        writer.floats(m, &[1.; 15]);
    }
    assert_eq!(read_bones(writer.reader()), None);
}

// OnlineMessages::AttachToMessage::Execute
pub(crate) unsafe extern "C" fn attach_to_message_execute(ref_value: Ptr, object: Ptr, from: u8) {
    unsafe {
        let t: Ptr = object;
        let parent_object_id: i32 = ffi::online_get_object_id(
            ffi::online_instance(),
            *t.add(ATTACH_TO_MESSAGE_PARENT_ID).cast::<i32>(),
        );
        let child_object_id: i32 = ffi::online_get_object_id(
            ffi::online_instance(),
            *t.add(ATTACH_TO_MESSAGE_CHILD_ID).cast::<i32>(),
        );
        if (ffi::online_get_original_id(ffi::online_instance(), child_object_id)
            != *t.add(ATTACH_TO_MESSAGE_CHILD_ID).cast::<i32>())
            || (ffi::online_get_original_id(ffi::online_instance(), parent_object_id)
                != *t.add(ATTACH_TO_MESSAGE_PARENT_ID).cast::<i32>())
        {
            return;
        }
        if !(ffi::online_peer_may_change(ffi::online_instance(), from, parent_object_id)) {
            return;
        }
        let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if graph == NULL {
            return;
        }
        // We need to make sure that we actually know what objects
        // the sender is referencing
        let parent: Ptr = ffi::scene_graph_get_object_from_id(graph, parent_object_id);
        let child: Ptr = ffi::scene_graph_get_object_from_id(graph, child_object_id);
        let online: Ptr = ffi::online_instance();
        if (*t.add(ATTACH_TO_MESSAGE_EXACT_ENV).cast::<bool>()
            || *t.add(ATTACH_TO_MESSAGE_RUNTIME_ITEM).cast::<bool>())
            && ffi::online_is_hosting(online)
        {
            return;
        }
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (ffi::online_is_hosting(online) && !child.is_null())
                && (ffi::script_params_has_param(
                    ffi::object_get_script_params(child),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Progression Armor Region"));
                    }),
                ) || ffi::script_params_has_param(
                    ffi::object_get_script_params(child),
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Campaign Armor Region"));
                    }),
                ))
        } {
            return;
        }
        // Overgrowth Online: the host decides who holds an item. A client grabbing
        // one that is already in someone else's hand here gets told who has it.
        if ((((ffi::online_is_hosting(online) && (parent != NULL)) && (child != NULL))
            && *t.add(ATTACH_TO_MESSAGE_ATTACH).cast::<bool>())
            && ((ffi::object_get_type(child) as i32) == (ITEM_OBJECT as i32)))
            && ((ffi::object_get_type(parent) as i32) == (MOVEMENT_OBJECT as i32))
        {
            let holder: i32 = ffi::item_object_held_by_whom(child);
            let peer: Ptr = ffi::online_get_peer_from_id(online, from);
            if ((holder != 1i32.wrapping_neg()) && (holder != parent_object_id)) && (peer != NULL) {
                ffi::online_send_to(
                    online,
                    *peer.add(PEER_CONN_ID).cast::<u8>(),
                    parent_object_id,
                    child_object_id,
                    0i32,
                    false,
                    false,
                );
                let owner: Ptr = ffi::scene_graph_get_object_from_id(graph, holder);
                if !owner.is_null()
                    && ((ffi::object_get_type(owner) as i32) == (MOVEMENT_OBJECT as i32))
                {
                    {
                        let range4: Ptr = ffi::movement_object_rigged_object(owner)
                            .add(RIGGED_OBJECT_ATTACHED_ITEMS)
                            .add(ATTACHED_ITEMS_ITEMS);
                        let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin4 = begin4_storage.create(|dst| {
                            ffi::list_begin(dst, range4);
                        });
                        let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end4 = end4_storage.create(|dst| {
                            ffi::list_end(dst, range4);
                        });
                        'cycle_1: while ffi::std_different(begin4, end4) {
                            'body_1: {
                                let attachment: Ptr = ffi::list_iterator_star(begin4);
                                {
                                    let worn: Ptr = attachment.add(ATTACHED_ITEM_ITEM);
                                    if !(*worn
                                        .add(ITEM_OBJECT_SCRIPT_READER_HOLDING)
                                        .cast::<bool>())
                                        || (ffi::item_object_script_reader_get_attached(worn)
                                            != child)
                                    {
                                        break 'body_1;
                                    }
                                    if ((*worn
                                        .add(ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE)
                                        .cast::<u32>()
                                        as i32)
                                        == (AT_ATTACHMENT as i32))
                                        && ffi::asset_ref_valid(
                                            worn.add(ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_REF),
                                        )
                                    {
                                        {
                                            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::online_send_to_2(
                                                online,
                                                 *peer.add(PEER_CONN_ID).cast::<u8>(),
                                                 holder,
                                                 child_object_id,
                                                 *worn.add(ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR).cast::<bool>(),
                                                 tmp_3.create(|dst|{
                                                    ffi::init_basic_string_2(
                                                        dst,
                                                         (ffi::asset_ref_get(worn.add(ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_REF))).add(ASSET_PATH)
                                                    );
                                                })
                                            );
                                        }
                                    } else {
                                        ffi::online_send_to_3(
                                            online,
                                            *peer.add(PEER_CONN_ID).cast::<u8>(),
                                            holder,
                                            child_object_id,
                                            *worn
                                                .add(ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE)
                                                .cast::<u32>(),
                                            true,
                                            *worn
                                                .add(ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR)
                                                .cast::<bool>(),
                                        );
                                    }
                                    break 'cycle_1;
                                }
                            }
                            ffi::list_iterator_next(begin4);
                        }
                    }
                }
                return;
            }
        }
        if ffi::online_is_hosting(online) {
            ffi::online_relay_from_peer(online, ref_value, from);
        }
        // Overgrowth Online: an item goes on a character only. An id this machine
        // doesn't know falls back to a local object with the same number (often
        // not a character): casting that crashed in AvailableItemSlots
        if (((parent != NULL) && (child != NULL))
            && ((ffi::object_get_type(child) as i32) == (ITEM_OBJECT as i32)))
            && ((ffi::object_get_type(parent) as i32) != (MOVEMENT_OBJECT as i32))
        {
            {
                crate::logging::Line::new(WARNING, b"__", b"shop_attachment.cpp", 192)
                    .bytes(b"Overgrowth Online: item ")
                    .number((child_object_id) as i32)
                    .bytes(b" attached to object ")
                    .number((parent_object_id) as i32)
                    .bytes(b", not a character here (an unknown id): ignored")
                    .newline();
            }
            return;
        }
        if (parent != NULL) && (child != NULL) {
            if *t.add(ATTACH_TO_MESSAGE_EXACT_ENV).cast::<bool>() {
                if (((ffi::object_get_type(parent) as i32) != (MOVEMENT_OBJECT as i32))
                    || ((ffi::object_get_type(child) as i32) != (ENV_OBJECT as i32)))
                    || ffi::online_is_hosting(online)
                {
                    return;
                }
                let rigged: Ptr = ffi::movement_object_rigged_object(parent);
                let mut connections: i32 = 0i32;
                if (((*t.add(ATTACH_TO_MESSAGE_ENV_REGION).cast::<i32>() < 0i32)
                    || (*t.add(ATTACH_TO_MESSAGE_ENV_REGION).cast::<i32>() > 511i32))
                    || (*t.add(ATTACH_TO_MESSAGE_MATERIAL_TIER).cast::<i32>() < 0i32))
                    || (*t.add(ATTACH_TO_MESSAGE_MATERIAL_TIER).cast::<i32>() > (GREY as i32))
                {
                    return;
                }
                {
                    let mut k: i32 = 0i32;
                    while k < 3i32 {
                        {
                            if (!(ffi::std_isfinite(
                                *(t.add(ATTACH_TO_MESSAGE_ENV_SCALE)
                                    .wrapping_offset((k as isize).wrapping_mul(4)))
                                .cast::<f32>(),
                            )) || (ffi::std_fabs(
                                *(t.add(ATTACH_TO_MESSAGE_ENV_SCALE)
                                    .wrapping_offset((k as isize).wrapping_mul(4)))
                                .cast::<f32>(),
                            ) < 0.001_f32))
                                || (ffi::std_fabs(
                                    *(t.add(ATTACH_TO_MESSAGE_ENV_SCALE)
                                        .wrapping_offset((k as isize).wrapping_mul(4)))
                                    .cast::<f32>(),
                                ) > 10_f32)
                            {
                                return;
                            }
                        }
                        k = k.wrapping_add(1i32);
                    }
                }
                {
                    let range3: Ptr = t.add(ATTACH_TO_MESSAGE_ENV_BONES);
                    let mut begin3: Ptr = range3;
                    let end3: Ptr = ffi::array_end(range3);
                    while begin3 != end3 {
                        {
                            let bone: Ptr = begin3;
                            {
                                if ((*bone.add(BONE_CONNECT_NUM_CONNECTIONS).cast::<i32>() < 0i32)
                                    || (*bone.add(BONE_CONNECT_NUM_CONNECTIONS).cast::<i32>()
                                        > 16i32))
                                    || ((*bone.add(BONE_CONNECT_NUM_CONNECTIONS).cast::<i32>()
                                        != 0i32)
                                        && ((*bone.add(BONE_CONNECT_BONE_ID).cast::<i32>() < 0i32)
                                            || (((*bone.add(BONE_CONNECT_BONE_ID).cast::<i32>()
                                                as u32)
                                                as u64)
                                                >= view::elements::<112>(
                                                    rigged
                                                        .add(RIGGED_OBJECT_SKELETON)
                                                        .add(SKELETON_PHYSICS_BONES),
                                                )
                                                .len())))
                                {
                                    return;
                                }
                                {
                                    let mut k_2: i32 = 0i32;
                                    while k_2 < 16i32 {
                                        {
                                            if !(ffi::std_isfinite(
                                                *(ffi::mat4_at(
                                                    bone.add(BONE_CONNECT_REL_MAT),
                                                    k_2,
                                                ))
                                                .cast::<f32>(),
                                            )) {
                                                return;
                                            }
                                        }
                                        k_2 = k_2.wrapping_add(1i32);
                                    }
                                }
                                connections = connections.wrapping_add(
                                    *bone.add(BONE_CONNECT_NUM_CONNECTIONS).cast::<i32>(),
                                );
                            }
                        }
                        begin3 = begin3.wrapping_offset((1i32 as isize) * 72);
                    }
                }
                if !(connections != 0i32) {
                    return;
                }
                let found_storage = std::pin::pin!(Storage::<8>::new(None));
                let found = {
                    let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                    found_storage.create(|dst| {
                        ffi::std_find_if(
                            dst,
                            tmp_5.create(|dst| {
                                view::set_pointer(
                                    dst,
                                    view::elements::<312>(rigged.add(RIGGED_OBJECT_CHILDREN)).first,
                                );
                            }),
                            tmp_6.create(|dst| {
                                view::set_pointer(
                                    dst,
                                    view::elements::<312>(rigged.add(RIGGED_OBJECT_CHILDREN)).last,
                                );
                            }),
                            tmp_7.create(|dst| {
                                {
                                    zero_bytes(dst, 8);
                                    *dst.add(0).cast::<Ptr>() = child;
                                };
                            }),
                        );
                    })
                };
                if {
                    let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                    view::cursor(found)
                        == view::cursor(tmp_8.create(|dst| {
                            view::set_pointer(
                                dst,
                                view::elements::<312>(rigged.add(RIGGED_OBJECT_CHILDREN)).last,
                            );
                        }))
                } {
                    ffi::vector_emplace_back(rigged.add(RIGGED_OBJECT_CHILDREN));
                    {
                        let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::normal_iterator_assign(
                            found,
                            tmp_10.create(|dst| {
                                view::set_pointer(
                                    dst,
                                    view::cursor(tmp_9.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<312>(
                                                rigged.add(RIGGED_OBJECT_CHILDREN),
                                            )
                                            .last,
                                        );
                                    }))
                                    .wrapping_offset(((1i32 as i64) as isize).wrapping_mul(-312)),
                                );
                            }),
                        );
                    }
                }
                *view::cursor(found)
                    .add(ATTACHED_ENV_OBJECT_DIRECT_PTR)
                    .cast::<Ptr>() = child;
                *view::cursor(found)
                    .add(ATTACHED_ENV_OBJECT_LEGACY_OBJ_ID)
                    .cast::<i32>() = ffi::object_get_id(child);
                *view::cursor(found)
                    .add(ATTACHED_ENV_OBJECT_BONE_CONNECTION_DIRTY)
                    .cast::<bool>() = false;
                ffi::std_copy_2(
                    t.add(ATTACH_TO_MESSAGE_ENV_BONES),
                    ffi::array_end(t.add(ATTACH_TO_MESSAGE_ENV_BONES)),
                    ffi::std_begin_2(view::cursor(found).add(ATTACHED_ENV_OBJECT_BONE_CONNECTS)),
                );
                ffi::object_set_scale(child, t.add(ATTACH_TO_MESSAGE_ENV_SCALE));
                ffi::object_set_parent(child, parent);
                ffi::object_set_collision_enabled(child, false);
                if *t.add(ATTACH_TO_MESSAGE_ENV_REGION).cast::<i32>() != 0i32 {
                    let provenance_storage =
                        std::pin::pin!(Storage::<88>::new(Some(ffi::drop_script_param)));
                    let provenance = provenance_storage.create(|dst| {
                        ffi::init_script_param(dst);
                    });
                    ffi::script_param_set_int(
                        provenance,
                        *t.add(ATTACH_TO_MESSAGE_ENV_REGION).cast::<i32>(),
                    );
                    {
                        let tmp_11 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_12 =
                            std::pin::pin!(Storage::<88>::new(Some(ffi::drop_script_param)));
                        ffi::script_params_insert_script_param(
                            ffi::object_get_script_params(child),
                            tmp_11.create(|dst| {
                                ffi::init_basic_string(
                                    dst,
                                    if *t.add(ATTACH_TO_MESSAGE_MATERIAL_TIER).cast::<i32>() != 0i32
                                    {
                                        c_text(c"Progression Armor Region")
                                    } else {
                                        c_text(c"Campaign Armor Region")
                                    },
                                );
                            }),
                            tmp_12.create(|dst| {
                                ffi::init_script_param_2(dst, provenance);
                            }),
                        );
                    }
                }
                if *t.add(ATTACH_TO_MESSAGE_ENV_REGION).cast::<i32>() != 0i32 {
                    ffi::armor_protection_apply_material(
                        child,
                        if *t.add(ATTACH_TO_MESSAGE_MATERIAL_TIER).cast::<i32>() != 0i32 {
                            *t.add(ATTACH_TO_MESSAGE_MATERIAL_TIER).cast::<i32>()
                        } else {
                            ffi::armor_protection_material_tier(child.add(OBJECT_OBJ_FILE))
                        },
                    );
                }
                *child.add(OBJECT_EXCLUDE_FROM_SAVE).cast::<bool>() = true;
                *child.add(OBJECT_EXCLUDE_FROM_UNDO).cast::<bool>() = true;
                return;
            }
            if *t.add(ATTACH_TO_MESSAGE_ATTACH).cast::<bool>() {
                ffi::object_set_parent(child, parent);
                if (ffi::object_get_type(child) as i32) == (ITEM_OBJECT as i32) {
                    let item_object: Ptr = child;
                    let movement_object: Ptr = parent;
                    if *t.add(ATTACH_TO_MESSAGE_RUNTIME_ITEM).cast::<bool>() {
                        // Runtime loot is not an editor starting-loadout link.
                        // Resetting/rehosting must not take it back from a human.
                        if (*t.add(ATTACH_TO_MESSAGE_BONE_ID).cast::<u32>() != AT_GRIP)
                            && (*t.add(ATTACH_TO_MESSAGE_BONE_ID).cast::<u32>() != AT_SHEATHE)
                        {
                            return;
                        }
                        ffi::movement_object_attach_item_to_slot(
                            movement_object,
                            ffi::object_get_id(item_object),
                            *t.add(ATTACH_TO_MESSAGE_BONE_ID).cast::<u32>(),
                            *t.add(ATTACH_TO_MESSAGE_MIRRORED).cast::<bool>(),
                        );
                        {
                            let tmp_13 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_14 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_15 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_16 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_17 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_18 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_19 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_20 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::movement_object_execute(
                                movement_object,
                                 tmp_20.create(|dst|{
                                    ffi::std_add_3(
                                        dst,
                                         tmp_19.create(|dst|{
                                            ffi::std_add_3(
                                                dst,
                                                 tmp_18.create(|dst|{
                                                    ffi::std_add_3(
                                                        dst,
                                                         tmp_17.create(|dst|{
                                                            ffi::std_add_4(
                                                                dst,
                                                                 tmp_15.create(|dst|{
                                                                    ffi::std_add_3(
                                                                        dst,
                                                                         tmp_14.create(|dst|{
                                                                            ffi::std_add(
                                                                                dst,
                                                                                 c_text(c"HandleEditorAttachment("),
                                                                                 tmp_13.create(|dst|{
                                                                                    ffi::std_to_string_2(dst, ffi::object_get_id(item_object));
                                                                                })
                                                                            );
                                                                        }),
                                                                         c_text(c",")
                                                                    );
                                                                }),
                                                                 tmp_16.create(|dst|{
                                                                    ffi::std_to_string(dst, *t.add(ATTACH_TO_MESSAGE_BONE_ID).cast::<u32>());
                                                                })
                                                            );
                                                        }),
                                                         c_text(c",")
                                                    );
                                                }),
                                                 if *t.add(ATTACH_TO_MESSAGE_MIRRORED).cast::<bool>() {c_text(c"true")} else {c_text(c"false")}
                                            );
                                        }),
                                         c_text(c");")
                                    );
                                })
                            );
                        }
                        return;
                    }
                    let attachment_slots_storage =
                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_list)));
                    let attachment_slots = attachment_slots_storage.create(|dst| {
                        ffi::init_list(dst);
                    });
                    ffi::rigged_object_available_item_slots(
                        ffi::movement_object_rigged_object(movement_object),
                        ffi::item_object_item_ref(item_object),
                        attachment_slots,
                    );
                    {
                        let range4_2: Ptr = attachment_slots;
                        let begin4_2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin4_2 = begin4_2_storage.create(|dst| {
                            ffi::list_begin_2(dst, range4_2);
                        });
                        let end4_2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end4_2 = end4_2_storage.create(|dst| {
                            ffi::list_end_2(dst, range4_2);
                        });
                        'cycle_5: while ffi::std_different_2(begin4_2, end4_2) {
                            'body_5: {
                                let slot_2: Ptr = ffi::list_iterator_star_2(begin4_2);
                                {
                                    if ((*slot_2.add(ATTACHMENT_SLOT_TYPE).cast::<u32>() as i32)
                                        == (*t.add(ATTACH_TO_MESSAGE_BONE_ID).cast::<u32>() as i32))
                                        && ((*slot_2.add(ATTACHMENT_SLOT_MIRRORED).cast::<bool>()
                                            as i32)
                                            == (*t.add(ATTACH_TO_MESSAGE_MIRRORED).cast::<bool>()
                                                as i32))
                                    {
                                        // Multiple wearable sockets have the same type and side.
                                        if ((*slot_2.add(ATTACHMENT_SLOT_TYPE).cast::<u32>()
                                            as i32)
                                            == (AT_ATTACHMENT as i32))
                                            && (!(ffi::asset_ref_valid(
                                                slot_2.add(ATTACHMENT_SLOT_ATTACHMENT_REF),
                                            )) || ffi::std_different_3(
                                                (ffi::asset_ref_get(
                                                    slot_2.add(ATTACHMENT_SLOT_ATTACHMENT_REF),
                                                ))
                                                .add(ASSET_PATH),
                                                t.add(ATTACH_TO_MESSAGE_WEARABLE_SOCKET),
                                            ))
                                        {
                                            break 'body_5;
                                        }
                                        ffi::movement_object_attach_item_to_slot_editor(
                                            movement_object,
                                            ffi::object_get_id(item_object),
                                            *slot_2.add(ATTACHMENT_SLOT_TYPE).cast::<u32>(),
                                            *slot_2.add(ATTACHMENT_SLOT_MIRRORED).cast::<bool>(),
                                            slot_2.add(ATTACHMENT_SLOT_ATTACHMENT_REF),
                                            true,
                                        );
                                        break 'cycle_5;
                                    }
                                }
                            }
                            ffi::list_iterator_next_2(begin4_2);
                        }
                    }
                } else {
                    if (ffi::object_get_type(parent) as i32) == (MOVEMENT_OBJECT as i32) {
                        let mov: Ptr = parent;
                        let rigged_2: Ptr = ffi::movement_object_rigged_object(mov);
                        // this is copied and pasted from the "original code" -rewrite so that it does not default construct inside the vector
                        ffi::vector_resize(
                            rigged_2.add(RIGGED_OBJECT_CHILDREN),
                            (view::elements::<312>(rigged_2.add(RIGGED_OBJECT_CHILDREN)).len())
                                .wrapping_add(1i32 as u64),
                        );
                        // dummy data
                        let attached_env_object: Ptr =
                            view::elements::<312>(rigged_2.add(RIGGED_OBJECT_CHILDREN)).back();
                        *attached_env_object
                            .add(ATTACHED_ENV_OBJECT_BONE_CONNECTION_DIRTY)
                            .cast::<bool>() = true;
                        *attached_env_object
                            .add(ATTACHED_ENV_OBJECT_DIRECT_PTR)
                            .cast::<Ptr>() = child;
                        *attached_env_object
                            .add(ATTACHED_ENV_OBJECT_BONE_CONNECTS)
                            .add(BONE_CONNECT_BONE_ID)
                            .cast::<i32>() = *t.add(ATTACH_TO_MESSAGE_BONE_ID).cast::<u32>() as i32;
                        *attached_env_object
                            .add(ATTACHED_ENV_OBJECT_BONE_CONNECTS)
                            .add(BONE_CONNECT_NUM_CONNECTIONS)
                            .cast::<i32>() = 1i32;
                    }
                }
            } else {
                if (ffi::object_get_type(child) as i32) == (ITEM_OBJECT as i32) {
                    if *t.add(ATTACH_TO_MESSAGE_RUNTIME_ITEM).cast::<bool>()
                        && ((ffi::object_get_type(parent) as i32) == (MOVEMENT_OBJECT as i32))
                    {
                        // A shop loadout can temporarily replace an authored
                        // starter. Preserve its editor link for checkpoint resets.
                        let actor: Ptr = parent;
                        ffi::movement_object_network_detach_item(actor, ffi::object_get_id(child));
                        {
                            let tmp_21 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_22 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_23 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::movement_object_execute(
                                actor,
                                tmp_23.create(|dst| {
                                    ffi::std_add_3(
                                        dst,
                                        tmp_22.create(|dst| {
                                            ffi::std_add(
                                                dst,
                                                c_text(c"NotifyItemDetach("),
                                                tmp_21.create(|dst| {
                                                    ffi::std_to_string_2(
                                                        dst,
                                                        ffi::object_get_id(child),
                                                    );
                                                }),
                                            );
                                        }),
                                        c_text(c");"),
                                    );
                                }),
                            );
                        }
                        if *child.add(OBJECT_PARENT).cast::<Ptr>() == parent {
                            ffi::object_set_parent(child, NULL);
                        }
                        let item: Ptr = child;
                        {
                            let tmp_24 = std::pin::pin!(Storage::<64>::new(None));
                            ffi::item_object_set_physics_transform(
                                item,
                                tmp_24.create(|dst| {
                                    ffi::item_object_get_physics_transform(dst, item);
                                }),
                            );
                        }
                    } else {
                        ffi::object_disconnect(parent, child, true, false);
                    }
                } else {
                    ffi::object_child_lost(parent, child);
                }
            }
        }
    }
}
pub(crate) unsafe extern "C" fn attach_to_message_execute_callback(
    environment: Ptr,
    a: Ptr,
) -> bool {
    unsafe {
        let child = environment.add(0);
        *a.add(ATTACHED_ENV_OBJECT_DIRECT_PTR).cast::<Ptr>() == *child.cast::<Ptr>()
    }
}

// OnlineMessages::AttachToMessage::Construct
pub(crate) unsafe extern "C" fn attach_to_message_construct(mem: Ptr) -> Ptr {
    unsafe {
        defaults(mem, 0, 0, 0, false, false);
    }
    mem
}

// OnlineMessages::AttachToMessage::Destroy
pub(crate) unsafe extern "C" fn attach_to_message_destroy(object: Ptr) {
    unsafe {
        let t: Ptr = object;
        ffi::attach_to_message_attach_to_message(t);
    }
}
