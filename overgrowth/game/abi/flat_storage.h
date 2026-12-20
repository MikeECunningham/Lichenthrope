// SPDX-License-Identifier: Apache-2.0
#pragma once
// Include after skeletonasset.h. GCC and Clang tag the function-local
// static differently. Query the same specialization as the SDK destructor.
extern "C" void* lich_empty_bone_table() {
    using Bone = std::pair<std::string, SimpleIKBone>;
    using Entry = ska::detailv3::sherwood_v3_entry<Bone>;
    static_assert(sizeof(Entry) == 48 && sizeof(SimpleIKBone) == 8, "bone table layout");
    return Entry::empty_default_table();
}
