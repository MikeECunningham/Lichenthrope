// SPDX-License-Identifier: Apache-2.0
//! Lobby rulesets and map ancestry. The local catalog never crosses the
//! network. Peers get only the chosen settings, name and description.
use super::presets::{Setting, defaults};
use serde_json::{Value as J, json};
use std::{
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
};

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && !name.starts_with(' ')
        && !name.ends_with(' ')
        && !name.bytes().any(|b| b.is_ascii_control())
        && name != "Custom"
}

fn valid_description(text: &str) -> bool {
    text.len() <= 512 && !text.contains('\0')
}

fn reserved(mode: &str, name: &str) -> bool {
    name.eq_ignore_ascii_case("Custom")
        || defaults(mode)
            .iter()
            .any(|p| name.eq_ignore_ascii_case(p.name))
}

// Scripts and cards created before the mode renames use display names.
pub(super) fn alias<'a>(mode: &str, name: &'a str) -> &'a str {
    match (mode, name) {
        ("deathmatch", "Slayer")
        | ("team_deathmatch", "Team Slayer")
        | ("juggernaut", "Juggernaut") => defaults(mode)[0].name,
        ("deathmatch", "Shadow slayer") => "Shadow deathmatch",
        ("juggernaut", "Ninjanaut") => "Night Wolf",
        _ => name,
    }
}

pub(super) fn builtins(
    mode: &str,
    name: &str,
    index: impl Fn(&str, i32) -> i32,
    category: impl Fn(&str) -> i32,
) -> Option<J> {
    let preset = defaults(mode).iter().find(|p| p.name == name)?;
    let mut values = json!({});
    for &(key, value) in preset.values {
        let value = match value {
            Setting::Choice(v) => v,
            Setting::Category(id) => category(id),
        };
        if key.starts_with("og-online-") || matches!(mode, "survival" | "wolfire_survivors") {
            values[key] = json!(value);
        } else {
            let i = index(key, value);
            if i >= 0 {
                values[format!("pvp.{mode}.{key}")] = json!(i);
            }
        }
    }
    Some(values)
}

fn load(path: &Path) -> io::Result<J> {
    let mut library: J = serde_json::from_slice(&fs::read(path)?)?;
    let groups = library.as_object_mut().ok_or(io::ErrorKind::InvalidData)?;
    if groups.values().any(|v| !v.is_object()) {
        return Err(io::ErrorKind::InvalidData.into());
    }
    // Split legacy Survival presets in memory. Never overwrite a player's
    // existing preset or shadow a built-in with the same name.
    let mut stream = Vec::new();
    if let Some(waves) = groups.get_mut("survival").and_then(J::as_object_mut) {
        waves.retain(|name, value| {
            if let Some(fields) = value.as_object_mut()
                && fields.remove("og-online-survival.continuous") == Some(json!(1))
            {
                stream.push((name.clone(), value.take()));
                return false;
            }
            true
        });
    }
    for (name, settings) in stream {
        let dest = groups.entry("wolfire_survivors").or_insert_with(|| json!({}));
        let mut key = name.clone();
        let mut n = 1;
        while dest.get(&key).is_some() || reserved("wolfire_survivors", &key) {
            key = format!("{name} (import {n})");
            if key.len() > 64 {
                key = format!("Imported Survivors {n}");
            }
            n += 1;
        }
        dest[key] = settings;
    }
    for mode in ["deathmatch", "team_deathmatch", "juggernaut"] {
        let Some(group) = groups.get_mut(mode).and_then(J::as_object_mut) else {
            continue;
        };
        let conflicts = group
            .keys()
            .filter(|name| valid_name(name) && reserved(mode, name))
            .cloned()
            .collect::<Vec<_>>();
        for name in conflicts {
            let mut renamed = format!("{name} (custom)");
            let mut n = 2;
            while group.contains_key(&renamed) {
                renamed = format!("{name} (custom {n})");
                n += 1;
            }
            if let Some(v) = group.remove(&name) {
                group.insert(renamed, v);
            }
        }
    }
    Ok(library)
}

pub(super) struct Library {
    groups: J,
    writable: bool,
    path: PathBuf,
}
impl Library {
    pub(super) fn open(root: &Path) -> Self {
        let path = root.join("Data/rulesets.json");
        let mut result = Self {
            groups: json!({}),
            path,
            writable: false,
        };
        if !root.as_os_str().is_empty() {
            match load(&result.path) {
                Ok(v) => {
                    result.groups = v;
                    result.writable = true;
                }
                Err(e) => result.writable = e.kind() == io::ErrorKind::NotFound,
            }
        }
        result
    }

