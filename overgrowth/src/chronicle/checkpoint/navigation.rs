//! Per-chapter identity of the AI query surface. Two machines can mount
//! identical level files and still select different cached or rebuilt tiles.
//! Compare the live Detour data, without allocator state or free link slots.
use super::Result;
use blake3::Hasher;
use lichenthrope_game::nav_tiles::{HEADER, valid_tile, word};

pub(in crate::chronicle) unsafe fn fingerprint() -> Result<[u8; 32]> {
    let mut hash = Hasher::new_derive_key("Lichenthrope navigation graph 1");
    let mut tiles = 0u32;
    // SAFETY: the caller holds the scene on its loading thread. No pointers
    // are retained and all data is read before the first playable tick.
    let params = unsafe {
        lichenthrope_game::scene_navigation(|id, data| {
            tile(&mut hash, id, data)?;
            tiles += 1;
            Ok(())
        })?
    };
    hash.update(&tiles.to_le_bytes());
    if let Some(params) = params {
        hash.update(&params);
    }
    let id = hash.finalize();
    if std::env::var_os("LICH_TRACE_WITNESS").is_some() {
        eprintln!("AI navigation {tiles} tiles {}", id.to_hex());
    }
    Ok(*id.as_bytes())
}

fn tile(hash: &mut Hasher, id: u32, data: &[u8]) -> Result<()> {
    if !valid_tile(data) {
        return Err("unsupported navigation tile");
    }
    // The DNAV v7 header sizes were checked as u64 before splitting. The
    // loader and builder both use this exact order on supported targets.
    let size = |field, width| word(data, field) as usize * width;
    let (header, rest) = data.split_at(HEADER);
    let (vertices, rest) = rest.split_at(size(7, 12));
    let (polys, rest) = rest.split_at(size(6, 32));
    let (links, rest) = rest.split_at(size(8, 12));
    let (details, rest) = rest.split_at(size(9, 12));
    hash.update(&id.to_le_bytes())
        .update(header)
        .update(vertices);
    // Follow the same edge order as Detour. Link indices can differ even
    // on identical surfaces. Only the destination, edge and portal matter.
    let mut budget = links.len() / 12;
    for poly in polys.as_chunks::<32>().0 {
        let n = poly[30] as usize;
        if n > 6 {
            return Err("invalid navigation polygon");
        }
        hash.update(&poly[28..])
            .update(&poly[4..4 + 2 * n])
            .update(&poly[16..16 + 2 * n]);
        let mut next = word(poly, 0);
        while next != u32::MAX {
            if next as usize >= links.len() / 12 || budget == 0 {
                return Err("invalid navigation link chain");
            }
            budget -= 1;
            let offset = next as usize * 12;
            let link = &links[offset..offset + 12];
            hash.update(&[1]).update(&link[..4]).update(&link[8..]);
            next = word(link, 1);
        }
        hash.update(&[0]);
    }
    for detail in details.as_chunks::<12>().0 {
        hash.update(&detail[..10]); // dtPolyDetail ends with two padding bytes.
    }
    // Detail vertices and triangles, bounding tree and off-mesh records.
    hash.update(rest);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    const POLY: usize = HEADER + 36;
    const LINKS: usize = POLY + 32;
    const DETAIL: usize = LINKS + 24;

    fn sample() -> Vec<u8> {
        let mut b = vec![0; DETAIL + 12];
        for (field, value) in [
            (0, u32::from_be_bytes(*b"DNAV")),
            (1, 7),
            (6, 1),
            (7, 3),
            (8, 2),
            (9, 1),
        ] {
            b[field * 4..][..4].copy_from_slice(&value.to_le_bytes());
        }
        b[POLY + 30] = 3;
        b[LINKS] = 42;
        b[LINKS + 4..LINKS + 8].fill(255);
        b
    }

    fn digest(bytes: &[u8]) -> Result<blake3::Hash> {
        let mut h = Hasher::new();
        tile(&mut h, 42, bytes)?;
        Ok(h.finalize())
    }

    #[test]
    fn compare_geometry_and_reachable_edges_not_storage() {
        let mut b = sample();
        let initial = digest(&b).unwrap();
        b.copy_within(LINKS..LINKS + 12, LINKS + 12);
        b[POLY] = 1;
        b[LINKS..LINKS + 12].fill(73);
        b[DETAIL + 11] = 8;
        b[POLY + 14] = 7;
        assert_eq!(digest(&b), Ok(initial));
        for i in [
            HEADER,
            POLY + 4,
            POLY + 28,
            LINKS + 12,
            LINKS + 23,
            DETAIL + 1,
        ] {
            b[i] ^= 1;
            assert_ne!(digest(&b).unwrap(), initial);
            b[i] ^= 1;
        }
        b[POLY] = 3;
        assert!(digest(&b).is_err());
        b[POLY] = 1;
        b[LINKS + 16..LINKS + 20].copy_from_slice(&1u32.to_le_bytes());
        assert!(digest(&b).is_err());
    }
}
