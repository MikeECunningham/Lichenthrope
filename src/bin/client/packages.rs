//! Read-only discovery and validation. A click changes only the lobby draft.
//! New matches use Preset::apply_settings, saves and guests keep genesis.
use super::{Control, Mode, Path, PathBuf, Preset, Snapshot};
use lichenthrope::mods::{self, manifest};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
};

const ROWS: usize = 7;
const FILTERS: [&str; 5] = ["Gameplay", "Selected", "Content", "Issues", "All"];

#[derive(Clone, Copy)]
pub enum Op {
    Filter(usize),
    Toggle(usize),
    Previous,
    Next,
    Rescan,
}
#[derive(Default)]
pub struct Browser {
    entries: Vec<Entry>,
    page: usize,
    filter: usize,
    selected: Option<usize>,
    message: Option<String>,
    failure: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Adapter,
    Portable,
    Bundle,
    Problem,
    Content,
}
enum Source {
    Bundle(PathBuf),
    Package(String),
    Invalid,
}
struct Entry {
    name: String,
    source: Source,
    kind: Kind,
    detail: String,
    included: BTreeSet<String>,
}

fn probe(mode: Mode) -> Snapshot {
    let mut s = Snapshot {
        mode,
        ..Default::default()
    };
    s.game.options = lichenthrope::modes::MatchOptions::for_mode(mode);
    s
}
fn validate(p: &Preset) -> Result<(), String> {
    p.apply_settings(&mut probe(p.mode))
}
fn brief(text: &str, limit: usize) -> String {
    let mut chars = text.chars().map(|c| if c.is_control() { ' ' } else { c });
    let mut s = chars.by_ref().take(limit).collect::<String>();
    if chars.next().is_some() {
        s.push('…')
    }
    s
}
fn filename(file: &Path) -> String {
    file.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

impl Entry {
    fn bundle(mode: Mode, path: PathBuf) -> Self {
        let mut s = probe(mode);
        let state = mods::apply_file(&mut s, &path);
        let included = s.rules.packages.into_keys().collect::<BTreeSet<_>>();
        let (kind, detail) = match state {
            Err(e) => (Kind::Problem, e),
            Ok(()) => (
                Kind::Bundle,
                format!(
                    "Rules bundle   /   {} packages   /   {} scripts   /   {} modules",
                    included.len(),
                    s.rules.programs.len(),
                    s.rules.mods.len()
                ),
            ),
        };
        Self {
            name: filename(&path),
            source: Source::Bundle(path),
            kind,
            detail,
            included,
        }
    }
    fn manifest(
        mode: Mode,
        path: &Path,
        meta: Result<manifest::Package, String>,
        duplicates: &BTreeMap<String, usize>,
    ) -> Self {
        let fallback = || path.parent().map(filename).unwrap_or_default();
        let pkg = match meta {
            Ok(p) => p,
            Err(detail) => {
                return Self {
                    name: fallback(),
                    source: Source::Invalid,
                    kind: Kind::Problem,
                    detail,
                    included: BTreeSet::new(),
                };
            }
        };
        let title = if pkg.name.is_empty() {
            &pkg.id
        } else {
            &pkg.name
        };
        let name = format!("{title}   {}", pkg.version);
        let (kind, detail) = if duplicates.get(&pkg.id).copied().unwrap_or_default() > 1 {
            (
                Kind::Problem,
                format!(
                    "Duplicate ID {}. Use one install or specify its mod.xml in a bundle.",
                    pkg.id
                ),
            )
        } else if pkg.adapter().is_none() && pkg.hooks.is_empty() {
            if !pkg.feature.is_empty() {
                (
                    Kind::Problem,
                    format!(
                        "Unsupported session {}   /   network {}   /   save {}",
                        pkg.feature, pkg.network, pkg.save
                    ),
                )
            } else if pkg.levels.is_empty() {
                (
                    Kind::Content,
                    "No portable gameplay hooks. Legacy assets and scripts cannot be enabled here."
                        .to_owned(),
                )
            } else {
                (
                    Kind::Content,
                    format!(
                        "{} level references. Available maps appear in Maps without activation.",
                        pkg.levels.len()
                    ),
                )
            }
        } else {
            match mods::apply_file(&mut probe(mode), path) {
                Err(e) => (Kind::Problem, e),
                Ok(()) => {
                    if let Some(adapter) = pkg.adapter() {
                        let desc = match adapter {
                            "scaling" | "progression" => {
                                "Campaign, Arena and Survival. Explicit options take priority."
                            }
                            "aggression" => {
                                "Adapts AI aggression. Original scripts are not executed."
                            }
                            "overhaul" => {
                                "Adapts combat decisions. Original scripts are not executed."
                            }
                            "recovery" => "Adapts recovery. Original scripts are not executed.",
                            _ => "Uses the built-in mode. Choose that mode on the left.",
                        };
                        (Kind::Adapter, format!("{adapter}   /   {desc}"))
                    } else {
                        (
                            Kind::Portable,
                            format!(
                                "{} deterministic scripts compiled. Included in saves and lobby starts.",
                                pkg.hooks.len()
                            ),
                        )
                    }
                }
            }
        };
        Self {
            name,
            source: Source::Package(pkg.id),
            kind,
            detail,
            included: BTreeSet::new(),
        }
    }
    fn direct(&self, p: &Preset) -> bool {
        match &self.source {
            Source::Bundle(path) => p.rules.as_deref().map(Path::new) == Some(path),
            Source::Package(id) => p.packages.contains(id),
            Source::Invalid => false,
        }
    }
    fn toggle(&self, p: &mut Preset) -> Result<(), String> {
        let mut next = p.clone();
        let removing = self.direct(p);
        if !removing && matches!(self.kind, Kind::Problem | Kind::Content) {
            return Err(self.detail.clone());
        }
        match &self.source {
            Source::Bundle(file) => {
                next.rules = if removing {
                    None
                } else {
                    Some(file.to_string_lossy().into_owned())
                }
            }
            Source::Package(id) if removing => next.packages.retain(|s| s != id),
            Source::Package(id) => next.packages.push(id.clone()),
            Source::Invalid => return Err(self.detail.clone()),
        }
        // Allow removal even when another missing mod still blocks launch.
        if !removing {
            validate(&next)?;
        }
        *p = next;
        Ok(())
    }
}
fn bundles(p: &Preset) -> Vec<PathBuf> {
    let mut files = BTreeMap::new();
    for (dir, examples) in [
        (PathBuf::from("rules"), false),
        (
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples"),
            true,
        ),
    ] {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let file = entry.path();
            if file.extension().is_none_or(|e| e != "json")
                || !entry
                    .metadata()
                    .is_ok_and(|m| m.is_file() && m.len() < 4_000_000)
            {
                continue;
            }
            if examples
                && !fs::read(&file)
                    .ok()
                    .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
                    .is_some_and(|v| {
                        ["packages", "scripts", "rules", "options"]
                            .iter()
                            .any(|k| v.get(k).is_some())
                    })
            {
                continue;
            }
            files.insert(file.canonicalize().unwrap_or_else(|_| file.clone()), file);
        }
    }
    if let Some(selected) = &p.rules {
        let file = PathBuf::from(selected);
        files.insert(file.canonicalize().unwrap_or_else(|_| file.clone()), file);
    }
    files.into_values().collect()
}