    fn store(&mut self, next: J) -> io::Result<()> {
        if !self.writable {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let mut data = serde_json::to_vec(&next)?;
        data.push(b'\n');
        crate::save_io::replace(&self.path, &data)?;
        self.groups = next;
        Ok(())
    }

    pub(super) fn custom(&self, mode: &str, name: &str) -> bool {
        self.groups[mode].get(name).is_some() && valid_name(name) && !reserved(mode, name)
    }
    pub(super) fn save(
        &mut self,
        mode: &str,
        name: &str,
        description: &str,
        mut options: J,
    ) -> bool {
        if !valid_name(name)
            || reserved(mode, name)
            || alias(mode, name) != name
            || !valid_description(description)
            || !options.is_object()
            || options.get("@variant").is_some()
        {
            return false;
        }
        if !description.is_empty() {
            options["@description"] = json!(description);
        }
        let mut next = self.groups.clone();
        next[mode][name] = options;
        self.store(next).is_ok()
    }
    pub(super) fn delete(&mut self, mode: &str, name: &str) -> bool {
        if !self.custom(mode, name) {
            return false;
        }
        let mut next = self.groups.clone();
        if let Some(group) = next[mode].as_object_mut() {
            group.remove(name);
        }
        self.store(next).is_ok()
    }

    pub(super) fn settings(&self, mode: &str, name: &str) -> Option<(J, J)> {
        let mut options = self.groups[mode].get(name)?.clone();
        let obj = options.as_object_mut()?;
        if obj.contains_key("@variant") {
            return None;
        }
        let config = obj.remove("@match").unwrap_or_else(|| json!({}));
        obj.remove("@description");
        Some((options, config))
    }

    pub(super) fn names(&self, mode: &str, host: bool) -> Vec<&str> {
        let mut out = defaults(mode).iter().map(|p| p.name).collect::<Vec<_>>();
        if host && let Some(group) = self.groups[mode].as_object() {
            out.extend(
                group
                    .keys()
                    .filter(|k| valid_name(k) && !reserved(mode, k))
                    .map(String::as_str),
            );
        }
        out
    }

    pub(super) fn description<'a>(
        &'a self,
        mode: &str,
        requested: &str,
        host: bool,
        selected: &str,
        remote: &'a str,
    ) -> &'a str {
        let name = alias(mode, requested);
        if let Some(p) = defaults(mode).iter().find(|p| p.name == name) {
            return p.description;
        }
        if host && let Some(value) = self.groups[mode].get(name) {
            return value["@description"]
                .as_str()
                .filter(|s| valid_description(s))
                .unwrap_or("");
        }
        if selected == name { remote } else { "" }
    }
}

pub(super) fn map_name(path: &str) -> Option<&str> {
    let base = path.rsplit(['/', '\\']).next()?.strip_suffix(".xml")?;
    (!base.is_empty()).then_some(base)
}

// Match the local saved-level catalogue. Walk from the write directory,
// never through a mod mount, a symlink or a Windows junction.
pub(super) fn delete_map(root: &Path, path: &str) -> bool {
    let Some(relative) = path.strip_prefix("Data/Levels/") else {
        return false;
    };
    if root.as_os_str().is_empty()
        || path.contains(['\\', ':', '\0'])
        || map_name(path).is_none()
        || relative.split_once('/').is_some_and(|(dir, _)| {
            dir.eq_ignore_ascii_case("_online") || dir.eq_ignore_ascii_case("_gen")
        })
    {
        return false;
    }
    let mut file = root.to_owned();
    let mut parts = path.split('/').peekable();
    while let Some(part) = parts.next() {
        if matches!(part, "" | "." | "..") {
            return false;
        }
        file.push(part);
        let Ok(metadata) = file.symlink_metadata() else {
            return false;
        };
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if metadata.file_attributes() & 0x400 != 0 {
                return false;
            }
        }
        if parts.peek().is_none() {
            return metadata.is_file() && fs::remove_file(file).is_ok();
        }
        if !metadata.is_dir() {
            return false;
        }
    }
    false
}

fn level(path: &str) -> bool {
    path.starts_with("Data/Levels/") && !path.contains("..") && !path.contains('\0')
}

// The map editor emits the VariantOf element near the start of the file.
// Bound I/O even when the map contains megabytes of terrain data.
pub(super) fn parent_xml(root: &Path, path: &str) -> Option<Vec<u8>> {
    if !level(path) || map_name(path).is_none() || root.as_os_str().is_empty() {
        return None;
    }
    read_parent_xml(&root.join(path))
}

