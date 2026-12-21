//! Game/savefile from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/savefile.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, text, view};
pub mod codec;
const SAVED_LEVEL_MD5: usize = 240;
const SAVED_LEVEL_ARRAY_DATA: usize = 144;
const SAVED_LEVEL_DATA: usize = 96;
const PAIR_FIRST: usize = 0;
const PAIR_SECOND: usize = 32;
const PAIR_SECOND_2: usize = 32;
const PAIR_FIRST_2: usize = 0;
const SAVED_LEVEL_DATA_INT32: usize = 192;
const PAIR_FIRST_3: usize = 0;
const PAIR_SECOND_3: usize = 32;
const SAVED_LEVEL_CAMPAIGN_ID: usize = 0;
const SAVED_LEVEL_SAVE_CATEGORY: usize = 32;
const SAVED_LEVEL_SAVE_NAME: usize = 64;
const SAVE_FILE_LEVELS: usize = 0;
const SAVE_FILE_FILEPATH: usize = 24;
const SAVE_FILE_LOADED_VERSION: usize = 56;
const SAVE_FILE_QUEUE_WRITE_IN_PLACE: usize = 58;
const INFO: u32 = 4u32;
const FATAL: u32 = 32u32;
const WARNING: u32 = 8u32;

use lichenthrope_storage::OsStrExt;
use std::io::{self, Read};
use std::path::Path;

fn disk_path(bytes: &[u8]) -> &Path {
    Path::new(std::ffi::OsStr::from_bytes(bytes))
}

