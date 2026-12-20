// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
#include <angelscript.h>
#include <cstdint>
#include <cstdlib>
#include <cstring>
#include <list>
#include <string>
#include <utility>
#include "snapshot.inc"

namespace {
using Fields = std::list<VarStorage>;
using Instances = std::list<ScriptObjectInstance>;
std::string key(unsigned i) { return "mod_" + std::string((i * 17u) % 49, char('a' + i % 26)); }
std::string type(unsigned i) { return std::string((i * 11u) % 64, char(i % 128)); }
}
extern "C" void record_make(Fields& records, unsigned i, int id, void* ptr) {
    auto& value = records.emplace_back();
    save_scalar(value, key(i).c_str(), id, ptr);
    value.type_name = type(i);
}
extern "C" unsigned record_read(Fields& fields, unsigned i, int id, void* expected, void* actual) {
    auto& value = fields.back();
    VarStorage other;
    save_scalar(other, key(i).c_str(), id, expected);
    auto ok = other.type == value.type && value.name == other.name && value.type_name == type(i);
    if (ok) restore_scalar(value, actual);
    other.destroy();
    return ok;
}
extern "C" void record_drop(Fields& values) {
    for (auto& value : values) value.destroy();
    values.clear();
}
extern "C" unsigned handles_read(Instances& handles, unsigned count) {
    if (handles.size() != count) return 1;
    unsigned i = 0;
    for (auto& h : handles) {
        if (h.ptr != i + 1 || h.reconstructed || h.new_ptr || h.from_script_obj_value != bool(i % 2)) return 2;
        if (h.var.name != key(i) || h.var.type_name != type(i) || h.var.type != _vs_script_obj_handle ||
            uintptr_t(h.var.var) != i + 1) return 3;
        ++i;
    }
    handles.clear();
    return 0;
}
