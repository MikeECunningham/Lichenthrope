//! Compare the shipping pipeline record codec without a GPU or a driver cache.
#[path = "../src/graphics/vulkan/vk_draw/pipeline.rs"]
mod pipeline;

#[unsafe(no_mangle)]
unsafe extern "C" fn decode(
    line: *const u8,
    length: usize,
    fsaa: i32,
    key: *mut pipeline::Key,
    vertex: *mut u64,
    flags: *mut u32,
    result: *mut u8,
    capacity: usize,
) -> usize {
    let bytes = unsafe { std::slice::from_raw_parts(line, length) };
    let Some(record) = pipeline::decode(bytes, fsaa) else {
        return 0;
    };
    let hash = pipeline::vertex_hash(record.attributes.iter().copied(), &record.divisors);
    let encoded = pipeline::encode(
        record.name,
        record.flags,
        &record.key,
        record.attributes.into_iter(),
        &record.divisors,
        fsaa,
    );
    unsafe {
        key.write(record.key);
        vertex.write(hash);
        flags.write(record.flags);
        if encoded.len() <= capacity {
            result.copy_from_nonoverlapping(encoded.as_ptr(), encoded.len());
        }
    }
    encoded.len()
}