fn read_archive(path: &Path) -> io::Result<Vec<u8>> {
    let file = std::fs::File::open(path)?;
    let length = file.metadata()?.len();
    if length == 0 || length > i32::MAX as u64 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut bytes = Vec::new();
    file.take(length).read_to_end(&mut bytes)?;
    if bytes.len() as u64 != length {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    Ok(bytes)
}

fn load_archive(path: &Path, mut accept: impl FnMut(&[u8]) -> bool) -> io::Result<()> {
    let open = |name: &Path, f: &mut dyn FnMut(&[u8]) -> bool| {
        let bytes = read_archive(name)?;
        if f(&bytes) {
            Ok(())
        } else {
            Err(io::Error::from(io::ErrorKind::InvalidData))
        }
    };
    if let Err(first) = open(path, &mut accept) {
        // An interrupted Overdone write may have left a complete _temp.
        // It only participates in recovery. Never choose it over a good file.
        let mut backup = path.as_os_str().to_owned();
        backup.push("_temp");
        if let Err(second) = open(Path::new(&backup), &mut accept) {
            return Err(if first.kind() == io::ErrorKind::NotFound {
                second
            } else {
                first
            });
        }
    }
    Ok(())
}

unsafe fn encode_save(this: Ptr) -> Result<Vec<u8>, codec::Error> {
    unsafe {
        let records = view::elements::<256>(this.add(SAVE_FILE_LEVELS));
        encode_records((0..records.len() as usize).map(|i| records.get(i as u64)))
    }
}

// Signed integers are stored in the SDK's unsigned field. Preserve the raw
// bits. Maps use the engine's byte ordering even for keys containing NULs.
use codec::{Entry, Level, Reader, Writer};

unsafe fn encode_level(writer: &mut Writer, saved: Ptr, keyed: bool) -> Result<(), codec::Error> {
    unsafe {
        let mut strings = Vec::new();
        let mut arrays = Vec::new();
        let mut integers = Vec::new();
        view::tree::visit(saved.add(SAVED_LEVEL_DATA), |p| {
            strings.push(Entry {
                key: text::bytes(p.add(PAIR_FIRST)),
                value: text::bytes(p.add(PAIR_SECOND)),
            });
        });
        view::tree::visit(saved.add(SAVED_LEVEL_ARRAY_DATA), |p| {
            let values = view::elements::<32>(p.add(PAIR_SECOND_2));
            arrays.push(Entry {
                key: text::bytes(p.add(PAIR_FIRST_2)),
                value: (0..values.len())
                    .map(|i| text::bytes(values.get(i)))
                    .collect(),
            });
        });
        view::tree::visit(saved.add(SAVED_LEVEL_DATA_INT32), |p| {
            integers.push(Entry {
                key: text::bytes(p.add(PAIR_FIRST_3)),
                value: *p.add(PAIR_SECOND_3).cast::<i32>(),
            });
        });
        let key = [
            SAVED_LEVEL_CAMPAIGN_ID,
            SAVED_LEVEL_SAVE_CATEGORY,
            SAVED_LEVEL_SAVE_NAME,
        ]
        .map(|k| text::bytes(saved.add(k)));
        let digest = saved.add(SAVED_LEVEL_MD5).cast::<[u8; 16]>().read();
        writer.level(
            &Level {
                key,
                digest,
                strings,
                arrays,
                integers,
            },
            keyed,
        )
    }
}

unsafe fn encode_records(
    records: impl ExactSizeIterator<Item = Ptr>,
) -> Result<Vec<u8>, codec::Error> {
    let mut writer = Writer::default();
    writer.header(records.len())?;
    for saved in records {
        unsafe {
            encode_level(&mut writer, saved, true)?;
        }
    }
    Ok(writer.0)
}

unsafe fn set_text(dst: Ptr, bytes: &[u8]) {
    unsafe {
        text::assign_n(dst, bytes.as_ptr().cast_mut(), bytes.len() as u64);
    }
}

fn with_text<T>(bytes: &[u8], action: impl FnOnce(Ptr) -> T) -> T {
    let key = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
    unsafe {
        action(key.create(|p| text::from_bytes(p, bytes.as_ptr().cast_mut(), bytes.len() as u64)))
    }
}

unsafe fn import_level(levels: Ptr, input: &Level<'_>) {
    unsafe {
        ffi::vector_emplace_back(levels);
        let saved = view::elements::<256>(levels).back();
        for (offset, field) in [
            SAVED_LEVEL_CAMPAIGN_ID,
            SAVED_LEVEL_SAVE_CATEGORY,
            SAVED_LEVEL_SAVE_NAME,
        ]
        .into_iter()
        .zip(input.key)
        {
            set_text(saved.add(offset), field);
        }
        import_values(saved, input);
    }
}

unsafe fn import_values(saved: Ptr, input: &Level<'_>) {
    unsafe {
        saved
            .add(SAVED_LEVEL_MD5)
            .cast::<[u8; 16]>()
            .write(input.digest);
        // A repeated scalar overwrites the earlier value. A repeated array
        // appends to it. Even empty arrays have a key in the save.
        for entry in &input.strings {
            with_text(entry.key, |key| {
                set_text(ffi::map_at_2(saved.add(SAVED_LEVEL_DATA), key), entry.value)
            });
        }
        for entry in &input.arrays {
            let values = with_text(entry.key, |key| {
                ffi::map_at_3(saved.add(SAVED_LEVEL_ARRAY_DATA), key)
            });
            for bytes in &entry.value {
                with_text(bytes, |item| ffi::vector_emplace_back_2(values, item));
            }
        }
        for entry in &input.integers {
            with_text(entry.key, |key| {
                *ffi::map_at_4(saved.add(SAVED_LEVEL_DATA_INT32), key).cast::<i32>() = entry.value;
            });
        }
    }
}

// Individual levels omit the key when serialized through the script-facing
// API. The full archive always includes it.

// SaveFile::ReadFromFile
pub(crate) unsafe extern "C" fn save_file_read_from_file(this: Ptr, path: Ptr) -> bool {
    unsafe {
        ffi::basic_string_assign(this.add(SAVE_FILE_FILEPATH), path);

        let name = disk_path(text::bytes(this.add(SAVE_FILE_FILEPATH)));
        if name.as_os_str().is_empty() {
            return false;
        }
        match load_archive(name, |input| replace_levels(this, input)) {
            Ok(()) => true,
            Err(e) if e.kind() == io::ErrorKind::NotFound => false,
            Err(e) => {
                eprintln!("Could not load campaign save {} ({e})", name.display());
                false
            }
        }
    }
}

// One length-checked, transactional import for disk saves and in-memory
// story snapshots. A partial parse cannot modify the active save.
unsafe fn parse_levels(levels: Ptr, input: &[u8]) -> Option<u16> {
    Reader(input)
        .visit(|record| {
            unsafe {
                import_level(levels, record);
            }
            Ok(())
        })
        .ok()
}

pub(crate) unsafe fn replace_levels(this: Ptr, input: &[u8]) -> bool {
    unsafe {
        let pending = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_6)));
        let levels = pending.create(|p| ffi::init_vector_6(p));
        let Some(version) = parse_levels(levels, input) else {
            return false;
        };
        ffi::vector_swap(this.add(SAVE_FILE_LEVELS), levels);
        *this.add(SAVE_FILE_LOADED_VERSION).cast::<u16>() = version;
        true
    }
}

