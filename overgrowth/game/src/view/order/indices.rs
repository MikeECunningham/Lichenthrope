//! The Linux game’s permutation for stable, unstable and partial sorts.
//! Used both by engine containers and by owned Rust slices in the serializer.
type Less<'a> = dyn Fn(usize, usize) -> bool + 'a;

fn insertion(data: &mut [usize], less: &Less<'_>) {
    for i in 1..data.len() {
        let item = data[i];
        let mut j = i;
        while j > 0 && less(item, data[j - 1]) {
            data[j] = data[j - 1];
            j -= 1;
        }
        data[j] = item;
    }
}

fn heap(data: &mut [usize], rank: Option<usize>, less: &Less<'_>) {
    fn fill(heap: &mut [usize], root: usize, item: usize, less: &Less<'_>) {
        let mut at = root;
        while at < heap.len() / 2 {
            let left = 2 * at + 1;
            let right = left + 1;
            let child = if right < heap.len() && !less(heap[right], heap[left]) {
                right
            } else {
                left
            };
            heap[at] = heap[child];
            at = child;
        }
        while at != root {
            let parent = (at - 1) / 2;
            if !less(heap[parent], item) {
                break;
            }
            heap[at] = heap[parent];
            at = parent;
        }
        heap[at] = item;
    }
    let cap = rank.map_or(data.len(), |n| n + 1);
    for i in (0..cap / 2).rev() {
        let item = data[i];
        fill(&mut data[..cap], i, item, less);
    }
    if let Some(n) = rank {
        for i in cap..data.len() {
            if less(data[i], data[0]) {
                let item = data[i];
                data[i] = data[0];
                fill(&mut data[..cap], 0, item, less);
            }
        }
        data.swap(0, n);
        return;
    }
    for n in (1..data.len()).rev() {
        let item = data[n];
        data[n] = data[0];
        fill(&mut data[..n], 0, item, less);
    }
}

fn pivot(data: &[usize], less: &Less<'_>) -> usize {
    let (a, b, c) = (1, data.len() / 2, data.len() - 1);
    if less(data[a], data[b]) {
        if less(data[b], data[c]) {
            b
        } else if less(data[a], data[c]) {
            c
        } else {
            a
        }
    } else if less(data[a], data[c]) {
        a
    } else if less(data[b], data[c]) {
        c
    } else {
        b
    }
}

fn partition(data: &mut [usize], depth: u32, less: &Less<'_>) {
    if data.len() <= 16 {
        return;
    }
    if depth == 0 {
        heap(data, None, less);
        return;
    }
    let left = split(data, less);
    let (a, b) = data.split_at_mut(left);
    partition(b, depth - 1, less);
    partition(a, depth - 1, less);
}

fn split(data: &mut [usize], less: &Less<'_>) -> usize {
    let middle = pivot(data, less);
    data.swap(0, middle);
    let key = data[0];
    let (mut left, mut right) = (1, data.len() - 1);
    loop {
        while left < data.len() && less(data[left], key) {
            left += 1;
        }
        while right > 0 && less(key, data[right]) {
            right -= 1;
        }
        if left >= right {
            break;
        }
        data.swap(left, right);
        left += 1;
        right -= 1;
    }
    left
}

/// Select a ranked entry without ordering the rest. Which lights are
/// retained at the visible-light budget boundary depends on these ties.
fn select(mut data: &mut [usize], mut n: usize, less: &Less<'_>) {
    let mut depth = 2 * data.len().ilog2();
    while data.len() > 3 {
        if depth == 0 {
            heap(data, Some(n), less);
            return;
        }
        depth -= 1;
        let left = split(data, less);
        if left <= n {
            data = &mut data[left..];
            n -= left;
        } else {
            data = &mut data[..left];
        }
    }
    insertion(data, less);
}

fn stable(data: &mut [usize], buffer: &mut [usize], less: &Less<'_>) {
    if data.len() <= 16 {
        insertion(data, less);
        return;
    }
    let middle = data.len() / 2;
    let (left, right) = data.split_at_mut(middle);
    stable(left, buffer, less);
    stable(right, buffer, less);
    if !less(right[0], left[left.len() - 1]) {
        return;
    }
    buffer[..middle].copy_from_slice(left);
    let (mut a, mut b, mut out) = (0, middle, 0);
    while a < middle {
        if b < data.len() && less(data[b], buffer[a]) {
            data[out] = data[b];
            b += 1;
        } else {
            data[out] = buffer[a];
            a += 1;
        }
        out += 1;
    }
}

pub(crate) fn permutation(
    count: usize,
    stable_order: bool,
    rank: Option<usize>,
    less: impl Fn(usize, usize) -> bool,
) -> Vec<usize> {
    let mut indices: Vec<_> = (0..count).collect();
    if count < 2 {
        return indices;
    }
    if let Some(n) = rank {
        select(&mut indices, n, &less);
    } else if stable_order {
        stable(&mut indices, &mut vec![0; count / 2], &less);
    } else {
        partition(&mut indices, 2 * count.ilog2(), &less);
        insertion(&mut indices, &less);
    }
    indices
}
