//! The file system picks the first provider with a matching path. Keep the
//! search order and provenance in sync with the mod catalogue on activation.
use super::mounts;

/// Move only slots managed by the local loader. Independent providers
/// retain both their position relative to local paths and their own order.
fn order_mounts(ids: &mut [i32], order: &[i32], mut swap: impl FnMut(usize, usize)) {
    let mut slots = Vec::new();
    let mut ranks = Vec::new();
    for (index, id) in ids.iter().enumerate() {
        if let Some(rank) = order.iter().position(|entry| entry == id) {
            slots.push(index);
            ranks.push(rank);
        }
    }
    for i in 1..slots.len() {
        let mut j = i;
        while j > 0 && ranks[j] < ranks[j - 1] {
            let (a, b) = (slots[j], slots[j - 1]);
            ids.swap(a, b);
            swap(a, b);
            ranks.swap(j, j - 1);
            j -= 1;
        }
    }
}

/// Publish the new ordering and owner associations together.
pub(crate) fn prioritize_mods(order: &[i32]) {
    mounts::edit(|state| {
        let mut ids = state.mods.iter().map(|m| m.id).collect::<Vec<_>>();
        order_mounts(&mut ids, order, |a, b| state.mods.swap(a, b));
    });
}

#[cfg(test)]
mod tests {
    use super::order_mounts;

    #[test]
    fn reactivation_restores_file_priority_and_keeps_external_slots() {
        let mut ids = [99, 4, 100, 1, 3, 2, 2];
        let mut paths = [
            "base", "last", "foreign", "first", "third", "second", "second-b",
        ];
        let order = [0, 1, 2, 3, 4];
        order_mounts(&mut ids, &order, |a, b| paths.swap(a, b));
        assert_eq!(ids, [99, 1, 100, 2, 2, 3, 4]);
        assert_eq!(
            paths,
            [
                "base", "first", "foreign", "second", "second-b", "third", "last"
            ]
        );
        order_mounts(&mut ids, &order, |_, _| panic!("already sorted"));
    }
}