pub(crate) unsafe fn queued(file: Ptr, set: Option<bool>) -> bool {
    unsafe {
        let pending = file.add(SAVE_FILE_QUEUE_WRITE_IN_PLACE).cast::<bool>();
        if let Some(value) = set {
            *pending = value;
        }
        *pending
    }
}

unsafe fn belongs_to(level: Ptr, campaign: &str) -> bool {
    unsafe {
        let key = view::characters(level.add(SAVED_LEVEL_CAMPAIGN_ID));
        std::slice::from_raw_parts(key.first, key.len() as usize) == campaign.as_bytes()
    }
}

// Only restore the campaign that was running at the anchor. Build a complete
// replacement off to one side so a malformed record cannot damage live
// progress. An unchanged set keeps every borrowed level in its original place.
pub(crate) unsafe fn restore_campaign(
    file: Ptr,
    campaign: &str,
    saved: &[u8],
) -> Result<(), &'static str> {
    unsafe {
        if campaign_records(file, campaign).map_err(|_| "cannot read campaign history")? == saved {
            return Ok(());
        }
        let pending = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_6)));
        let merged = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_6)));
        let records = pending.create(|p| ffi::init_vector_6(p));
        let result = merged.create(|p| ffi::init_vector_6(p));
        parse_levels(records, saved).ok_or("cannot read checkpoint campaign history")?;
        let desired = view::elements::<256>(records);
        if (0..desired.len()).any(|i| !belongs_to(desired.get(i), campaign)) {
            return Err("different campaign in checkpoint history");
        }
        let current = view::elements::<256>(file.add(SAVE_FILE_LEVELS));
        let mut index = 0;
        for i in 0..current.len() {
            let level = current.get(i);
            if !belongs_to(level, campaign) {
                ffi::vector_push_back_5(result, level);
            } else if index < desired.len() {
                ffi::vector_push_back_5(result, desired.get(index));
                index += 1;
            }
        }
        for i in index..desired.len() {
            ffi::vector_push_back_5(result, desired.get(i));
        }
        ffi::vector_swap(file.add(SAVE_FILE_LEVELS), result);
        Ok(())
    }
}

// A shared save contains unrelated campaigns and global preferences. Filter
// by key before serializing, so those never enter a distributable recording.
pub(crate) unsafe fn campaign_records(this: Ptr, id: &str) -> Result<Vec<u8>, String> {
    if id.is_empty() {
        return Ok(Vec::new());
    }
    unsafe {
        let all = view::elements::<256>(this.add(SAVE_FILE_LEVELS));
        let mut selected = Vec::new();
        for i in 0..all.len() {
            let record = all.get(i);
            if belongs_to(record, id) {
                selected.push(record)
            }
        }
        encode_records(selected.into_iter())
            .map_err(|_| "Unable to capture story progress".to_string())
    }
}

// A replay or Command Link match entered from the menu has a private
// backup. Discard unscoped per-map decisions in the temporary copy before
// scripts run. Keep campaign records and the global preferences category.
pub(crate) unsafe fn clear_local_level_data(file: Ptr) {
    unsafe {
        let records = view::elements::<256>(file.add(SAVE_FILE_LEVELS));
        for i in 0..records.len() {
            let record = records.get(i);
            if text::bytes(record.add(SAVED_LEVEL_CAMPAIGN_ID)).is_empty()
                && text::bytes(record.add(SAVED_LEVEL_SAVE_CATEGORY)).is_empty()
            {
                saved_level_clear_data(record);
                record
                    .add(SAVED_LEVEL_MD5)
                    .cast::<[u8; 16]>()
                    .write([0; 16]);
            }
        }
    }
}

// Match the three fields used by GetSavedLevel, without creating a
// record for every unrelated level that passes through the recorder.
unsafe fn legacy_level(file: Ptr, name: &str) -> Option<Ptr> {
    if name.is_empty() {
        return None;
    }
    unsafe {
        let records = view::elements::<256>(file.add(SAVE_FILE_LEVELS));
        (0..records.len()).map(|i| records.get(i)).find(|&record| {
            text::bytes(record.add(SAVED_LEVEL_CAMPAIGN_ID)).is_empty()
                && text::bytes(record.add(SAVED_LEVEL_SAVE_CATEGORY)).is_empty()
                && text::bytes(record.add(SAVED_LEVEL_SAVE_NAME)) == name.as_bytes()
        })
    }
}