fn read_parent_xml(file: &Path) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(file)
        .ok()?
        .take(8192)
        .read_to_end(&mut bytes)
        .ok()?;
    let prefix = bytes.split(|b| *b == 0).next()?;
    let start = prefix.windows(11).position(|s| s == b"<VariantOf>")?;
    let tail = &prefix[start..];
    let end = tail.windows(12).position(|s| s == b"</VariantOf>")? + 12;
    Some(tail[..end].to_vec())
}

pub(super) fn parent(root: &Path, path: &str) -> Option<String> {
    parent_name(&parent_xml(root, path)?)
}

// Resolve the exact file loaded by the scene, including mod and peer maps.
// A same-named private build on this machine may have a different parent.
pub(crate) fn mounted_parent(file: &Path) -> Option<String> {
    parent_name(&read_parent_xml(file)?)
}

fn parent_name(bytes: &[u8]) -> Option<String> {
    let content = std::str::from_utf8(bytes)
        .ok()?
        .strip_prefix("<VariantOf>")?
        .strip_suffix("</VariantOf>")?
        .trim();
    let parent = if let Some(s) = content
        .strip_prefix("<![CDATA[")
        .and_then(|s| s.strip_suffix("]]>"))
    {
        s.to_owned()
    } else {
        if content.contains('<') {
            return None;
        }
        quick_xml::escape::unescape(content).ok()?.into_owned()
    };
    level(&parent).then_some(parent)
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            let dir = std::env::temp_dir().join(format!(
                "lich-rules-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            fs::create_dir(&dir).unwrap();
            fs::create_dir_all(dir.join("Data/Levels")).unwrap();
            Self(dir)
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    #[test]
    fn delete_only_local_level_files() {
        let root = Fixture::new();
        let levels = root.0.join("Data/Levels");
        fs::write(root.0.join("Data/other.xml"), "keep").unwrap();
        for folder in ["_online", "_gen", "My builds"] {
            fs::create_dir(levels.join(folder)).unwrap();
            fs::write(levels.join(folder).join("test.xml"), "level").unwrap();
        }
        for path in [
            "Data/Levels/_online/test.xml",
            "Data/Levels/_gen/test.xml",
            "Data/Levels/../other.xml",
            "Data/Levels/./My builds/test.xml",
            "Data/other.xml",
        ] {
            assert!(!delete_map(&root.0, path));
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(levels.join("My builds"), levels.join("link")).unwrap();
            assert!(!delete_map(&root.0, "Data/Levels/link/test.xml"));
        }
        assert!(delete_map(&root.0, "Data/Levels/My builds/test.xml"));
        assert!(!levels.join("My builds/test.xml").exists());
        assert!(root.0.join("Data/other.xml").is_file());
    }

    #[test]
    fn presets_keep_legacy_aliases_and_raw_indices() {
        assert_eq!(alias("deathmatch", "Slayer"), "Deathmatch");
        assert_eq!(alias("juggernaut", "Ninjanaut"), "Night Wolf");
        assert_eq!(defaults("ctf")[0].name, "Multi-flag");
        assert_eq!(defaults("infection").len(), 7);
        let blades = builtins(
            "deathmatch",
            "Blades only",
            |_, v| v + 10,
            |name| {
                assert_eq!(name, "sword");
                7
            },
        )
        .unwrap();
        assert_eq!(blades["pvp.deathmatch.base.weapon1"], 17);
        let last = builtins("deathmatch", "Last life", |_, _| 22, |_| 0).unwrap();
        assert_eq!(last["og-online-deathmatch.lives"], 1);
        assert_eq!(last["pvp.deathmatch.base.bone"], 22);
        let flu = builtins("infection", "Flu d'etat", |_, v| v, |_| 0).unwrap();
        assert_eq!(flu["pvp.infection.conversion_win"], 1);
        assert_eq!(flu["pvp.infection.human_kill"], 0);
    }

    #[test]
    fn disk_roundtrip_and_host_privacy() {
        let root = Fixture::new();
        let mut l = Library::open(&root.0);
        for name in [
            "Deathmatch",
            "dEaThMaTcH",
            "Slayer",
            "Shadow slayer",
            "Custom",
            " bad",
            "bad\n",
            "",
        ] {
            assert!(!l.save("deathmatch", name, "", json!({})));
        }
        assert!(!l.save("deathmatch", "Choice", &"x".repeat(513), json!({})));
        assert!(!l.save("deathmatch", "Choice", "bad\0", json!({})));
        for i in 100..124 {
            assert!(l.save(
                "deathmatch",
                &format!("Season {i}"),
                "Fog",
                json!({"pvp.deathmatch.base.damage":i-100})
            ));
        }
        assert!(l.save(
            "survival",
            "Quiet",
            "",
            json!({"seed":17,"@match":{"coop":true}})
        ));
        let mut l = Library::open(&root.0);
        let names = l.names("deathmatch", true);
        assert_eq!(names.len(), 29);
        assert_eq!(names[5], "Season 100");
        assert_eq!(names[28], "Season 123");
        assert_eq!(l.names("deathmatch", false).len(), 5);
        assert_eq!(
            l.description("deathmatch", "Season 123", true, "", ""),
            "Fog"
        );
        assert_eq!(l.description("deathmatch", "Season 123", false, "", ""), "");
        assert_eq!(
            l.description("deathmatch", "Season 123", false, "Season 123", "Rain"),
            "Rain"
        );
        assert_eq!(
            l.settings("survival", "Quiet"),
            Some((json!({"seed":17}), json!({"coop":true})))
        );
        assert!(l.delete("survival", "Quiet"));
        assert!(!l.delete("survival", "Quiet"));
        assert!(!l.delete("deathmatch", "Deathmatch"));
        assert!(!Library::open(&root.0).custom("survival", "Quiet"));
    }
    #[test]
    fn continuous_variants_are_rehomed_without_overwriting_other_rules() {
        let root = Fixture::new();
        let file = root.0.join("Data/rulesets.json");
        let initial = json!({
            "survival": {
                "Rolling": {"og-online-survival.continuous": 1, "survival_seed": 789, "@description":"New"},
                "Battery": {"og-online-survival.continuous": 0, "survival_seed": 34}
            },
            "wolfire_survivors": {"Rolling": {"survival_seed": 234}}
        });
        fs::write(&file, initial.to_string()).unwrap();
        let l = Library::open(&root.0);
        assert!(!l.custom("survival", "Rolling"));
        assert_eq!(l.groups["survival"]["Battery"], json!({"survival_seed":34}));
        assert_eq!(l.groups["wolfire_survivors"]["Rolling"]["survival_seed"], 234);
        let imported = &l.groups["wolfire_survivors"]["Rolling (import 1)"];
        assert_eq!(imported, &json!({"survival_seed":789, "@description":"New"}));
        assert_eq!(fs::read_to_string(file).unwrap(), initial.to_string());
    }

    #[test]
    fn migrated_names_and_corrupt_library() {
        let root = Fixture::new();
        let file = root.0.join("Data/rulesets.json");
        fs::write(&file,br#"{"juggernaut":{"Big Bad Wolf":{"@description":"Hunt"},"Big Bad Wolf (custom)":{}}}"#).unwrap();
        let l = Library::open(&root.0);
        assert_eq!(
            l.description("juggernaut", "Big Bad Wolf (custom 2)", true, "", ""),
            "Hunt"
        );
        fs::write(&file, br#"{"ctf":42}"#).unwrap();
        let mut l = Library::open(&root.0);
        assert!(!l.save("ctf", "Night", "", json!({})));
        assert_eq!(fs::read(file).unwrap(), br#"{"ctf":42}"#);
    }
    #[test]
    fn map_ancestry_search_is_bounded() {
        let root = Fixture::new();
        let path = "Data/Levels/child.xml";
        assert_eq!(map_name(path), Some("child"));
        assert_eq!(map_name("Data\\Levels\\Cliff.xml"), Some("Cliff"));
        assert_eq!(map_name("Data/Levels/.xml"), None);
        let element = "<VariantOf>Data/Levels/box.xml</VariantOf>";
        fs::write(root.0.join(path), format!("preface{element}tail")).unwrap();
        assert_eq!(parent_xml(&root.0, path).unwrap(), element.as_bytes());
        assert_eq!(
            parent(&root.0, path).as_deref(),
            Some("Data/Levels/box.xml")
        );
        for (content, expected) in [
            ("Data/Levels/A &amp; B.xml", Some("Data/Levels/A & B.xml")),
            (
                "<![CDATA[Data/Levels/Town.xml]]>",
                Some("Data/Levels/Town.xml"),
            ),
            ("Data/Levels/&#46;./secret.xml", None),
            ("Data/Levels/<map>hidden</map>", None),
            ("Elsewhere/box.xml", None),
        ] {
            fs::write(
                root.0.join(path),
                format!("<VariantOf>{content}</VariantOf>"),
            )
            .unwrap();
            assert_eq!(parent(&root.0, path).as_deref(), expected);
        }
        fs::write(root.0.join(path), format!("{}{element}", "x".repeat(8192))).unwrap();
        assert!(parent_xml(&root.0, path).is_none());
        assert!(!level("Data/Levels/../escape.xml"));
    }
}
