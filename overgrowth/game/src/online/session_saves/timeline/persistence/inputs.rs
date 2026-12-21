//! Per-level inputs for local playback. A level may import selected settings
//! from other save records. Never infer permission from the recording itself.
use super::{Ptr, savefile};
use lichenthrope_storage::OsStrExt;
use serde::{Deserialize, Serialize};
use std::{ffi::OsStr, fs, io::Read, path::Path};

const MAX_FILE: usize = 8192;
const MAX_KEYS: usize = 32;
const MAX_VALUES: usize = 64 * 1024;
const INVALID: &str = "Invalid level replay input declaration";

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Field {
    record: String,
    key: String,
}
impl Field {
    fn valid(&self) -> bool {
        [&self.record, &self.key]
            .into_iter()
            .all(|s| !s.trim().is_empty() && s.len() <= 128 && !s.chars().any(char::is_control))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Declaration {
    strings: Vec<Field>,
}

#[derive(Default)]
pub(super) struct Selection {
    name: String,
    fields: Vec<Field>,
    // Diagnostics stay out of the timeline, checkpoints and simulation hash.
    observed: std::collections::BTreeSet<(&'static str, Field)>,
    omitted: bool,
}

#[derive(Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct History {
    level: Vec<u8>,
    inputs: Vec<(Field, Vec<u8>)>,
}

impl History {
    pub fn is_empty(&self) -> bool {
        self.level.is_empty() && self.inputs.is_empty()
    }

    pub fn valid(&self) -> bool {
        savefile::codec::level_archive(&self.level, None)
            && self.inputs.len() <= MAX_KEYS
            && self.inputs.windows(2).all(|w| w[0].0 < w[1].0)
            && self.inputs.iter().all(|(field, _)| field.valid())
            && self.inputs.iter().map(|(_, v)| v.len()).sum::<usize>() <= MAX_VALUES
    }
}

impl Selection {
    pub(super) fn level(name: String) -> Self {
        Self {
            name,
            ..Self::default()
        }
    }

    pub(super) fn read_event(
        &mut self,
        record: &[u8],
        key: &[u8],
        kind: &'static str,
    ) -> Option<serde_json::Value> {
        if self.name.is_empty() {
            return None;
        }
        let field = (record.len() <= 128 && key.len() <= 128)
            .then(|| Field {
                record: std::str::from_utf8(record).unwrap_or_default().to_owned(),
                key: std::str::from_utf8(key).unwrap_or_default().to_owned(),
            })
            .filter(Field::valid);
        if let Some(field) = field {
            let scope = if field.record == self.name {
                "level"
            } else if kind == "string" && self.fields.binary_search(&field).is_ok() {
                "declared"
            } else {
                "external"
            };
            let entry = (kind, field);
            if self.observed.contains(&entry) {
                return None;
            }
            if self.observed.len() < 256 {
                let event = serde_json::json!({"scope":scope, "kind":kind, "field":entry.1});
                self.observed.insert(entry);
                return Some(event);
            }
        }
        (!std::mem::replace(&mut self.omitted, true))
            .then(|| serde_json::json!({"scope":"omitted"}))
    }

    fn declare(&mut self, bytes: &[u8]) -> Result<(), &'static str> {
        if bytes.len() > MAX_FILE {
            return Err(INVALID);
        }
        let mut fields = serde_json::from_slice::<Declaration>(bytes)
            .map_err(|_| INVALID)?
            .strings;
        fields.sort_unstable();
        if fields.is_empty()
            || fields.len() > MAX_KEYS
            || fields.windows(2).any(|w| w[0] == w[1])
            || fields.iter().any(|f| !f.valid() || f.record == self.name)
        {
            return Err(INVALID);
        }
        self.fields = fields;
        Ok(())
    }

    pub(super) fn read_declaration(
        &mut self,
        level: &crate::AssetPath,
    ) -> Result<(), &'static str> {
        if !level.valid() || level.resolved().is_empty() {
            return Ok(());
        }
        // Read only beside the resolved XML, never from another override
        // earlier in the search path or from a path provided by a viewer.
        let path = Path::new(OsStr::from_bytes(level.resolved())).with_extension("replay.json");
        let meta = match fs::symlink_metadata(&path) {
            Ok(meta) => meta,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(_) => return Err("Cannot inspect level replay settings"),
        };
        if !meta.is_file() || meta.len() > MAX_FILE as u64 {
            return Err(INVALID);
        }
        let mut bytes = Vec::new();
        fs::File::open(&path)
            .map_err(|_| INVALID)?
            .take((MAX_FILE + 1) as u64)
            .read_to_end(&mut bytes)
            .map_err(|_| INVALID)?;
        self.declare(&bytes)
    }