// GetValue inserts a missing string into the map. An observation must have
// the same empty default without modifying a player's live save.
pub(crate) unsafe fn input_value(
    file: Ptr,
    record: &str,
    key: &str,
    remaining: usize,
) -> Result<Vec<u8>, &'static str> {
    let mut data = Ok(Vec::new());
    unsafe {
        if let Some(saved) = legacy_level(file, record) {
            view::tree::visit(saved.add(SAVED_LEVEL_DATA), |p| {
                if text::bytes(p.add(PAIR_FIRST)) == key.as_bytes() {
                    let bytes = text::bytes(p.add(PAIR_SECOND));
                    data = if bytes.len() <= remaining {
                        Ok(bytes.to_vec())
                    } else {
                        Err("Declared level inputs exceed 64 KiB")
                    };
                }
            });
        }
    }
    data
}

pub(crate) unsafe fn restore_input(file: Ptr, record: &str, key: &str, value: &[u8]) {
    unsafe {
        if input_value(file, record, key, value.len()).as_deref() == Ok(value) {
            return;
        }
        let saved = with_text(record.as_bytes(), |name| {
            save_file_get_saved_level_deprecated(file, name)
        });
        with_text(key.as_bytes(), |key| {
            set_text(ffi::map_at_2(saved.add(SAVED_LEVEL_DATA), key), value)
        });
    }
}

pub(crate) unsafe fn level_record(file: Ptr, name: &str) -> Result<Vec<u8>, &'static str> {
    unsafe {
        let Some(record) = legacy_level(file, name) else {
            return Ok(Vec::new());
        };
        encode_records(std::iter::once(record))
            .map_err(|_| "Cannot snapshot the current map's save record")
    }
}

pub(crate) unsafe fn restore_level(
    file: Ptr,
    name: &str,
    saved: &[u8],
) -> Result<(), &'static str> {
    if !codec::level_archive(saved, Some(name)) {
        return Err("Recording contains a save for a different level");
    }
    unsafe {
        let existing = legacy_level(file, name);
        // Scripts can hold SavedLevel@ across ticks. Preserve its address
        // when rewinding and never replace the whole profile.
        if let Some(record) = existing {
            if level_record(file, name)? == saved {
                return Ok(());
            }
            saved_level_clear_data(record);
            record
                .add(SAVED_LEVEL_MD5)
                .cast::<[u8; 16]>()
                .write([0; 16]);
        }
        if !saved.is_empty() {
            Reader(saved)
                .visit(|entry| {
                    if let Some(record) = existing {
                        import_values(record, entry);
                    } else {
                        import_level(file.add(SAVE_FILE_LEVELS), entry);
                    }
                    Ok(())
                })
                .map_err(|_| "Cannot restore level progress")?;
        }
    }
    Ok(())
}

// SaveFile::WriteToFile
pub(crate) unsafe extern "C" fn save_file_write_to_file(this: Ptr, path: Ptr) -> bool {
    unsafe {
        let name = disk_path(text::bytes(path));
        if name.as_os_str().is_empty() {
            return false;
        }
        let bytes = match encode_save(this) {
            Ok(bytes) if bytes.len() <= i32::MAX as usize => bytes,
            _ => {
                eprintln!(
                    "Campaign save exceeds the file format limits ({})",
                    name.display()
                );
                return false;
            }
        };
        if let Err(e) = crate::save_io::replace(name, &bytes) {
            eprintln!("Could not commit campaign save {} ({e})", name.display());
            return false;
        }
        true
    }
}

