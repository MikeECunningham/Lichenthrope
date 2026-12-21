// Based on Internal/assetpreload.cpp, copyright 2022 Wolfire Games LLC.
// SPDX-License-Identifier: Apache-2.0
//! Only the engine owner resolves mounts and creates assets. The IO task
//! owns a filesystem path and produces immutable rows with no scene handles.
#![forbid(unsafe_code)]

use super::filesystem;
use crate::asset::assetmanagerthreadhandler::ReadAhead;
use crate::xml::parsers::levelassetspreloadparser::Manifest;
use lichenthrope_storage::OsStrExt;
use std::{ffi::OsStr, path::PathBuf, sync::Arc};

static TABLE: ReadAhead<Manifest> = ReadAhead::new();

pub(crate) fn initialize() {
    crate::images::raster::set_flip(true);
    reload();
}

pub(crate) fn reload() {
    let file = filesystem::locate(c"Data/preload.xml", 1, true);
    if file.valid() {
        let path = PathBuf::from(OsStr::from_bytes(file.resolved()));
        TABLE.replace(move || {
            std::fs::read(&path)
                .and_then(|data| Manifest::parse(&data))
                .unwrap_or_else(|error| {
                    eprintln!("Cannot preload {} ({error})", path.display());
                    Manifest::default()
                })
        });
    } else {
        clear();
    }
}

pub(crate) fn clear() {
    TABLE.clear();
}

pub(crate) fn current() -> Arc<Manifest> {
    TABLE.snapshot().unwrap_or_default()
}
