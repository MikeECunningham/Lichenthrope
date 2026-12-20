//! Altered Rust implementation of AngelScript 2.32 as_scriptnode.cpp.
//! Copyright Andreas Jonsson. See ../LICENSE for the original notice.
#![allow(
    unused_mut,
    unused_unsafe,
    unused_labels,
    unused_imports,
    unused_parens,
    unused_variables,
    unused_assignments,
    unused_must_use,
    path_statements
)]
use super::*;
const AS_C_SCRIPT_NODE_NODE_TYPE: usize = 0;
const AS_C_SCRIPT_NODE_TOKEN_TYPE: usize = 4;
const AS_C_SCRIPT_NODE_TOKEN_POS: usize = 8;
const AS_C_SCRIPT_NODE_TOKEN_LENGTH: usize = 16;
const AS_C_SCRIPT_NODE_PARENT: usize = 24;
const AS_C_SCRIPT_NODE_NEXT: usize = 32;
const AS_C_SCRIPT_NODE_PREV: usize = 40;
const AS_C_SCRIPT_NODE_FIRST_CHILD: usize = 48;
const AS_C_SCRIPT_NODE_LAST_CHILD: usize = 56;
const AS_C_SCRIPT_ENGINE_MEMORY_MGR: usize = 16;
const S_TOKEN_TYPE: usize = 0;
const TT_UNRECOGNIZED_TOKEN: u32 = 0u32;
#[unsafe(export_name = "_ZN13asCScriptNodeC2E11eScriptNode")]
unsafe extern "C" fn init_base(this: Ptr, kind: u32) {
    unsafe { init(this, kind) }
}

#[unsafe(export_name = "_ZN13asCScriptNodeC1E11eScriptNode")]
unsafe extern "C" fn init(this: Ptr, type_value: u32) {
    unsafe {
        *this.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>() = type_value;
        *this.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() = TT_UNRECOGNIZED_TOKEN;
        *this.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() = (0i32 as u64);
        *this.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>() = (0i32 as u64);
        *this.add(AS_C_SCRIPT_NODE_PARENT).cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_SCRIPT_NODE_PREV).cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_SCRIPT_NODE_LAST_CHILD).cast::<Ptr>() = null_mut::<u8>();
    }
}

// asCScriptNode::Destroy
#[unsafe(export_name = "_ZN13asCScriptNode7DestroyEP15asCScriptEngine")]
pub(crate) unsafe extern "C" fn as_c_script_node_destroy(this: Ptr, mut engine: Ptr) {
    unsafe {
        // Destroy all children
        let mut node: Ptr = *this.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>();
        let mut nxt: Ptr = null_mut::<u8>();
        while (!node.is_null()) {
            nxt = *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            self::as_c_script_node_destroy(node, engine);
            node = nxt;
        }
        // Return the memory to the memory manager
        super::as_memory::free_node(engine.add(AS_C_SCRIPT_ENGINE_MEMORY_MGR), this);
    }
}

// asCScriptNode::CreateCopy
#[unsafe(export_name = "_ZN13asCScriptNode10CreateCopyEP15asCScriptEngine")]
pub(crate) unsafe extern "C" fn as_c_script_node_create_copy(this: Ptr, mut engine: Ptr) -> Ptr {
    unsafe {
        let mut ptr_2: Ptr =
            super::as_memory::alloc_node(engine.add(AS_C_SCRIPT_ENGINE_MEMORY_MGR));
        if ptr_2.is_null() {
            // Out of memory
            return null_mut::<u8>();
        }
        {
            let placement = ptr_2;
            init(
                placement,
                *this.add(AS_C_SCRIPT_NODE_NODE_TYPE).cast::<u32>(),
            );
            placement
        };
        let mut node: Ptr = ptr_2;
        *node.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>() =
            *this.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>();
        *node.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() =
            *this.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>();
        *node.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() =
            *this.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>();
        let mut child: Ptr = *this.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>();
        while (!child.is_null()) {
            self::as_c_script_node_add_child_last(
                node,
                self::as_c_script_node_create_copy(child, engine),
            );
            child = *child.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        }
        node
    }
}

// asCScriptNode::SetToken
#[unsafe(export_name = "_ZN13asCScriptNode8SetTokenEP6sToken")]
pub(crate) unsafe extern "C" fn as_c_script_node_set_token(this: Ptr, mut token: Ptr) {
    unsafe {
        *this.add(AS_C_SCRIPT_NODE_TOKEN_TYPE).cast::<u32>() =
            *token.add(S_TOKEN_TYPE).cast::<u32>();
    }
}