// SaveFile::GetSavedLevelDeprecated
pub(crate) unsafe extern "C" fn save_file_get_saved_level_deprecated(this: Ptr, name: Ptr) -> Ptr {
    unsafe {
        {
            let range1: Ptr = this.add(SAVE_FILE_LEVELS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<256>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<256>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let level: Ptr = view::cursor(begin1);
                    {
                        if (ffi::std_equal(level.add(SAVED_LEVEL_CAMPAIGN_ID), c_text(c""))
                            && ffi::std_equal(level.add(SAVED_LEVEL_SAVE_CATEGORY), c_text(c"")))
                            && ffi::std_equal_2(level.add(SAVED_LEVEL_SAVE_NAME), name)
                        {
                            return level;
                        }
                    }
                }
                view::advance_cursor(begin1, 256);
            }
        }
        let new_level_storage = std::pin::pin!(Storage::<256>::new(Some(ffi::drop_saved_level)));
        let new_level = new_level_storage.create(|dst| {
            ffi::init_saved_level(dst);
        });
        ffi::basic_string_assign(new_level.add(SAVED_LEVEL_SAVE_NAME), name);
        ffi::vector_push_back_5(this.add(SAVE_FILE_LEVELS), new_level);
        view::elements::<256>(this.add(SAVE_FILE_LEVELS)).get(
            (view::elements::<256>(this.add(SAVE_FILE_LEVELS)).len()).wrapping_sub(1i32 as u64),
        )
    }
}

// SaveFile::GetSave
pub(crate) unsafe extern "C" fn save_file_get_save(
    this: Ptr,
    campaign_id: Ptr,
    save_category: Ptr,
    level_name: Ptr,
) -> Ptr {
    unsafe {
        {
            let range1: Ptr = this.add(SAVE_FILE_LEVELS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<256>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<256>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let level: Ptr = view::cursor(begin1);
                    {
                        if (ffi::std_equal_2(level.add(SAVED_LEVEL_CAMPAIGN_ID), campaign_id)
                            && ffi::std_equal_2(
                                level.add(SAVED_LEVEL_SAVE_CATEGORY),
                                save_category,
                            ))
                            && ffi::std_equal_2(level.add(SAVED_LEVEL_SAVE_NAME), level_name)
                        {
                            return level;
                        }
                    }
                }
                view::advance_cursor(begin1, 256);
            }
        }
        let new_level_storage = std::pin::pin!(Storage::<256>::new(Some(ffi::drop_saved_level)));
        let new_level = new_level_storage.create(|dst| {
            ffi::init_saved_level(dst);
        });
        ffi::basic_string_assign(new_level.add(SAVED_LEVEL_CAMPAIGN_ID), campaign_id);
        ffi::basic_string_assign(new_level.add(SAVED_LEVEL_SAVE_CATEGORY), save_category);
        ffi::basic_string_assign(new_level.add(SAVED_LEVEL_SAVE_NAME), level_name);
        ffi::vector_push_back_5(this.add(SAVE_FILE_LEVELS), new_level);
        view::elements::<256>(this.add(SAVE_FILE_LEVELS)).get(
            (view::elements::<256>(this.add(SAVE_FILE_LEVELS)).len()).wrapping_sub(1i32 as u64),
        )
    }
}

// SaveFile::GetSaveIndex
pub(crate) unsafe extern "C" fn save_file_get_save_index(this: Ptr, index: u64) -> Ptr {
    unsafe { view::elements::<256>(this.add(SAVE_FILE_LEVELS)).get(index) }
}

// SaveFile::GetSaveCount
pub(crate) unsafe extern "C" fn save_file_get_save_count(this: Ptr) -> u64 {
    unsafe { view::elements::<256>(this.add(SAVE_FILE_LEVELS)).len() }
}

// SaveFile::SaveExist
pub(crate) unsafe extern "C" fn save_file_save_exist(
    this: Ptr,
    campaign_id: Ptr,
    save_category: Ptr,
    level_name: Ptr,
) -> bool {
    unsafe {
        {
            let range1: Ptr = this.add(SAVE_FILE_LEVELS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<256>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<256>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let level: Ptr = view::cursor(begin1);
                    {
                        if (ffi::std_equal_2(level.add(SAVED_LEVEL_CAMPAIGN_ID), campaign_id)
                            && ffi::std_equal_2(
                                level.add(SAVED_LEVEL_SAVE_CATEGORY),
                                save_category,
                            ))
                            && ffi::std_equal_2(level.add(SAVED_LEVEL_SAVE_NAME), level_name)
                        {
                            return true;
                        }
                    }
                }
                view::advance_cursor(begin1, 256);
            }
        }
        false
    }
}

// SaveFile::Clear
pub(crate) unsafe extern "C" fn save_file_clear(this: Ptr) {
    unsafe {
        ffi::vector_clear(this.add(SAVE_FILE_LEVELS));
        *this.add(SAVE_FILE_LOADED_VERSION).cast::<u16>() = 0i32 as u16;
    }
}

