//! Headless tools use exactly the same simulation as the graphical client.
use lichenthrope::{lobby::Preset, model::*, modes::Mode, *};
use std::{env, fs, path::Path};
const HELP: &str = r#"Lichenthrope  /  120 Hz deterministic simulation
  record FILE [--mode NAME] [--seed N] [--map LEVEL.xml] [--rules MOD.json]
              [--preset LOBBY.json] [--manifest mod.xml --chapter 0 --chapters 2]
              [--ticks N] [--inputs FRAMES.json] [--bots]
  verify FILE                  replay all commands on both executors
  inspect FILE [TICK]          load checkpoint and show state
  events FILE                  list replay markers by tick
  branch FILE TICK OUTPUT [--ticks N] [--inputs FRAMES.json]
  preset FILE                  create a local example lobby
  modes                        list rule families
  mods [DIRECTORY]             list installed mod manifests and adapters
For graphics use cargo run -p lichenthrope --features client --bin lichenthrope-prototype"#;
type Result<T> = std::result::Result<T, String>;
fn print_state(t: &Timeline) {
    let s = t.state();
    println!(
        "{}   {}   tick {} / {}   seed {}",
        s.mode.label(),
        s.arena.name,
        s.tick,
        t.end(),
        s.seed
    );
    println!(
        "{} checkpoints, {} input changes, {} actors, score {:?}, winner {:?}",
        t.record().checkpoints().count(),
        t.record().changes(),
        s.actors.len(),
        s.game.scores,
        s.game.winner
    );
    println!("simulation {}  {}", t.record().version(), hex(s.hash()));
}
fn number<T: std::str::FromStr>(v: &str) -> Result<T> {
    v.parse().map_err(|_| format!("invalid integer {v}"))
}
fn run() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let arg = |n: usize| {
        args.get(n)
            .map(String::as_str)
            .ok_or_else(|| HELP.to_string())
    };
    let mut pos = 2;
    let op = args.first().map(String::as_str).unwrap_or("help");
    match op {
        "help" | "--help" | "-h" => {
            println!("{HELP}");
            return Ok(());
        }
        "mods" => {
            let roots = args
                .get(1)
                .map_or_else(mods::manifest::roots, |p| vec![p.into()]);
            for (path, res) in mods::manifest::discover(&roots) {
                match res {
                    Ok(info) => println!(
                        "{}   {}   {}   {} levels   {}",
                        info.id,
                        info.version,
                        info.adapter().unwrap_or("metadata"),
                        info.levels.len(),
                        path.display()
                    ),
                    Err(e) => eprintln!("{}   {e}", path.display()),
                }
            }
            return Ok(());
        }
        "modes" => {
            for m in modes::ALL {
                println!("{m:?}    {}", m.label())
            }
            return Ok(());
        }
        "preset" => return Preset::default().save(arg(1)?),
        "events" => {
            let record = Recording::read(arg(1)?)?;
            for (&tick, cue) in record.cues() {
                println!("{tick:>10}  {}", cue.label());
            }
            return Ok(());
        }
        "inspect" => {
            let mut t = Timeline::load(arg(1)?)?;
            if let Ok(at) = arg(2) {
                t.seek(number(at)?)?
            }
            print_state(&t);
            for (id, a) in &t.state().actors {
                println!(
                    "{}  {}  team {}  {:?}  {:?}  health {}/{}  K/D/A {}/{}/{}  {:?}  {:?}",
                    id,
                    t.profile(*id),
                    a.team,
                    a.race,
                    a.pos,
                    a.hp,
                    a.bleed,
                    a.kills,
                    a.deaths,
                    a.assists,
                    a.gear,
                    a.action
                );
                if a.action == Action::Strike || a.stunned > 0 {
                    println!(
                        "    pose {}  cooldown {} / {}  stun {}",
                        a.attack_clip, a.cooldown, a.attack_duration, a.stunned
                    );
                }
                if let Some(route) = t.state().routes.get(id) {
                    println!(
                        "    route {:?} via {:?}  retry {}",
                        route.goal, route.via, route.expires
                    );
                }
            }
            for (team, flag) in &t.state().game.flags {
                println!(
                    "Objective {team}  {:?}  carrier {:?}  dropped {}",
                    flag.pos, flag.carrier, flag.dropped
                );
            }
            for (pos, gear) in &t.state().items {
                println!("Pickup {gear:?}  {pos:?}");
            }
            return Ok(());
        }
        "verify" => {
            let record = Recording::read(arg(1)?)?;
            let serial = record.verify(false)?;
            let parallel = record.verify(true)?;
            if serial != parallel {
                return Err("different end states".into());
            }
            println!(
                "Verified {} ticks on single and parallel executors  {}",
                record.end(),
                hex(serial)
            );
            return Ok(());
        }
        "branch" => pos = 4,
        "record" => {}
        other => return Err(format!("unknown command {other}\n{HELP}")),
    }
    let mut seed = 7;
    let mut mode = Mode::Deathmatch;
    let mut ticks = 1200u64;
    let (mut start, mut count) = (0, 0);
    let (mut map, mut rules, mut preset, mut manifest, mut file) = (None, None, None, None, None);
    let mut bots = false;
    while pos < args.len() {
        let k = arg(pos)?;
        pos += 1;
        if k == "--bots" && op == "record" {
            bots = true;
            continue;
        }
        let v = arg(pos)?;
        pos += 1;
        match k {
            "--ticks" => ticks = number(v)?,
            "--inputs" => file = Some(v),
            _ if op == "branch" => return Err("a branch inherits its original settings".into()),
            "--seed" => seed = number(v)?,
            "--map" => map = Some(v),
            "--rules" => rules = Some(v),
            "--preset" => preset = Some(v),
            "--manifest" => manifest = Some(v),
            "--chapter" => start = number(v)?,
            "--chapters" => count = number(v)?,
            "--mode" => {
                mode = modes::ALL
                    .into_iter()
                    .find(|m| {
                        format!("{m:?}").eq_ignore_ascii_case(v)
                            || m.label().eq_ignore_ascii_case(v)
                    })
                    .ok_or("unknown mode")?
            }
            _ => return Err(format!("unknown option {k}")),
        }
    }
    let mut t = if op == "branch" {
        let mut t = Timeline::load(arg(1)?)?;
        t.seek(number(arg(2)?)?)?;
        t.branch();
        t
    } else {
        let mut seats = Vec::new();
        let mut s = if let Some(path) = manifest {
            if let Some(p) = preset {
                let p = Preset::load(p)?;
                let game = p.campaign(Path::new(path), start, count)?;
                seats = p.seats;
                game
            } else {
                campaign::load(Path::new(path), seed, start, count)?
            }
        } else {
            let arena = if let Some(path) = map {
                import::load(Path::new(path))?
            } else {
                scenery::default_arena()?
            };
            if let Some(p) = preset {
                let p = Preset::load(p)?;
                let state = p.build(arena)?;
                seats = p.seats;
                state
            } else {
                State::new(mode, seed, arena)
            }
        };
        if let Some(path) = rules {
            mods::apply_file(&mut s, Path::new(path))?
        }
        if bots {
            for a in s.actors.values_mut() {
                a.bot = true;
            }
        }
        Timeline::with_seats(s, &seats)
    };
    let mut commands = Commands::new();
    let frames: std::collections::BTreeMap<Tick, Commands> = if let Some(p) = file {
        serde_json::from_slice(&fs::read(p).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?
    } else {
        Default::default()
    };
    for _ in 0..ticks {
        if let Some(frame) = frames.get(&t.end()) {
            commands = frame.clone();
        }
        t.step(commands.clone());
        if t.state().game.winner.is_some() {
            break;
        }
    }
    t.save(arg(if op == "branch" { 3 } else { 1 })?)?;
    print_state(&t);
    Ok(())
}
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::FAILURE
        }
    }
}