impl Browser {
    pub fn scan(&mut self, p: &Preset) {
        self.catalog(p, bundles(p), manifest::discover(&manifest::roots()));
    }
    fn catalog(
        &mut self,
        p: &Preset,
        bundles: Vec<PathBuf>,
        files: Vec<(PathBuf, Result<manifest::Package, String>)>,
    ) {
        self.page = 0;
        self.selected = None;
        self.message = None;
        self.entries = bundles
            .into_iter()
            .map(|path| Entry::bundle(p.mode, path))
            .collect();
        let mut counts = BTreeMap::new();
        for (_, r) in &files {
            if let Ok(pkg) = r {
                *counts.entry(pkg.id.clone()).or_insert(0) += 1;
            }
        }
        self.entries.extend(
            files
                .into_iter()
                .map(|(path, r)| Entry::manifest(p.mode, &path, r, &counts)),
        );
        for id in &p.packages {
            if !counts.contains_key(id) {
                self.entries.push(Entry {
                    name: id.clone(),
                    kind: Kind::Problem,
                    source: Source::Package(id.clone()),
                    detail: "Missing from the installed packages. Select to remove from setup."
                        .into(),
                    included: BTreeSet::new(),
                });
            }
        }
        self.entries
            .sort_by_cached_key(|e| (e.kind, e.name.to_lowercase()));
        self.failure = validate(p).err();
        if self.failure.is_some() {
            self.filter = 1;
        }
    }
    #[cfg(test)]
    pub fn example(&self, file: &str) -> Op {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples")
            .join(file);
        let index = self
            .entries
            .iter()
            .position(|e| matches!(&e.source,Source::Bundle(f) if *f==path))
            .unwrap();
        Op::Toggle(index)
    }
    fn bundled(&self, p: &Preset) -> Option<&BTreeSet<String>> {
        p.rules.as_ref()?;
        self.entries
            .iter()
            .find(|e| !e.included.is_empty() && e.direct(p))
            .map(|e| &e.included)
    }
    fn included(&self, p: &Preset, e: &Entry) -> bool {
        matches!(&e.source,Source::Package(id) if self.bundled(p).is_some_and(|keys|keys.contains(id)))
    }
    fn shown(&self, p: &Preset, filter: usize) -> impl Iterator<Item = usize> {
        // Compute bundle membership once per filter, not once per row.
        let included = if filter == 1 { self.bundled(p) } else { None };
        self.entries.iter().enumerate().filter_map(move |(i, e)| {
            match filter {
                0 => !matches!(e.kind, Kind::Content | Kind::Problem),
                1 => e.direct(p) || matches!(&e.source,Source::Package(id) if included.is_some_and(|keys| keys.contains(id))),
                2 => e.kind == Kind::Content,
                3 => e.kind == Kind::Problem,
                _ => true,
            }
            .then_some(i)
        })
    }
    fn pages(&self, p: &Preset) -> usize {
        self.shown(p, self.filter).count().div_ceil(ROWS).max(1)
    }
    pub fn apply(&mut self, p: &mut Preset, op: Op) {
        self.message = None;
        self.selected = None;
        match op {
            Op::Filter(i) => {
                self.page = 0;
                self.filter = i;
            }
            Op::Rescan => self.scan(p),
            Op::Previous => self.page = self.page.saturating_sub(1),
            Op::Next => self.page += 1,
            Op::Toggle(i) => {
                let Some(e) = self.entries.get(i) else { return };
                self.selected = Some(i);
                if self.included(p, e) && !e.direct(p) {
                    self.message =
                        Some("Part of the active bundle. Deselect the bundle to remove it.".into());
                } else if let Err(e) = e.toggle(p) {
                    self.message = Some(e);
                } else {
                    self.failure = validate(p).err();
                }
            }
        }
        self.page = self.page.min(self.pages(p) - 1);
    }
    pub fn rows(&self, p: &Preset, mut add: impl FnMut(f32, f32, f32, Control, String, bool)) {
        let op = Control::Package;
        for (i, title) in FILTERS.iter().enumerate() {
            add(
                590. + 128. * i as f32,
                151.,
                121.,
                op(Op::Filter(i)),
                format!("{title}  {}", self.shown(p, i).count()),
                i == self.filter,
            );
        }
        for (row, i) in self
            .shown(p, self.filter)
            .skip(self.page * ROWS)
            .take(ROWS)
            .enumerate()
        {
            let e = &self.entries[i];
            add(
                590.,
                196. + row as f32 * 40.,
                633.,
                op(Op::Toggle(i)),
                brief(&e.name, 42),
                e.direct(p) || self.included(p, e),
            );
        }
        add(
            590.,
            484.,
            143.,
            op(Op::Previous),
            "<   Previous".into(),
            false,
        );
        add(
            740.,
            484.,
            333.,
            op(Op::Rescan),
            format!("Rescan    /    Page {} of {}", self.page + 1, self.pages(p)),
            false,
        );
        add(1080., 484., 143., op(Op::Next), "Next   >".into(), false);
    }
    pub fn badge(&self, p: &Preset, i: usize) -> (&'static str, bool) {
        let e = &self.entries[i];
        let issue = e.kind == Kind::Problem;
        let label = if e.direct(p) {
            if issue || e.kind == Kind::Content {
                "Remove"
            } else {
                "Enabled"
            }
        } else if self.included(p, e) {
            "In bundle"
        } else {
            match e.kind {
                Kind::Adapter => "Adapter",
                Kind::Portable => "Script",
                Kind::Bundle => "Bundle",
                Kind::Problem => "Blocked",
                Kind::Content => "Content",
            }
        };
        (label, issue)
    }
    pub fn help(&self, p: &Preset, hover: Option<usize>) -> (String, String, String, bool) {
        let item = hover.or(self.selected).and_then(|i| self.entries.get(i));
        let (title, detail) = if let Some(e) = item {
            let name = match &e.source {
                Source::Bundle(path) => format!("Bundle   /   {}", path.display()),
                Source::Package(id) => format!("{}    /    {}", e.name, id),
                Source::Invalid => e.name.clone(),
            };
            (brief(&name, 68), brief(&e.detail, 77))
        } else if self.shown(p, self.filter).next().is_none() {
            (
                "No packages in this view.".into(),
                "Choose another filter or rescan after installing a mod.".into(),
            )
        } else {
            (
                "Choose one rules bundle and any number of compatible packages.".into(),
                "Select again to disable. Only the next new game uses these changes.".into(),
            )
        };
        let status = self.message.as_ref().or(self.failure.as_ref());
        let context = item.and_then(|e| {
            if !(e.direct(p) || self.included(p, e)) {
                return None;
            }
            let Source::Package(id) = &e.source else {
                return None;
            };
            match id.as_str() {
                "og-online-scaling" | "og-online-progression"
                    if !matches!(p.mode, Mode::Survival | Mode::Arena | Mode::Campaign) =>
                {
                    Some("Inactive outside Campaign, Arena and Survival.")
                }
                "og-online-scaling" if p.scaling == Some(false) => {
                    Some("Scaling is disabled in Options. Switch it on or select Default.")
                }
                "og-online-progression" if p.progression == Some(false) => {
                    Some("Progression is disabled in Options. Switch it on or select Default.")
                }
                "og-online-ctf" if p.mode != Mode::Ctf => {
                    Some("Choose Capture the Flag on the left to play this mode.")
                }
                "og-online-deathmatch" if p.mode != Mode::Deathmatch => {
                    Some("Choose Deathmatch on the left to play this mode.")
                }
                "og-online-survival" if p.mode != Mode::Survival => {
                    Some("Choose Survival on the left to play this mode.")
                }
                _ => None,
            }
        });
        let note = if let Some(msg) = status {
            brief(msg, 79)
        } else if let Some(note) = context {
            note.into()
        } else {
            format!(
                "{} selected    /    F6 saves setup    /    Host supplies match rules to guests",
                self.shown(p, 1).count()
            )
        };
        (title, detail, note, status.is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lichenthrope::{Timeline, lobby::GameRules, model::Arena};
    struct Files(PathBuf);
    impl Files {
        fn new(tag: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("lt-packages-{tag}-{}", std::process::id()));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
        fn write(&self, name: &str, text: &str) -> PathBuf {
            let path = self.0.join(name);
            fs::write(&path, text).unwrap();
            path
        }
    }
    impl Drop for Files {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    const HOOK: &str = r#"<Mod><Id>test-portable</Id><Name>High Water</Name><Version>1</Version><LichenthropeScript path="hooks.as"/></Mod>"#;
    #[test]
    fn compiling_a_bundle_preserves_overrides_and_pins_the_resolved_script_on_save() {
        let f = Files::new("portable");
        let path = f.write("mod.xml", HOOK);
        let script = f.write("hooks.as", "void OnTick() { if (alive) Mend(5); }");
        let bundle = f.write(
            "high-water.json",
            r#"{"packages":["mod.xml"],"rules":{"speed":90}}"#,
        );
        let mut p = Preset {
            mode: Mode::Survival,
            variant: Some(GameRules::new(Mode::Survival)),
            speed: Some(110),
            ..Default::default()
        };
        let old = p.clone();
        let mut b = Browser::default();
        b.catalog(
            &p,
            vec![bundle.clone()],
            vec![(path.clone(), manifest::inspect(&path))],
        );
        let index = b
            .entries
            .iter()
            .position(|e| e.kind == Kind::Bundle)
            .unwrap();
        let script_index = b
            .entries
            .iter()
            .position(|e| e.kind == Kind::Portable)
            .unwrap();
        b.apply(&mut p, Op::Toggle(index));
        assert_eq!(p.variant, old.variant);
        assert_eq!(p.rules, Some(bundle.to_string_lossy().into_owned()));
        assert_eq!(b.badge(&p, script_index).0, "In bundle");
        let saved = p.clone();
        b.apply(&mut p, Op::Toggle(script_index));
        assert_eq!(p, saved);
        let file = f.0.join("rules.setup.json");
        p.save(file.to_str().unwrap()).unwrap();
        let loaded = Preset::load(file.to_str().unwrap()).unwrap();
        assert_eq!(loaded, p);
        let state = loaded.build(Arena::training()).unwrap();
        assert_eq!(state.rules.speed, 110);
        assert!(state.rules.programs.contains_key("test-portable.0"));
        let game = Timeline::new(state);
        let save = f.0.join("portable.ltln");
        game.save(save.to_str().unwrap()).unwrap();
        for file in [script, path, bundle] {
            fs::remove_file(file).unwrap();
        }
        let replay = Timeline::load(save.to_str().unwrap()).unwrap();
        assert_eq!(game.state().hash(), replay.state().hash());
        b.apply(&mut p, Op::Toggle(index));
        assert_eq!(p, old);
    }

    #[test]
    fn broken_content_and_missing_selections_are_visible_and_recoverable() {
        let f = Files::new("errors");
        let path = f.write("mod.xml", HOOK);
        let map = f.write(
            "content.xml",
            "<Mod><Id>level-set</Id><Level>Maps/Lakes.xml</Level></Mod>",
        );
        let invalid = f.write("broken.xml", "<Mod><Name>Bad</Name>");
        let scripts = f.write("bad.json", r#"{"rules":{"gravity":9999}}"#);
        let mut p = Preset {
            packages: vec!["missing".into()],
            ..Default::default()
        };
        let mut browser = Browser::default();
        browser.catalog(
            &p,
            vec![scripts],
            [path, map, invalid]
                .into_iter()
                .map(|p| {
                    let r = manifest::inspect(&p);
                    (p, r)
                })
                .collect(),
        );
        assert!(browser.failure.is_some());
        assert_eq!(browser.shown(&p, 2).count(), 1);
        assert_eq!(browser.shown(&p, 3).count(), 4);
        let missing = browser.shown(&p, 1).next().unwrap();
        browser.apply(&mut p, Op::Toggle(missing));
        assert!(browser.failure.is_none());
        for i in 0..browser.entries.len() {
            browser.apply(&mut p, Op::Toggle(i));
            assert!(browser.message.is_some());
            assert_eq!(p, Preset::default());
        }
    }

    #[test]
    fn duplicate_ids_cannot_pick_arbitrary_code_and_conflicts_are_atomic() {
        let f = Files::new("dup");
        let path = f.write("mod.xml", HOOK);
        let mut p = Preset::default();
        let mut browser = Browser::default();
        let pkg = manifest::inspect(&path);
        browser.catalog(&p, vec![], vec![(path.clone(), pkg.clone()), (path, pkg)]);
        assert_eq!(browser.shown(&p, 3).count(), 2);
        browser.apply(&mut p, Op::Toggle(0));
        assert!(browser.message.unwrap().contains("Duplicate ID"));
        assert!(p.packages.is_empty());
        let first = f.write("first.json", r#"{"rules":{"jump":120}}"#);
        let second = f.write("second.json", r#"{"rules":{"jump":90}}"#);
        let mut browser = Browser::default();
        browser.catalog(&p, vec![first, second.clone()], vec![]);
        browser.apply(&mut p, Op::Toggle(0));
        let before = p.clone();
        fs::write(second, "invalid").unwrap();
        browser.apply(&mut p, Op::Toggle(1));
        assert!(browser.message.is_some());
        assert_eq!(p, before);
    }

    #[test]
    #[ignore = "requires the Overdone packages alongside Lichenthrope"]
    fn installed_adapters_use_the_same_ids_as_the_runtime() {
        let mut browser = Browser::default();
        let mut p = Preset {
            mode: Mode::Survival,
            ..Default::default()
        };
        browser.scan(&p);
        for want in [
            "og-online-progression",
            "og-online-scaling",
            "og-online-survival",
        ] {
            let i = browser
                .entries
                .iter()
                .position(|e| matches!(&e.source,Source::Package(id) if id==want))
                .unwrap();
            browser.apply(&mut p, Op::Toggle(i));
            assert_eq!(browser.badge(&p, i).0, "Enabled");
        }
        let s = p.build(Arena::training()).unwrap();
        assert!(s.rules.scaling && s.rules.progression);
        assert_eq!(s.rules.packages.len(), 3);
        let bundle = browser
            .entries
            .iter()
            .position(
                |e| matches!(&e.source,Source::Bundle(path) if path.ends_with("overdone.json")),
            )
            .unwrap();
        let old = p.clone();
        browser.apply(&mut p, Op::Toggle(bundle));
        assert_eq!(p, old);
        assert!(browser.message.unwrap().contains("duplicate package"));
    }
}