// SaveFile::SetWriteFile
pub(crate) unsafe extern "C" fn save_file_set_write_file(this: Ptr, filepath: Ptr) {
    unsafe {
        ffi::basic_string_assign(this.add(SAVE_FILE_FILEPATH), filepath);
    }
}

// SaveFile::WriteInPlace
pub(crate) unsafe extern "C" fn save_file_write_in_place(this: Ptr) -> bool {
    unsafe {
        if crate::timeline::access() != crate::timeline::Access::Live {
            return true;
        }
        if crate::timeline::persistence::defer() {
            save_file_queue_write_in_place(this);
            return true;
        }
        if view::characters(this.add(SAVE_FILE_FILEPATH)).is_empty() {
            return false;
        }
        {
            crate::logging::Line::new(INFO, b"__", b"save.cpp", 258)
                .bytes(b"Saving data file to: ")
                .text(this.add(SAVE_FILE_FILEPATH))
                .newline();
        }

        save_file_write_to_file(this, this.add(SAVE_FILE_FILEPATH))
    }
}

// SaveFile::QueueWriteInPlace
pub(crate) unsafe extern "C" fn save_file_queue_write_in_place(this: Ptr) {
    unsafe {
        *this.add(SAVE_FILE_QUEUE_WRITE_IN_PLACE).cast::<bool>() = true;
    }
}

// SaveFile::ExecuteQueuedWrite
pub(crate) unsafe extern "C" fn save_file_execute_queued_write(this: Ptr) {
    unsafe {
        if queued(this, None) && !crate::timeline::persistence::defer() {
            ffi::save_file_write_in_place(this);
            *this.add(SAVE_FILE_QUEUE_WRITE_IN_PLACE).cast::<bool>() = false;
        }
    }
}

// SaveFile::GetLoadedVersion
pub(crate) unsafe extern "C" fn save_file_get_loaded_version(this: Ptr) -> u32 {
    unsafe { *this.add(SAVE_FILE_LOADED_VERSION).cast::<u16>() as u32 }
}

// Optional mod diagnostics. Read the names only, never the field contents.
// A script may call several of these getters on every simulation step.
#[inline]
unsafe fn trace_read(level: Ptr, key: Ptr, kind: &'static str) {
    static ENABLED: std::sync::LazyLock<bool> =
        std::sync::LazyLock::new(|| std::env::var_os("LICH_TRACE_SAVE_READS").is_some());
    if *ENABLED {
        unsafe {
            if text::bytes(level.add(SAVED_LEVEL_CAMPAIGN_ID)).is_empty()
                && text::bytes(level.add(SAVED_LEVEL_SAVE_CATEGORY)).is_empty()
            {
                crate::timeline::persistence::observe_read(
                    text::bytes(level.add(SAVED_LEVEL_SAVE_NAME)),
                    text::bytes(key),
                    kind,
                );
            }
        }
    }
}

// SavedLevel::GetValue
pub(crate) unsafe extern "C" fn saved_level_get_value(this: Ptr, key_value: Ptr) -> Ptr {
    unsafe {
        trace_read(this, key_value, "string");
        ffi::map_at_2(this.add(SAVED_LEVEL_DATA), key_value)
    }
}

// SavedLevel::SetValue
pub(crate) unsafe extern "C" fn saved_level_set_value(this: Ptr, key_value: Ptr, val: Ptr) {
    unsafe {
        ffi::basic_string_assign(ffi::map_at_2(this.add(SAVED_LEVEL_DATA), key_value), val);
    }
}

