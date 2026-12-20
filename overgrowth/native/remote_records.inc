extern "C" {
    binn* lich_records_write(const uint8_t*, size_t);
    size_t lich_records_read(binn*, const uint8_t**);
}
binn* CharacterSnapshots::Serialize(void* object) {
    const auto& records = static_cast<CharacterSnapshots*>(object)->records;
    return lich_records_write(records.data(), records.size());
}
void CharacterSnapshots::Deserialize(void* object, binn* l) {
    auto& records = static_cast<CharacterSnapshots*>(object)->records;
    const uint8_t* data = nullptr;
    size_t bytes = lich_records_read(l, &data);
    if (bytes) records.assign(data, data + bytes);
    else records.clear();
}
