// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! Bone hierarchies retain insertion order. Prefer lower indices on branch
//! weight ties and visit the parent before children in path searches.
// The SDK comparison constructs its own vectors. The client tests only
// need the hierarchy algorithms and use slices directly.
use std::collections::VecDeque;

fn children(p: &[i32], parent: i32) -> impl DoubleEndedIterator<Item = i32> + '_ {
    p.iter()
        .enumerate()
        .filter_map(move |(idx, &v)| (v == parent).then_some(idx as i32))
}
fn connections(p: &[i32], node: i32) -> impl Iterator<Item = i32> + '_ {
    p.get(node as usize)
        .copied()
        .filter(|&v| v != -1)
        .into_iter()
        .chain(children(p, node))
}
fn descendants(p: &[i32], node: i32) -> Vec<i32> {
    let mut out = Vec::new();
    let mut todo: Vec<_> = children(p, node).rev().collect();
    let mut seen = vec![false; p.len()];
    while let Some(n) = todo.pop() {
        if std::mem::replace(&mut seen[n as usize], true) {
            continue;
        }
        out.push(n);
        todo.extend(children(p, n).rev());
    }
    out
}

fn path(p: &[i32], from: i32, to: i32) -> Vec<i32> {
    if from == to || from as usize >= p.len() || to as usize >= p.len() {
        return Vec::new();
    }
    let mut back = vec![-1; p.len()];
    back[from as usize] = from;
    let mut queue = VecDeque::from([from]);
    while let Some(n) = queue.pop_front() {
        for next in connections(p, n) {
            if next as usize >= p.len() || back[next as usize] != -1 {
                continue;
            }
            back[next as usize] = n;
            if next == to {
                let mut result = vec![next];
                let mut at = n;
                while at != from {
                    result.push(at);
                    at = back[at as usize];
                }
                result.push(from);
                result.reverse();
                return result;
            }
            queue.push_back(next);
        }
    }
    Vec::new()
}

fn balance(p: &mut [i32]) {
    let Some(mut root) = p.iter().rposition(|x| *x == -1) else {
        return;
    };
    // Count each subtree once, bottom-up. A reroot reverses just the selected
    // edge. The source condition uses descendants, excluding the branch root.
    let mut size = vec![1usize; p.len()];
    let order = descendants(p, root as i32);
    for &child in order.iter().rev() {
        let i = child as usize;
        size[p[i] as usize] += size[i];
    }
    for _ in 0..p.len() {
        let Some(branch) = children(p, root as i32)
            .map(|x| x as usize)
            .max_by_key(|&x| (size[x], std::cmp::Reverse(x)))
        else {
            return;
        };
        if size[branch] <= p.len() - (size[branch] - 1) {
            return;
        }
        size[root] -= size[branch];
        size[branch] += size[root];
        p[root] = branch as i32;
        p[branch] = -1;
        root = branch;
    }
}

#[cfg(not(lich_client))]
mod fixture {
    use super::*;
    use crate::host_abi::Handle;

    #[repr(C)]
    struct Ints {
        data: *mut i32,
        len: usize,
    }
    unsafe extern "C" {
        fn lich_std_ints(v: Handle) -> Ints;
        fn lich_std_int_result(dest: Handle, data: *const i32, n: usize);
    }
    unsafe fn parents<'a>(v: Handle) -> &'a [i32] {
        let Ints { data, len } = unsafe { lich_std_ints(v) };
        if len == 0 {
            &[]
        } else {
            unsafe { std::slice::from_raw_parts(data, len) }
        }
    }

    #[unsafe(export_name = "_Z8GetDepthiRKSt6vectorIiSaIiEE")]
    unsafe extern "C" fn depth(mut n: i32, v: Handle) -> i32 {
        let p = unsafe { parents(v) };
        for d in 0..p.len() {
            let Some(&up) = p.get(n as usize) else {
                return -1;
            };
            if up == -1 {
                return d as i32;
            }
            n = up;
        }
        -1
    }
    #[unsafe(export_name = "_Z14GetNumChildreniRKSt6vectorIiSaIiEE")]
    unsafe extern "C" fn count(n: i32, v: Handle) -> i32 {
        children(unsafe { parents(v) }, n).count() as i32
    }
    #[unsafe(export_name = "_Z19GetTotalNumChildreniRKSt6vectorIiSaIiEE")]
    unsafe extern "C" fn total(n: i32, v: Handle) -> i32 {
        descendants(unsafe { parents(v) }, n).len() as i32
    }
    #[unsafe(export_name = "_Z17GetNumConnectionsiRKSt6vectorIiSaIiEE")]
    unsafe extern "C" fn degree(n: i32, v: Handle) -> i32 {
        connections(unsafe { parents(v) }, n).count() as i32
    }
    #[unsafe(export_name = "_Z15GetBalancedTreeRSt6vectorIiSaIiEE")]
    unsafe extern "C" fn reparent(v: Handle) {
        let Ints { data, len } = unsafe { lich_std_ints(v) };
        if len != 0 {
            balance(unsafe { std::slice::from_raw_parts_mut(data, len) });
        }
    }
    unsafe fn result(dest: Handle, v: Vec<i32>) -> Handle {
        unsafe { lich_std_int_result(dest, v.as_ptr(), v.len()) };
        dest
    }
    #[unsafe(export_name = "_Z11GetChildreniRKSt6vectorIiSaIiEE")]
    unsafe extern "C" fn direct(dest: Handle, n: i32, v: Handle) -> Handle {
        unsafe { result(dest, children(parents(v), n).collect()) }
    }
    #[unsafe(export_name = "_Z20GetChildrenRecursiveiRKSt6vectorIiSaIiEE")]
    unsafe extern "C" fn all(dest: Handle, n: i32, v: Handle) -> Handle {
        unsafe { result(dest, descendants(parents(v), n)) }
    }
    #[unsafe(export_name = "_Z14GetConnectionsiRKSt6vectorIiSaIiEE")]
    unsafe extern "C" fn adjacent(dest: Handle, n: i32, v: Handle) -> Handle {
        unsafe { result(dest, connections(parents(v), n).collect()) }
    }
    #[unsafe(export_name = "_Z12FindTreePathiiRKSt6vectorIiSaIiEE")]
    unsafe extern "C" fn route(dest: Handle, a: i32, b: i32, v: Handle) -> Handle {
        unsafe { result(dest, path(parents(v), a, b)) }
    }

}

#[test]
fn hierarchy_order_and_reroot() {
    let p = [-1, 0, 0, 1, 1, 2, 3];
    assert_eq!(descendants(&p, 0), [1, 3, 6, 4, 2, 5]);
    assert_eq!(path(&p, 6, 5), [6, 3, 1, 0, 2, 5]);
    assert!(path(&p, 1, 1).is_empty());
    let mut p = [-1, 0, 1, 2, 3, 4, 5];
    balance(&mut p);
    assert_eq!(p, [1, 2, -1, 2, 3, 4, 5]);
}
#[test]
fn disconnected_components_stay_separate() {
    assert!(path(&[-1, 0, -1, 2], 1, 3).is_empty());
    let mut single = [-1];
    balance(&mut single);
    assert_eq!(single, [-1]);
}