// SavedLevel::SetArrayValue
pub(crate) unsafe extern "C" fn saved_level_set_array_value(
    this: Ptr,
    key_value: Ptr,
    index: i32,
    val: Ptr,
) {
    unsafe {
        let v: Ptr = ffi::map_at_3(this.add(SAVED_LEVEL_ARRAY_DATA), key_value);
        if !((index >= 0i32) && (index <= 32000i32)) {
            {
                crate::logging::Line::new(FATAL, b"__", b"save.cpp", 298)
                    .bytes(b"Failed assert \x22index >= 0 && index <= 32000\x22")
                    .newline();
            }
        }
        if (index as u64) < view::elements::<32>(v).len() {
            ffi::basic_string_assign(view::elements::<32>(v).get(index as u64), val);
        } else {
            while view::elements::<32>(v).len() < (index as u64) {
                {
                    crate::logging::Line::new(WARNING, b"__", b"save.cpp", 304)
                        .bytes(b"Told to set value \x22")
                        .text(val)
                        .bytes(b"\x22 on index ")
                        .number((index) as i32)
                        .bytes(b" in ")
                        .text(key_value)
                        .bytes(b" but currently only have ")
                        .number((view::elements::<32>(v).len()) as u64)
                        .bytes(b" elements, padding with an empty string")
                        .newline();
                }
                {
                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::vector_push_back_6(
                        v,
                        tmp_4.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c""));
                        }),
                    );
                }
            }
            ffi::vector_push_back_7(v, val);
        }
    }
}

// SavedLevel::DeleteArrayValue
pub(crate) unsafe extern "C" fn saved_level_delete_array_value(
    this: Ptr,
    key_value: Ptr,
    index: i32,
) {
    unsafe {
        let mut shift: bool = false;
        let v: Ptr = ffi::map_at_3(this.add(SAVED_LEVEL_ARRAY_DATA), key_value);
        {
            let mut i: u64 = 0i32 as u64;
            while i < view::elements::<32>(v).len() {
                {
                    if shift {
                        ffi::basic_string_assign(
                            view::elements::<32>(v).get(i.wrapping_sub(1i32 as u64)),
                            view::elements::<32>(v).get(i),
                        );
                    } else {
                        if i == (index as u64) {
                            shift = true;
                        }
                    }
                }
                i = i.wrapping_add(1u64);
            }
        }
    }
}

// SavedLevel::AppendArrayValueIfUnique
pub(crate) unsafe extern "C" fn saved_level_append_array_value_if_unique(
    this: Ptr,
    key_value: Ptr,
    val: Ptr,
) {
    unsafe {
        if (ffi::saved_level_array_contains_value(this, key_value, val) as i32) == (false as i32) {
            ffi::saved_level_append_array_value(this, key_value, val);
        }
    }
}

// SavedLevel::AppendArrayValue
pub(crate) unsafe extern "C" fn saved_level_append_array_value(
    this: Ptr,
    key_value: Ptr,
    val: Ptr,
) {
    unsafe {
        let v: Ptr = ffi::map_at_3(this.add(SAVED_LEVEL_ARRAY_DATA), key_value);
        ffi::vector_push_back_7(v, val);
    }
}

// SavedLevel::ArrayContainsValue
pub(crate) unsafe extern "C" fn saved_level_array_contains_value(
    this: Ptr,
    key_value: Ptr,
    val: Ptr,
) -> bool {
    unsafe {
        let v: Ptr = ffi::map_at_3(this.add(SAVED_LEVEL_ARRAY_DATA), key_value);
        {
            let range1: Ptr = v;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let i: Ptr = view::cursor(begin1);
                    {
                        if ffi::std_equal_2(i, val) {
                            return true;
                        }
                    }
                }
                view::advance_cursor(begin1, 32);
            }
        }
        false
    }
}

// SavedLevel::GetArraySize
pub(crate) unsafe extern "C" fn saved_level_get_array_size(this: Ptr, key_value: Ptr) -> u32 {
    unsafe {
        trace_read(this, key_value, "array");
        let v: Ptr = ffi::map_at_3(this.add(SAVED_LEVEL_ARRAY_DATA), key_value);
        view::elements::<32>(v).len() as u32
    }
}

// SavedLevel::GetArrayValue
pub(crate) unsafe extern "C" fn saved_level_get_array_value(
    output: Ptr,
    this: Ptr,
    key_value: Ptr,
    index: i32,
) -> Ptr {
    unsafe {
        trace_read(this, key_value, "array");
        let v: Ptr = ffi::map_at_3(this.add(SAVED_LEVEL_ARRAY_DATA), key_value);
        if (index as u64) < view::elements::<32>(v).len() {
            ffi::init_basic_string_3(output, view::elements::<32>(v).get(index as u64));
            output
        } else {
            ffi::init_basic_string_4(output);
            output
        }
    }
}

