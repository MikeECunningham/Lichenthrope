//! Queue of candidate mesh collapses. The handle points at the tree
//! node, not the edge. Recomputing a cost inserts its replacement before
//! retiring the old handle. Equivalent costs preserve insertion order.
use super::less;
use crate::{Ptr, view::tree::mutation::Ops};

const HEAP: Ops = Ops::trivial(40, 0, copy_edge);
unsafe extern "C" fn copy_edge(out: Ptr, node: Ptr, _: Ptr) {
    unsafe {
        out.cast::<Ptr>().write(node.cast::<Ptr>().read());
    }
}
pub(crate) unsafe extern "C" fn insert(out: Ptr, heap: Ptr, node: Ptr) {
    unsafe {
        let handle =
            HEAP.insert_ordered(heap, node, std::ptr::null_mut(), |entry| less(node, entry));
        out.cast::<Ptr>().write(handle);
    }
}
pub(crate) unsafe extern "C" fn erase(out: Ptr, heap: Ptr, at: Ptr) {
    unsafe {
        HEAP.erase(out, heap, at);
    }
}
pub(crate) unsafe extern "C" fn destroy(heap: Ptr) {
    unsafe {
        HEAP.free(heap);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::{owners, tree};
    #[test]
    fn original_collapse_order() {
        let Some(path) = std::env::var_os("LICH_EDGE_REFERENCE") else {
            return;
        };
        type Change = unsafe extern "C" fn(Ptr, Ptr, Ptr);
        type Collapse = unsafe extern "C" fn(Ptr, Ptr);
        type Compare = unsafe extern "C" fn(Change, Change, Collapse, u32) -> u32;
        unsafe {
            let lib = libloading::Library::new(path).unwrap();
            let compare = lib.get::<Compare>(b"compare_edges").unwrap();
            for seed in 0..2048 {
                let result = compare(insert, erase, super::super::collapse_half_edge, seed);
                assert_eq!(result, 0, "heap {seed}, operation {result}");
            }
        }
        println!("Compared 2048 mesh queues and triangle collapses with Overdone");
    }
    #[test]
    fn ties_use_insertion_order_and_erase_uses_identity() {
        let mut table = [0usize; 6];
        let heap = table.as_mut_ptr().cast();
        let mut edges = [[0u64; 8]; 8];
        let mut handles = [std::ptr::null_mut::<u8>(); 8];
        let mut cursor = std::ptr::null_mut::<u8>();
        let position = (&raw mut cursor).cast();
        unsafe {
            owners::tree(heap);
            for (i, cost) in [
                (7, 1.0),
                (2, 0.0),
                (4, 1.0),
                (3, 2.0),
                (5, -0.0),
                (0, 1.0),
                (1, 0.0),
                (6, 2.0),
            ] {
                let mut p = edges[i].as_mut_ptr().cast::<u8>();
                p.add(super::super::HALF_EDGE_ERR).cast::<f32>().write(cost);
                insert((&raw mut handles[i]).cast(), heap, (&raw mut p).cast());
            }
            tree::begin(position, heap);
            assert_eq!(cursor, handles[2]);
            let mut before = handles[5];
            erase(position, heap, (&raw mut before).cast());
            assert_eq!(cursor, handles[1]);
            // Same edge, same cost, two valid handles until the old one
            // is erased. The replacement goes after its equal-cost peers.
            let mut replacement = edges[7].as_mut_ptr().cast::<u8>();
            let mut old = handles[7];
            insert(
                (&raw mut handles[7]).cast(),
                heap,
                (&raw mut replacement).cast(),
            );
            assert_ne!(old, handles[7]);
            erase(position, heap, (&raw mut old).cast());
            assert_eq!(cursor, handles[4]);
            for index in [2, 1, 4, 0, 7, 3, 6] {
                tree::begin(position, heap);
                assert_eq!(cursor, handles[index]);
                let mut next = cursor;
                erase(position, heap, (&raw mut next).cast());
            }
            assert!(tree::empty(heap));
            destroy(heap);
        }
    }
}
