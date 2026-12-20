// SPDX-License-Identifier: Apache-2.0
// Compare the Rust inputs with the installed codec's own constructors.
#include <Wrappers/crn.h>
#include <cassert>
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <type_traits>
extern "C" {
void rust_stream(void*, void*, unsigned);
void rust_mips(void*);
void rust_pack(void*);
void rust_comp(void*);
void rust_image(void*);
void rust_drop_image(void*);
}

template<class T> struct Slot {
    typename std::aligned_storage<sizeof(T), alignof(T)>::type data;
    T* get() { return reinterpret_cast<T*>(&data); }
};

int main() {
    using namespace crnlib;
    Slot<crn_comp_params> compressor;
    rust_comp(compressor.get());
    assert(*compressor.get() == crn_comp_params{});

    using Mips = mipmapped_texture::generate_mipmap_params;
    Slot<Mips> mip;
    rust_mips(mip.get());
    const Mips expected_mip;
    assert(!strcmp(expected_mip.m_pFilter, mip.get()->m_pFilter));
#define SAME(t, a, f) assert((t).f == (a).get()->f)
    SAME(expected_mip, mip, m_wrapping);
    SAME(expected_mip, mip, m_srgb);
    SAME(expected_mip, mip, m_renormalize);
    SAME(expected_mip, mip, m_filter_scale);
    SAME(expected_mip, mip, m_gamma);
    SAME(expected_mip, mip, m_multithreaded);
    SAME(expected_mip, mip, m_min_mip_size);
    SAME(expected_mip, mip, m_max_mips);
    Slot<dxt_image::pack_params> pack;
    rust_pack(pack.get());
    const dxt_image::pack_params expected_pack;
    SAME(expected_pack, pack, m_dxt1a_alpha_threshold);
    SAME(expected_pack, pack, m_num_helper_threads);
    SAME(expected_pack, pack, m_quality);
    SAME(expected_pack, pack, m_compressor);
    SAME(expected_pack, pack, m_perceptual);
    SAME(expected_pack, pack, m_dithering);
    SAME(expected_pack, pack, m_grayscale_sampling);
    SAME(expected_pack, pack, m_use_both_block_types);
    SAME(expected_pack, pack, m_endpoint_caching);
    SAME(expected_pack, pack, m_use_transparent_indices_for_black);
    SAME(expected_pack, pack, m_pProgress_callback);
    SAME(expected_pack, pack, m_pProgress_callback_user_data_ptr);
    SAME(expected_pack, pack, m_progress_start);
    SAME(expected_pack, pack, m_progress_range);
    SAME(expected_pack, pack, m_pTask_pool);
    for (unsigned i=0;i<3;i++) SAME(expected_pack, pack, m_color_weights[i]);
#undef SAME

    for (unsigned i=0;i<64;i++) {
        uint8_t bytes[7] = {0,1,2,3,4,5,6};
        Slot<buffer_stream> stream;
        rust_stream(stream.get(), bytes, i ? sizeof(bytes) : 0);
        data_stream* base = stream.get();
        assert(base->is_opened() == (i != 0));
        if (i) {
            base->set_name("Data/Textures/temporary image.dds");
            assert(base->is_readable() && base->is_writable() && base->is_seekable());
            assert(base->get_size() == sizeof bytes && base->get_ofs() == 0);
            assert(!base->seek(-1, false));
            assert(base->seek(4, false));
            uint8_t dst[5] = {};
            assert(base->read(dst,5)==3 && dst[2]==6 && !dst[3]);
            assert(base->seek(-1,true));
            assert(base->write(dst,1)==1 && bytes[6]==4);
        }
        base->~data_stream();

        Slot<image_u8> pixels;
        rust_image(pixels.get());
        assert(!pixels.get()->is_valid() && pixels.get()->get_comp_flags()==image_u8().get_comp_flags());
        assert(pixels.get()->resize(1+i,4));
        rust_drop_image(pixels.get());
    }
    puts("Matched Crunch defaults, 64 stream and image lifetimes");
}