// SavedLevel::GetArray
pub(crate) unsafe extern "C" fn saved_level_get_array(
    output: Ptr,
    this: Ptr,
    key_value: Ptr,
) -> Ptr {
    unsafe {
        trace_read(this, key_value, "array");
        ffi::init_vector_7(
            output,
            ffi::map_at_3(this.add(SAVED_LEVEL_ARRAY_DATA), key_value),
        );
        output
    }
}

// SavedLevel::SetInt32Value
pub(crate) unsafe extern "C" fn saved_level_set_int32_value(this: Ptr, key_value: Ptr, value: i32) {
    unsafe {
        *(ffi::map_at_4(this.add(SAVED_LEVEL_DATA_INT32), key_value)).cast::<u32>() = value as u32;
    }
}

// SavedLevel::GetInt32Value
pub(crate) unsafe extern "C" fn saved_level_get_int32_value(this: Ptr, key_value: Ptr) -> i32 {
    unsafe {
        trace_read(this, key_value, "int32");
        *(ffi::map_at_4(this.add(SAVED_LEVEL_DATA_INT32), key_value)).cast::<u32>() as i32
    }
}

// SavedLevel::HasInt32Value
pub(crate) unsafe extern "C" fn saved_level_has_int32_value(this: Ptr, key_value: Ptr) -> bool {
    unsafe {
        trace_read(this, key_value, "int32");
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_3(
                tmp.create(|dst| {
                    ffi::map_find(dst, this.add(SAVED_LEVEL_DATA_INT32), key_value);
                }),
                tmp_2.create(|dst| {
                    ffi::map_end_3(dst, this.add(SAVED_LEVEL_DATA_INT32));
                }),
            )
        }
    }
}

// SavedLevel::SetKey
pub(crate) unsafe extern "C" fn saved_level_set_key(
    this: Ptr,
    campaign_id: Ptr,
    save_category: Ptr,
    level_name: Ptr,
) {
    unsafe {
        ffi::basic_string_assign(this.add(SAVED_LEVEL_CAMPAIGN_ID), campaign_id);
        ffi::basic_string_assign(this.add(SAVED_LEVEL_SAVE_CATEGORY), save_category);
        ffi::basic_string_assign(this.add(SAVED_LEVEL_SAVE_NAME), level_name);
    }
}

// SavedLevel::ClearData
pub(crate) unsafe extern "C" fn saved_level_clear_data(this: Ptr) {
    unsafe {
        ffi::map_clear(this.add(SAVED_LEVEL_DATA));
        ffi::map_clear_2(this.add(SAVED_LEVEL_ARRAY_DATA));
        ffi::map_clear_3(this.add(SAVED_LEVEL_DATA_INT32));
    }
}

// SavedLevel::GetArrayDataMap
pub(crate) unsafe extern "C" fn saved_level_get_array_data_map(this: Ptr) -> Ptr {
    unsafe { this.add(SAVED_LEVEL_ARRAY_DATA) }
}

// SavedLevel::GetDataMap
pub(crate) unsafe extern "C" fn saved_level_get_data_map(this: Ptr) -> Ptr {
    unsafe { this.add(SAVED_LEVEL_DATA) }
}

pub(crate) use codec::VERSION as CURRENT_VERSION;

#[cfg(test)]
mod archive_tests {
    use super::*;

    #[test]
    fn complete_main_beats_temporary_and_corrupt_input_never_wins() {
        let base =
            std::env::temp_dir().join(format!("lich-campaign-recovery-{}", std::process::id()));
        std::fs::create_dir(&base).unwrap();
        let path = base.join("savefile.sav3");
        let backup = base.join("savefile.sav3_temp");
        let valid = b"Overgrowth Save\x03\0\0\0";
        let older = b"Overgrowth Save\0\0\0\0";
        let read = || {
            let mut result = None;
            load_archive(&path, |bytes| {
                result = Reader(bytes).visit(|_| Ok(())).ok();
                result.is_some()
            })
            .map(|_| result.unwrap())
        };
        std::fs::write(&backup, older).unwrap();
        assert_eq!(read().unwrap(), 0);
        crate::save_io::replace(&path, valid).unwrap();
        assert_eq!(read().unwrap(), 3);
        std::fs::write(&path, &valid[..valid.len() - 1]).unwrap();
        assert_eq!(read().unwrap(), 0);
        std::fs::write(&backup, b"broken").unwrap();
        assert_eq!(read().unwrap_err().kind(), io::ErrorKind::InvalidData);
        std::fs::remove_dir_all(base).unwrap();
    }
}