    pub(super) unsafe fn capture(&self, file: Ptr) -> Result<History, &'static str> {
        let level = unsafe { savefile::level_record(file, &self.name)? };
        if !savefile::codec::level_archive(&level, Some(&self.name)) {
            return Err("Level save exceeds the recording limits");
        }
        let mut remaining = MAX_VALUES;
        let mut inputs = Vec::with_capacity(self.fields.len());
        for field in &self.fields {
            let bytes =
                unsafe { savefile::input_value(file, &field.record, &field.key, remaining)? };
            remaining -= bytes.len();
            inputs.push((field.clone(), bytes));
        }
        Ok(History { level, inputs })
    }

    fn accepts(&self, history: &History) -> bool {
        history.valid()
            && self.fields.iter().eq(history.inputs.iter().map(|(f, _)| f))
            && savefile::codec::level_archive(&history.level, Some(&self.name))
    }

    // The initial state of a linked game has no private imports. Track
    // subsequent changes to the declared settings for rollback on each peer.
    pub(super) unsafe fn restore_initial(
        &self,
        file: Ptr,
        mut history: History,
    ) -> Result<(), &'static str> {
        if history.is_empty() {
            history.inputs = self
                .fields
                .iter()
                .cloned()
                .map(|field| (field, vec![]))
                .collect();
        }
        unsafe { self.restore(file, &history) }
    }

    pub(super) unsafe fn restore(&self, file: Ptr, history: &History) -> Result<(), &'static str> {
        if !self.accepts(history) {
            return Err("Recording does not match this level's declared replay inputs");
        }
        unsafe {
            savefile::restore_level(file, &self.name, &history.level)?;
            for (field, bytes) in &history.inputs {
                savefile::restore_input(file, &field.record, &field.key, bytes);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_diagnostics_distinguish_types_and_never_extend_the_selection() {
        let mut scope = Selection::level("grove".into());
        scope
            .declare(br#"{"strings":[{"record":"rules","key":"size"}]}"#)
            .unwrap();
        let fields = scope.fields.clone();
        for (record, kind, label) in [
            ("grove", "array", "level"),
            ("rules", "string", "declared"),
            ("rules", "int32", "external"),
            ("custom", "string", "external"),
        ] {
            let event = scope.read_event(record.as_bytes(), b"size", kind).unwrap();
            assert_eq!(event["scope"], label);
            assert_eq!(event["field"]["record"], record);
            assert!(scope.read_event(record.as_bytes(), b"size", kind).is_none());
        }
        for i in 0..252 {
            assert!(
                scope
                    .read_event(b"grove", i.to_string().as_bytes(), "string")
                    .is_some()
            );
        }
        assert_eq!(
            scope.read_event(b"x", b"y", "string").unwrap()["scope"],
            "omitted"
        );
        assert!(scope.read_event(b"x", b"\n", "string").is_none());
        assert_eq!(scope.fields, fields);
    }

    #[test]
    fn a_film_cannot_choose_what_other_records_to_restore() {
        let mut scope = Selection::level("grove".into());
        scope.declare(br#"{"strings":[{"record":"world","key":"difficulty"},{"record":"options","key":"season"}]}"#).unwrap();
        let mut film = History::default();
        assert!(!scope.accepts(&film));
        film.inputs = scope
            .fields
            .iter()
            .cloned()
            .map(|field| (field, vec![]))
            .collect();
        assert!(scope.accepts(&film));
        assert!(!Selection::level("grove".into()).accepts(&film));
        film.inputs[0].1.resize(MAX_VALUES, 1);
        assert!(scope.accepts(&film));
        film.inputs[1].1.push(1);
        assert!(!film.valid());
        film.inputs[1].1.clear();
        film.inputs[0].0.key = "unrelated".into();
        assert!(!scope.accepts(&film));
    }

    #[test]
    fn no_implicit_imports_or_duplicate_names() {
        let mut scope = Selection::level("grove".into());
        for input in [
            r#"{"strings":[]}"#,
            r#"{"strings":[{"record":"grove","key":"again"}]}"#,
            r#"{"strings":[{"record":"other","key":""}]}"#,
            r#"{"strings":[{"record":"other","key":"a"},{"key":"a","record":"other"}]}"#,
            r#"{"strings":[{"record":"other","key":"a","whole_save":true}]}"#,
        ] {
            assert!(scope.declare(input.as_bytes()).is_err());
        }
        assert!(scope.declare(&[b' '; MAX_FILE + 1]).is_err());
        assert!(scope.accepts(&History::default()));
    }
}
