//! Import Overdone's XML metadata at setup. Store portable declarations and
//! bytecode on the timeline. Never resolve executable files on a replay.
use super::*;
use quick_xml::{Reader, events::Event as Xml};
use std::{collections::BTreeSet, fs, path::PathBuf};
type Result<T> = std::result::Result<T, String>;
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Setting {
    pub label: String,
    pub description: String,
    pub choices: Vec<String>,
    pub selected: u32,
    pub modes: String,
    pub requires: String,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Package {
    pub id: String,
    pub name: String,
    pub version: String,
    pub feature: String,
    pub network: u32,
    pub save: u32,
    pub online: bool,
    pub digest: [u8; 32],
    pub rules: BTreeMap<String, String>,
    pub settings: BTreeMap<String, Setting>,
    pub layers: Vec<String>,
    pub levels: Vec<String>,
    pub hooks: Vec<String>,
}
impl Package {
    /// Recognize a versioned manifest for the prototype's rule subset.
    /// Keep network and save versions paired. The game uses its own loader.
    pub fn adapter(&self) -> Option<&'static str> {
        match (
            self.id.as_str(),
            self.feature.as_str(),
            self.network,
            self.save,
        ) {
            ("og-online-progression", "progression", 26, 11)
            | ("og-online-progression", "progression", 28 | 29, 12) => Some("progression"),
            ("og-online-deathmatch", "deathmatch", 4, 1) => Some("deathmatch"),
            ("og-online-survival", "survival", 15, 1)
            | ("og-online-survival", "survival", 17 | 18, 2) => Some("survival"),
            ("og-online-ctf", "ctf", 3, 1) => Some("ctf"),
            ("og-online-scaling", "scaling", 8 | 9 | 10, 1) => Some("scaling"),
            ("com-dynamicai", _, _, _) if self.version == "1.5.1" => Some("aggression"),
            ("crxhvrd-overhaul", _, _, _) if self.version == "0.41.36" => Some("overhaul"),
            ("seans-smarter-deaths", _, _, _) if self.version == "1.2.5" => Some("recovery"),
            _ => None,
        }
    }
}
pub fn inspect(path: &Path) -> Result<Package> {
    let meta = fs::metadata(path).map_err(|e| e.to_string())?;
    if !meta.is_file() || meta.len() > 4 * 1024 * 1024 {
        return Err("invalid mod.xml length".into());
    }
    let src = fs::read_to_string(path)
        .map_err(|e| e.to_string())?
        .replace("\r\n", "\n")
        .replacen("<? xml", "<?xml", 1);
    let mut reader = Reader::from_str(&src);
    reader.config_mut().trim_text(true);
    let mut p = Package {
        digest: *blake3::hash(src.as_bytes()).as_bytes(),
        ..Default::default()
    };
    let mut stack = Vec::new();
    let mut setting = String::new();
    loop {
        let event = reader.read_event().map_err(|e| e.to_string())?;
        match &event {
            Xml::Start(e) | Xml::Empty(e) => {
                let key = String::from_utf8_lossy(e.name().as_ref()).into_owned();
                // Many released versus packs use the TinyXML spelling
                // is_linear=false. Only decode attributes we actually consume.
                let mut attrs = BTreeMap::new();
                for a in e.attributes().take(
                    if matches!(
                        key.as_str(),
                        "Session"
                            | "Rule"
                            | "LobbySetting"
                            | "Setting"
                            | "SubProfile"
                            | "LichenthropeScript"
                    ) {
                        usize::MAX
                    } else {
                        0
                    },
                ) {
                    let a = a.map_err(|e| e.to_string())?;
                    attrs.insert(
                        String::from_utf8_lossy(a.key.as_ref()).to_string(),
                        quick_xml::escape::unescape(&String::from_utf8_lossy(&a.value))
                            .map_err(|e| e.to_string())?
                            .to_string(),
                    );
                }
                let attr = |k: &str| attrs.get(k).cloned().unwrap_or_default();
                match key.as_str() {
                    "Session" => {
                        p.feature = attr("feature");
                        p.network = attr("network_version").parse().unwrap_or(0);
                        p.save = attr("save_version").parse().unwrap_or(0)
                    }
                    "Rule" => {
                        p.rules.insert(attr("key"), attr("value"));
                    }
                    "LobbySetting" | "Setting" => {
                        setting = attr("key");
                        p.settings.insert(
                            setting.clone(),
                            Setting {
                                label: attr("label"),
                                description: attr("description"),
                                selected: attr("default").parse().unwrap_or(0),
                                modes: attr("modes"),
                                requires: attr("depends_on"),
                                ..Default::default()
                            },
                        );
                    }
                    "SubProfile" => p.layers.push(attr("id")),
                    "LichenthropeScript" => p.hooks.push(attr("path")),
                    _ => {}
                }
                if matches!(event, Xml::Start(_)) {
                    stack.push(key)
                }
                if stack.len() > 128 {
                    return Err("nested XML too deep".into());
                }
            }
            Xml::Text(t) => {
                let raw = t.decode().map_err(|e| e.to_string())?;
                let val = quick_xml::escape::unescape(raw.trim())
                    .map_err(|e| e.to_string())?
                    .into_owned();
                match stack.last().map(String::as_str).unwrap_or("") {
                    "Id" if stack.len() == 2 => p.id = val,
                    "Version" if stack.len() == 2 => p.version = val,
                    "Name" if stack.len() == 2 => p.name = val,
                    "SupportsOnline" => p.online = val.eq_ignore_ascii_case("true"),
                    "Level" => p.levels.push(val),
                    "LevelHookFile" => p.hooks.push(val),
                    "Choice" => {
                        if let Some(opt) = p.settings.get_mut(&setting) {
                            opt.choices.push(val)
                        }
                    }
                    _ => {}
                }
            }
            Xml::End(e) => {
                if e.name().as_ref() == b"LobbySetting" {
                    setting.clear()
                }
                stack.pop();
            }
            Xml::Eof => break,
            _ => {}
        }
    }
    if p.id.is_empty() || p.id.len() > 96 || p.id.chars().any(char::is_control) || !stack.is_empty()
    {
        return Err("missing Mod/Id or truncated manifest".into());
    }
    Ok(p)
}
pub fn roots() -> Vec<PathBuf> {
    let mut roots = vec![];
    if let Some(paths) = std::env::var_os("LICHENTHROPE_MODS") {
        roots.extend(std::env::split_paths(&paths))
    }
    roots.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("content/Data/Mods"));
    if let Some(data) = crate::scenery::data() {
        roots.push(data.join("Mods"));
        if let Some(steamapps) = data.ancestors().nth(3) {
            roots.push(steamapps.join("workshop/content/25000"))
        }
    }
    roots
}
pub fn discover(roots: &[PathBuf]) -> Vec<(PathBuf, Result<Package>)> {
    let mut paths = BTreeSet::new();
    for root in roots {
        if root.join("mod.xml").is_file() {
            paths.insert(root.join("mod.xml"));
            continue;
        }
        if let Ok(dir) = fs::read_dir(root) {
            for item in dir.flatten() {
                let path = item.path().join("mod.xml");
                if path.is_file()
                    && let Ok(path) = path.canonicalize()
                {
                    paths.insert(path);
                }
            }
        }
    }
    paths
        .into_iter()
        .map(|path| {
            let info = inspect(&path);
            (path, info)
        })
        .collect()
}
fn source(
    root: &Path,
    path: &Path,
    stack: &mut Vec<PathBuf>,
    out: &mut String,
    files: &mut usize,
) -> Result<()> {
    let file = path
        .canonicalize()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    *files += 1;
    if !file.starts_with(root)
        || file.extension().is_none_or(|e| e != "as")
        || stack.contains(&file)
        || stack.len() > 16
        || *files > 128
        || !file.is_file()
        || file.metadata().map_err(|e| e.to_string())?.len() > crate::script::MAX_SOURCE as u64
    {
        return Err(format!(
            "invalid script path, size or recursive include {}",
            path.display()
        ));
    }
    stack.push(file.clone());
    let text = fs::read_to_string(&file).map_err(|e| e.to_string())?;
    for line in text.trim_start_matches('\u{feff}').lines() {
        if let Some(rest) = line.trim().strip_prefix("#include") {
            let include = rest.trim().trim_matches('"');
            let mut nested = file.parent().unwrap().join(include);
            if !nested.is_file() {
                nested = root.join(include)
            }
            source(root, &nested, stack, out, files)?;
        } else {
            out.push_str(line);
            out.push('\n');
        }
        if out.len() > crate::script::MAX_SOURCE {
            return Err("expanded script too large".into());
        }
    }
    stack.pop();
    Ok(())
}
pub(super) fn program(root: &Path, path: &Path) -> Result<crate::script::Program> {
    let mut text = String::new();
    source(root, path, &mut vec![], &mut text, &mut 0)?;
    crate::script::compile(&text)
}
pub(crate) fn resolve(
    r: &mut Rules,
    root: &Path,
    requested: &[String],
    settings: &BTreeMap<String, u32>,
) -> Result<()> {
    if requested.len() > 64 {
        return Err("too many packages".into());
    }
    let mut catalog = None;
    let mut remaining: BTreeSet<_> = settings.keys().collect();
    for entry in requested {
        let path = if entry.ends_with(".xml") {
            let file = root.join(entry).canonicalize().map_err(|e| e.to_string())?;
            if !file.starts_with(root) {
                return Err("manifest outside bundle".into());
            }
            file
        } else {
            let files = catalog.get_or_insert_with(|| discover(&roots()));
            let mut matches = files
                .iter()
                .filter(|(_, p)| p.as_ref().is_ok_and(|p| &p.id == entry));
            let first = matches
                .next()
                .ok_or_else(|| format!("could not find mod {entry}"))?;
            if matches.next().is_some() {
                return Err(format!("ambiguous mod {entry}, specify its mod.xml"));
            }
            first.0.clone()
        };
        let mut p = inspect(&path)?;
        let id = p.id.clone();
        if r.packages.contains_key(&id) {
            return Err(format!("duplicate package {id}"));
        }
        for (k, opt) in &mut p.settings {
            if let Some(&n) = settings.get(k) {
                if !opt.choices.is_empty() && n as usize >= opt.choices.len() {
                    return Err(format!("invalid choice for {k}"));
                }
                opt.selected = n;
                remaining.remove(k);
            }
        }
        if matches!(p.adapter(), Some("progression" | "scaling")) {
            for (k, value) in &p.rules {
                if let Some((lo, hi)) = bounds(k)
                    && !decimal(value).is_some_and(|n| (lo..=hi).contains(&n))
                {
                    return Err(format!("invalid {id} rule {k} = {value}"));
                }
            }
        }
        match p.adapter() {
            Some("progression") => r.progression = true,
            Some("scaling") => r.scaling = true,
            Some(_) => {}
            None if p.hooks.is_empty() => {
                return Err(format!(
                    "{id} has no portable gameplay hooks. Use --map for levels or --manifest for story content."
                ));
            }
            None => {
                if p.feature.starts_with("progression") || id.starts_with("og-online-") {
                    return Err(format!("unsupported session schema for {id}"));
                }
                let root = path.parent().ok_or("manifest directory")?;
                for (i, f) in p.hooks.iter().enumerate() {
                    let key = format!("{id}.{i}");
                    let code = program(root, &root.join(f)).map_err(|e| format!("{key}: {e}"))?;
                    if r.programs.insert(key, code).is_some() {
                        return Err("duplicate program".into());
                    }
                }
            }
        }
        r.packages.insert(id, p);
    }
    if let Some(k) = remaining.first() {
        return Err(format!("unknown mod option {k}"));
    }
    Ok(())
}
pub(super) fn apply(
    r: &mut Rules,
    o: &mut crate::modes::MatchOptions,
    mode: Mode,
    settings: &BTreeMap<String, u32>,
) -> Result<()> {
    let cfg = &mut r.economy;
    for (k, &n) in settings {
        let yes = n != 0;
        let number = || {
            r.packages
                .values()
                .find_map(|p| p.settings.get(k))
                .and_then(|opt| opt.choices.get(n as usize))
                .and_then(|text| text.split_whitespace().next()?.parse::<u32>().ok())
                .unwrap_or(0)
        };
        match k.as_str() {
            "progression" => r.progression = yes,
            "progression_shared" => cfg.shared = yes,
            "progression_shop" => cfg.shop = yes,
            "progression_shop_heal" => cfg.healing = yes,
            "progression_free_buffs" => cfg.free_choices = yes,
            "progression_gain_damage" => cfg.gain_damage = yes,
            "progression_gain_kill" => cfg.gain_kill = yes,
            "progression_loss_damage" => cfg.lose_damage = yes,
            "progression_loss_death" => cfg.lose_death = yes,
            "progression_gain_checkpoint" => cfg.gain_checkpoint = yes,
            "progression_gain_round" => cfg.gain_round = yes,
            "progression_gain_match" => cfg.gain_match = yes,
            "progression_timer" => {
                cfg.timer_seconds = if number() == 0 && n == 0 {
                    None
                } else {
                    Some(number().min(3600) as u16)
                }
            }
            "challenge_time" => r.difficulty.time = n as u8,
            "challenge_round" => r.difficulty.completion = n as u8,
            "challenge_performance" => r.difficulty.performance = n as u8,
            "challenge_performance_rate" => r.difficulty.rate = n as u8,
            "og-online-ctf.limit" if mode == Mode::Ctf => o.limit = number() as i32,
            "og-online-deathmatch.limit" if mode == Mode::Deathmatch => o.limit = number() as i32,
            "og-online-ctf.rounds" if mode == Mode::Ctf => o.rounds = number() as u16,
            "og-online-deathmatch.rounds" if mode == Mode::Deathmatch => o.rounds = number() as u16,
            "og-online-deathmatch.lives" => o.lives = number(),
            "og-online-ctf.asymmetric" => o.one_sided = yes,
            "og-online-ctf.shuffle" => o.shuffle_roles = yes,
            "og-online-ctf.enemy_marker" => o.enemy_carriers = yes,
            "og-online-ctf.defense_time" => o.defense_time = [90, 180, 300][n.min(2) as usize] * HZ,
            "og-online-ctf.base_radius" => o.base_radius = number().clamp(1, 50) as u8,
            "og-online-ctf.capture_radius" => o.capture_radius = number().clamp(1, 50) as u8,
            "og-online-ctf.flag_radius" => o.flag_radius = number().clamp(1, 50) as u8,
            "og-online-ctf.pillar" => o.pillar_height = number().min(50) as u8,
            "og-online-ctf.carried_only" => o.loose_capture = !yes,
            _ => return Err(format!("no simulation binding for {k}")),
        }
    }
    Ok(())
}