// asCScriptNode::UpdateSourcePos
#[unsafe(export_name = "_ZN13asCScriptNode15UpdateSourcePosEmm")]
pub(crate) unsafe extern "C" fn as_c_script_node_update_source_pos(
    this: Ptr,
    mut pos: u64,
    mut length: u64,
) {
    unsafe {
        if ((pos == (0i32 as u64)) && (length == (0i32 as u64))) {
            return;
        }
        if ((*this.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() == (0i32 as u64))
            && (*this.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>() == (0i32 as u64)))
        {
            *this.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() = pos;
            *this.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>() = length;
        } else {
            if (*this.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() > pos) {
                *this.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>() =
                    ((*this.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>())
                        .wrapping_add(*this.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>()))
                    .wrapping_sub(pos);
                *this.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>() = pos;
            }
            if (pos.wrapping_add(length)
                > (*this.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>())
                    .wrapping_add(*this.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>()))
            {
                *this.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>() = pos
                    .wrapping_add(length)
                    .wrapping_sub(*this.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>());
            }
        }
    }
}

// asCScriptNode::AddChildLast
#[unsafe(export_name = "_ZN13asCScriptNode12AddChildLastEPS_")]
pub(crate) unsafe extern "C" fn as_c_script_node_add_child_last(this: Ptr, mut node: Ptr) {
    unsafe {
        // We might get a null pointer if the parser encounter an out-of-memory situation
        if node.is_null() {
            return;
        }
        if (!(*this.add(AS_C_SCRIPT_NODE_LAST_CHILD).cast::<Ptr>()).is_null()) {
            *((*this.add(AS_C_SCRIPT_NODE_LAST_CHILD).cast::<Ptr>()).add(AS_C_SCRIPT_NODE_NEXT))
                .cast::<Ptr>() = node;
            *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>() = null_mut::<u8>();
            *node.add(AS_C_SCRIPT_NODE_PREV).cast::<Ptr>() =
                *this.add(AS_C_SCRIPT_NODE_LAST_CHILD).cast::<Ptr>();
            *node.add(AS_C_SCRIPT_NODE_PARENT).cast::<Ptr>() = this;
            *this.add(AS_C_SCRIPT_NODE_LAST_CHILD).cast::<Ptr>() = node;
        } else {
            *this.add(AS_C_SCRIPT_NODE_FIRST_CHILD).cast::<Ptr>() = node;
            *this.add(AS_C_SCRIPT_NODE_LAST_CHILD).cast::<Ptr>() = node;
            *node.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>() = null_mut::<u8>();
            *node.add(AS_C_SCRIPT_NODE_PREV).cast::<Ptr>() = null_mut::<u8>();
            *node.add(AS_C_SCRIPT_NODE_PARENT).cast::<Ptr>() = this;
        }
        self::as_c_script_node_update_source_pos(
            this,
            *node.add(AS_C_SCRIPT_NODE_TOKEN_POS).cast::<u64>(),
            *node.add(AS_C_SCRIPT_NODE_TOKEN_LENGTH).cast::<u64>(),
        );
    }
}

// asCScriptNode::DisconnectParent
#[unsafe(export_name = "_ZN13asCScriptNode16DisconnectParentEv")]
pub(crate) unsafe extern "C" fn as_c_script_node_disconnect_parent(this: Ptr) {
    unsafe {
        if (!(*this.add(AS_C_SCRIPT_NODE_PARENT).cast::<Ptr>()).is_null()) {
            if (*((*this.add(AS_C_SCRIPT_NODE_PARENT).cast::<Ptr>())
                .add(AS_C_SCRIPT_NODE_FIRST_CHILD))
            .cast::<Ptr>()
                == this)
            {
                *((*this.add(AS_C_SCRIPT_NODE_PARENT).cast::<Ptr>())
                    .add(AS_C_SCRIPT_NODE_FIRST_CHILD))
                .cast::<Ptr>() = *this.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
            }
            if (*((*this.add(AS_C_SCRIPT_NODE_PARENT).cast::<Ptr>())
                .add(AS_C_SCRIPT_NODE_LAST_CHILD))
            .cast::<Ptr>()
                == this)
            {
                *((*this.add(AS_C_SCRIPT_NODE_PARENT).cast::<Ptr>())
                    .add(AS_C_SCRIPT_NODE_LAST_CHILD))
                .cast::<Ptr>() = *this.add(AS_C_SCRIPT_NODE_PREV).cast::<Ptr>();
            }
        }
        if (!(*this.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).is_null()) {
            *((*this.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>()).add(AS_C_SCRIPT_NODE_PREV))
                .cast::<Ptr>() = *this.add(AS_C_SCRIPT_NODE_PREV).cast::<Ptr>();
        }
        if (!(*this.add(AS_C_SCRIPT_NODE_PREV).cast::<Ptr>()).is_null()) {
            *((*this.add(AS_C_SCRIPT_NODE_PREV).cast::<Ptr>()).add(AS_C_SCRIPT_NODE_NEXT))
                .cast::<Ptr>() = *this.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>();
        }
        *this.add(AS_C_SCRIPT_NODE_PARENT).cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_SCRIPT_NODE_NEXT).cast::<Ptr>() = null_mut::<u8>();
        *this.add(AS_C_SCRIPT_NODE_PREV).cast::<Ptr>() = null_mut::<u8>();
    }
}