/// Only level files referenced by a manifest and confined to its own data
/// tree can enter discovery. Stock campaign levels may live in shared Data.
pub fn levels() -> Vec<PathBuf> {
    let mut result = BTreeSet::new();
    for (path, p) in discover(&roots()) {
        let Ok(package) = p else { continue };
        let Some(dir) = path.parent() else { continue };
        let Ok(root) = dir.join("Data/Levels").canonicalize() else {
            continue;
        };
        if !root.starts_with(dir) {
            continue;
        }
        for level in package.levels {
            if let Ok(file) = root
                .join(level.trim_start_matches("Data/Levels/"))
                .canonicalize()
                && file.starts_with(&root)
                && file.is_file()
                && file.extension().is_some_and(|e| e == "xml")
            {
                result.insert(file);
            }
        }
    }
    result.into_iter().collect()
}

// Session prices and difficulty coefficients were decimal XML attributes.
// Parse exact thousandths once per use, independent of the locale or FPU.
fn decimal(text: &str) -> Option<u32> {
    let (whole, part) = text.split_once('.').unwrap_or((text, ""));
    if part.len() > 3 || !part.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let tail = if part.is_empty() {
        0
    } else {
        part.parse::<u32>().ok()? * 10u32.pow(3 - part.len() as u32)
    };
    whole
        .parse::<u32>()
        .ok()?
        .checked_mul(1000)?
        .checked_add(tail)
}
fn bounds(k: &str) -> Option<(u32, u32)> {
    Some(match k {
        "stat_base" | "restore_base" | "recruit_base" => (1000, 10_000_000),
        "stat_linear" | "stat_quadratic" => (0, 100_000),
        "restore_per_round" => (0, 100_000),
        "recruit_growth" => (1000, 10_000),
        "damage_loss_factor" | "death_loss_factor" => (0, 10_000),
        "checkpoint_xp" | "round_win_xp" | "match_win_xp" => (0, 100_000_000),
        "five_minute_gain" | "completion_gain" | "win_gain" | "wipe_gain" | "forced_win_gain"
        | "retry_relief" => (0, 1000),
        _ if k.starts_with("weapon_") || k.starts_with("ai_") => (1000, 100_000_000),
        _ if k.starts_with("bounty_") => (0, 1_000_000),
        _ => return None,
    })
}
pub(crate) fn milli(r: &Rules, package: &str, key: &str, fallback: u32) -> u32 {
    r.packages
        .get(package)
        .and_then(|p| p.rules.get(key))
        .and_then(|s| decimal(s))
        .zip(bounds(key))
        .map_or(fallback, |(v, (lo, hi))| v.clamp(lo, hi))
}
