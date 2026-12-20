use lichenthrope::{
    Recording, Timeline,
    model::*,
    modes::Mode,
    mods::{self, Effect::*},
    script::{MAX_SOURCE, Memory, Program, compile, run, run_with_memory},
};
use std::{fs, path::PathBuf};

fn game() -> State {
    State::new(Mode::Deathmatch, 921, Arena::training())
}
fn execute(src: &str) -> Result<Vec<lichenthrope::mods::Effect>, String> {
    run(&compile(&format!("void OnTick(){{{src}}}"))?, &game(), 1, 0)
}
#[test]
fn lexical_scopes_precedence_initialization_and_conditionals() {
    assert_eq!(
        execute(
            "
       int n; n += 3 + 4 * 5;
       bool test = (team == 1 && alive) || bot;
       if (test) {
            int n = 2;
            n++; Damage(n);
       } else Damage(100);
       n -= 3;
       if (n == 20 && !false) {
           uint m = uint(n / 3);
           m %= 4;
           m *= 12u;
           Experience(int(m));
       }
       if (team == 1) if (bot) return; else Haste(-2);
       n--; n /= 3; Mend(n);
    "
        )
        .unwrap(),
        [Damage(3), Experience(24), Haste(-2), Mend(6)]
    );
}
#[test]
fn branches_and_return_skip_failing_operations() {
    assert_eq!(
        execute(
            "
      if (true || 7 / 0 == 0) Armor(1);
      if (false && rand(0) >= 0) return;
      if (!(false || 1 > 0 && 1 < 2)) Armor(9);
      else Haste(3);
      return;
      Armor(-1);
    "
        )
        .unwrap(),
        [Armor(1), Haste(3)]
    );
}
#[test]
fn rejects_illegal_syntax_before_tick_zero() {
    for source in [
        "void OnTick() { float x = 1.2e999; }",
        "void OnTick() { while(true) {} }",
        "void OnTick() { OnTick(); }",
        "void OnTick() { if (team) Armor(2); }",
        "void OnTick() { int tokens = hp; tokens = false; }",
        "void OnTick() { bool b = hp + true; }",
        "void OnTick() { hp = 100; }",
        "void OnTick() { int x = 1; int x = 2; }",
        "void OnTick() { int a = a; }",
        "void OnTick() { if (alive) int a; Haste(a); }",
        "void OnTick() { const bool active=true; active=false; }",
        "void OnTick() { if(false) ExternalCall(); }",
        "void OnTick() { int tick; }",
        "void OnTick() { int x = 1; /* }",
        "void OnKill(){} void OnKill(){}",
        "void Attack(){}",
        "void OnTick() {",
        "",
        "/* empty */",
    ] {
        assert!(compile(source).is_err(), "accepted {source}");
    }
}
#[test]
fn runtime_errors_discard_both_hooks() {
    let p =
        compile("void OnTick(){Haste(3);} void OnKill(){Armor(3); Mend(1/(kills-1));}").unwrap();
    let s = game();
    assert_eq!(run(&p, &s, 1, 0).unwrap(), [Haste(3)]);
    assert!(run(&p, &s, 1, 1).is_err());
    assert_eq!(run(&p, &s, 1, 2).unwrap(), [Haste(3), Armor(3), Mend(1)]);
    assert!(run(&p, &s, 9999, 0).is_err());
    for bad in [
        "Damage(2147483647+1);",
        "Mend(-1);",
        "Mend(65536);",
        "Haste(-32769);",
        "int x=-2147483648; Haste(x / -1);",
        "uint n = 0u; n--;",
        "int n = int(4294967295u);",
        "uint n=4294967295u; n*=n;",
        "Armor(rand(0));",
    ] {
        assert!(execute(bad).is_err(), "accepted {bad}");
    }
    assert_eq!(
        execute("Mend(65535);Haste(-32768);Damage(32767);").unwrap(),
        [Mend(65535), Haste(-32768), Damage(32767)]
    );
}
#[test]
fn limits_bound_compile_and_execution() {
    assert!(compile(&" ".repeat(MAX_SOURCE + 1)).is_err());
    assert!(execute(&format!("{}return;{}", "{".repeat(64), "}".repeat(64))).is_err());
    assert!(execute(&format!("Armor({}1{});", "(".repeat(64), ")".repeat(64))).is_err());
    assert!(execute(&(0..33).map(|n| format!("int x{n};")).collect::<String>()).is_err());
    assert!(execute(&"Armor(1);".repeat(33)).is_err());
    assert!(compile(&format!("void OnTick(){{{}}}", "Armor(1);".repeat(1024))).is_err());
}
#[test]
fn recorded_bytecode_is_reverified_and_stable() {
    let p = compile("void OnTick() { if (alive) Experience(1); }").unwrap();
    let words = serde_json::to_value(&p).unwrap();
    assert_eq!(p, serde_json::from_value(words.clone()).unwrap());
    for ops in [
        serde_json::json!([{"Jump":0}]),
        serde_json::json!([{"Load":32}]),
        serde_json::json!([{"Int":0},{"When":[true,4]}]),
        serde_json::json!([{"Int":0},{"When":[true,2]}]),
        serde_json::json!([{"Bool":true},{"When":[true,3]},{"Int":2},"Return"]),
        serde_json::json!(["Neg"]),
        serde_json::json!(["Recall"]),
        serde_json::json!([{"Int":0},"Remember"]),
        serde_json::json!([{"Int":0},{"Bool":true},"Remember"]),
        serde_json::json!([{"Int":0},"Recall"]),
    ] {
        let mut edited = words.clone();
        edited["tick"]["ops"] = ops;
        assert!(serde_json::from_value::<Program>(edited).is_err());
    }
    assert_eq!(
        p,
        compile("/* note */ void OnTick(){if(alive)Experience(1);} // ok").unwrap()
    );
}
#[test]
fn examples_are_pure_and_kills_are_a_batch() {
    let p = compile(include_str!("../examples/rally.as")).unwrap();
    let mut s = game();
    s.tick = HZ as u64;
    s.actors.get_mut(&1).unwrap().hp = 100;
    assert_eq!(
        run(&p, &s, 1, 3).unwrap(),
        [Mend(32), Experience(105), Armor(6)]
    );
    let p = compile(include_str!("../examples/windfall.as")).unwrap();
    let loaded: Program = rmp_serde::from_slice(&rmp_serde::to_vec(&p).unwrap()).unwrap();
    let mut different = false;
    for tick in 1..=32 {
        s.tick = tick * 15 * HZ as u64;
        let before = s.hash();
        let first = run(&p, &s, 1, 2).unwrap();
        let second = run(&loaded, &s, 2, 2).unwrap();
        assert_eq!(first, run(&loaded, &s, 1, 2).unwrap());
        assert_eq!(first.last(), Some(&Experience(55)));
        assert!(run(&p, &s, 3, 1).unwrap().is_empty());
        different |= first != second;
        assert_eq!(before, s.hash());
    }
    assert!(different);
}

struct Folder(PathBuf);
impl Folder {
    fn new(tag: &str) -> Self {
        let root =
            std::env::temp_dir().join(format!("lichenthrope-mod-{}-{tag}", std::process::id()));
        fs::create_dir(&root).unwrap();
        Self(root)
    }
    fn load(&self, s: &mut State, src: &str) -> Result<(), String> {
        fs::write(self.0.join("reward.as"), src).unwrap();
        let path = self.0.join("rules.json");
        fs::write(&path, r#"{"scripts":{"reward":"reward.as"}}"#).unwrap();
        mods::apply_file(s, &path)
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn faulty_recipient_rolls_back_the_whole_modules_rewards() {
    let tmp = Folder::new("fault");
    let mut s = game();
    tmp.load(
        &mut s,
        "void OnTick(){Experience(50);if (id == 3) Armor(1/0);}",
    )
    .unwrap();
    let mut t = Timeline::new(s);
    t.step(Commands::new());
    assert_eq!(t.state().scripts.faults["reward"], 1);
    assert!(t.state().actors.values().all(|a| a.xp == 0));
    t.step(Commands::new());
    assert_eq!(t.state().scripts.faults["reward"], 1);
}
#[test]
fn replays_execute_the_recorded_program_without_reopening_source() {
    let tmp = Folder::new("seek");
    let mut s = game();
    tmp.load(
        &mut s,
        "void OnTick(){ Remember(0,Recall(0)+1); if (Recall(0)%2==0) Experience(1+rand(7)); }",
    )
    .unwrap();
    let mut t = Timeline::new(s);
    for _ in 0..258 {
        t.step(Commands::new());
    }
    let hash = t.state().hash();
    assert_eq!(t.state().scripts.cells("reward", 1)[0], 258);
    let path = tmp.0.join("save.ltln");
    let path = path.to_str().unwrap();
    t.save(path).unwrap();
    fs::remove_file(tmp.0.join("reward.as")).unwrap();
    fs::remove_file(tmp.0.join("rules.json")).unwrap();
    assert_eq!(Recording::read(path).unwrap().verify(false).unwrap(), hash);
    let mut restored = Timeline::load(path).unwrap();
    assert_eq!(restored.state().hash(), hash);
    restored.seek(30).unwrap();
    assert_eq!(restored.state().scripts.cells("reward", 1)[0], 30);
    restored.seek(258).unwrap();
    assert_eq!(restored.state().hash(), hash);
}

#[test]
fn memory_is_private_and_shared_by_both_hooks_in_one_transaction() {
    let p = compile(
        r#"
        void OnTick(){
            Remember(15, -2147483648);
            Remember(0, Recall(0) + 6);
            Remember(id % 15u, 9u);
        }
        void OnKill(){
            Remember(0, Recall(0) + kills);
            Experience(Recall(0) + Recall(1));
        }
    "#,
    )
    .unwrap();
    let s = game();
    let mut prior = Memory::default();
    prior[0] = 12;
    let (effects, next) = run_with_memory(&p, &s, 1, 2, prior).unwrap();
    assert_eq!(effects, [Experience(29)]);
    assert_eq!((next[0], next[1], next[15]), (20, 9, i32::MIN));
    assert_eq!(prior[0], 12);
    assert!(s.scripts.memory.is_empty());
    assert_eq!(run(&p, &s, 1, 2).unwrap(), [Experience(17)]);
    let invalid =
        compile("void OnTick(){ Remember(0, 4); } void OnKill(){ Remember(0, Recall(0)/0); }")
            .unwrap();
    assert!(
        run_with_memory(&invalid, &s, 1, 1, prior)
            .unwrap_err()
            .contains("OnKill")
    );
}

#[test]
fn invalid_memory_access_is_checked_and_boolean_values_are_rejected() {
    for body in [
        "Remember(true, 0);",
        "Remember(0, false);",
        "Experience(Recall(false));",
        "Remember(0);",
        "Remember(0,1,2);",
        "int x = Remember(1, 3);",
        "Recall(0);",
        "int Recall = 1;",
        "int Remember = 0;",
        "bool x=Recall(0);",
    ] {
        assert!(
            compile(&format!("void OnTick(){{{body}}}")).is_err(),
            "{body}"
        );
    }
    for body in [
        "Remember(-1, 7);",
        "Remember(16, 1);",
        "int x=Recall(-1);",
        "int x=Recall(16);",
        "Remember(1, 4294967295u);",
        "Remember(4294967295u,1);",
    ] {
        assert!(execute(body).is_err(), "{body}");
    }
    assert!(
        execute("if(false && Recall(16)>0) Remember(-1,0);")
            .unwrap()
            .is_empty()
    );
}

#[test]
fn identical_programs_have_independent_memory_for_each_actor_and_module() {
    let mut s = game();
    let p = compile("void OnTick(){ Remember(0,Recall(0)+int(id)); }").unwrap();
    for name in ["alpha", "beta"] {
        s.rules.programs.insert(name.into(), p.clone());
    }
    let mut prior = Memory::default();
    prior[0] = 100;
    s.scripts
        .memory
        .entry("alpha".into())
        .or_default()
        .insert(2, prior);
    let mut t = Timeline::new(s);
    for _ in 0..3 {
        t.step(Commands::new());
    }
    let r = &t.state().scripts;
    assert_eq!(r.cells("alpha", 2)[0], 106);
    assert_eq!(r.cells("beta", 2)[0], 6);
    assert_eq!(r.cells("alpha", 3)[0], 9);
    assert_eq!(r.cells("not_loaded", 2), Memory::default());
}

#[test]
fn fault_in_later_actor_cancels_memory_and_rewards_for_the_whole_module() {
    let mut s = game();
    s.rules.programs.insert(
        "bad".into(),
        compile(
            r#"
        void OnTick(){
            Remember(0,Recall(0)+10);
            Experience(5);
            if (tick==3 && id==4) Remember(16,1);
        }
    "#,
        )
        .unwrap(),
    );
    s.rules.programs.insert(
        "good".into(),
        compile("void OnTick(){ Remember(1,Recall(1)+1); Experience(1); }").unwrap(),
    );
    let mut t = Timeline::new(s);
    for _ in 0..5 {
        t.step(Commands::new());
    }
    let r = &t.state().scripts;
    assert_eq!(r.faults["bad"], 3);
    assert_eq!(r.activations["bad"], 8);
    for (&id, a) in &t.state().actors {
        assert_eq!(r.cells("bad", id)[0], 20);
        assert_eq!(r.cells("good", id)[1], 5);
        assert_eq!(a.xp, 15);
    }
    let hash = t.state().hash();
    t.seek(2).unwrap();
    assert!(t.state().scripts.faults.is_empty());
    t.seek(5).unwrap();
    assert_eq!(t.state().hash(), hash);
}

#[test]
fn cells_survive_respawn_and_zeroed_removed_or_unloaded_rows_are_reclaimed() {
    let mut s = game();
    s.actors.get_mut(&2).unwrap().hp = 0;
    s.game.options.respawn_ticks = 1;
    s.rules.programs.insert(
        "memory".into(),
        compile(
            r#"
        void OnTick(){
            if(alive && id==2) Remember(0,Recall(0)+1);
            if(id==3) Remember(0,0);
        }
    "#,
        )
        .unwrap(),
    );
    let mut prior = Memory::default();
    prior[0] = 10;
    for id in [2, 3, 99] {
        s.scripts
            .memory
            .entry("memory".into())
            .or_default()
            .insert(id, prior);
    }
    s.scripts
        .memory
        .entry("unloaded".into())
        .or_default()
        .insert(1, prior);
    let mut t = Timeline::new(s);
    t.step(Commands::new());
    let r = &t.state().scripts;
    assert_eq!(r.memory.len(), 1);
    assert_eq!(r.memory["memory"].len(), 1);
    assert_eq!(r.cells("memory", 2)[0], 10);
    t.step(Commands::new());
    assert!(t.state().actors[&2].alive());
    assert_eq!(t.state().scripts.cells("memory", 2)[0], 11);
}

#[test]
fn late_remote_jump_removes_a_speculative_fault_and_recomputes_cells() {
    use lichenthrope::{
        Simulation,
        net::{Policy, Rollback},
    };
    let mut s = game();
    s.actors.get_mut(&3).unwrap().bot = false;
    s.rules.programs.insert(
        "motion".into(),
        compile(
            r#"
        void OnTick(){
            Remember(0, Recall(0)+1);
            if(id==3 && grounded && tick==1) Remember(16,0);
            if(!grounded) Remember(1,Recall(1)+1);
        }
    "#,
        )
        .unwrap(),
    );
    let mut predicted = Rollback::new(s.clone(), 1, 3, 0, Policy::Warn).unwrap();
    let mut direct = Simulation::with_parallel(s, false);
    let actual = Input {
        action: Action::Jump,
        ..Default::default()
    };
    for _ in 0..16 {
        assert!(predicted.advance(Input::default()).unwrap());
        direct.step(Commands::from([(3, actual)]));
    }
    assert_eq!(predicted.timeline().state().scripts.faults["motion"], 1);
    for tick in (0..16).rev() {
        predicted.receive(tick, actual).unwrap();
    }
    predicted.reconcile().unwrap();
    let corrected = predicted.timeline().state();
    assert!(predicted.rollbacks > 0);
    assert!(corrected.scripts.faults.is_empty());
    assert_eq!(corrected.scripts.cells("motion", 3)[0..2], [16, 16]);
    assert_eq!(corrected.hash(), direct.state().hash());
}

#[test]
fn documented_streak_counter_handles_multi_defeat_and_resets_on_death() {
    let text = include_str!("../docs/scripts.md")
        .split_once("## Private checkpointed memory")
        .unwrap()
        .1;
    let source = text
        .split_once("```cpp")
        .unwrap()
        .1
        .split_once("```")
        .unwrap()
        .0;
    let code = compile(source).unwrap();
    let mut s = game();
    let (effects, row) = run_with_memory(&code, &s, 1, 2, Memory::default()).unwrap();
    assert!(effects.is_empty());
    assert_eq!(row[0], 2);
    let (effects, row) = run_with_memory(&code, &s, 1, 6, row).unwrap();
    assert_eq!(effects, [Experience(150)]);
    assert_eq!(row[0], 2);
    s.actors.get_mut(&1).unwrap().deaths = 1;
    let (effects, row) = run_with_memory(&code, &s, 1, 1, row).unwrap();
    assert!(effects.is_empty());
    assert_eq!(&row[..2], &[1, 1]);
}

#[test]
fn bounded_functions_loop_locals_and_short_circuiting() {
    let p = compile(
        r#"
        const int count = 5;
        void OnTick() {
            int result = 2;
            for (int i = 0; i < count; ++i) {
                int cleared;
                cleared++;
                if (i == 1) continue;
                if (i == 4) break;
                result += twice(i) + cleared;
            }
            receipt(result, alive);
        }
        int twice(const int n) { return n * 2; }
        int payout(int n) {
            if (n > 10) return n;
            else return 0;
        }
        void receipt(int n, bool apply) {
            if (!apply) return;
            Experience(apply ? payout(n) : 1/0);
            for (uint k=4u; k>0u; k-=2) {
                int i = 0;
                for (int j=0; j<=1; j++) { i += int(k); }
                Armor(i);
            }
        }
    "#,
    )
    .unwrap();
    let p: Program = rmp_serde::from_slice(&rmp_serde::to_vec(&p).unwrap()).unwrap();
    assert_eq!(
        run(&p, &game(), 1, 0).unwrap(),
        [Experience(15), Armor(8), Armor(4)]
    );
    assert_eq!(
        execute("int v=0;for (int i=0;i<64;i++) {v+=1;}Mend(v);").unwrap(),
        [Mend(64)]
    );
    assert!(
        execute("for (int i=5;i<2;i++) Damage(1/0);")
            .unwrap()
            .is_empty()
    );
}

#[test]
fn rejects_unbounded_or_ambiguous_expansion() {
    for body in [
        "void OnTick(){for (int i=0; i<65; ++i){}}",
        "void OnTick(){for (int i=0; i<10; i--){}}",
        "void OnTick(){for (int i=0; i<10; i+=0){}}",
        "void OnTick(){for (int i=0; i<hp; ++i){}}",
        "void OnTick(){for (int i=0; i<5; ++i){i--;}}",
        "void OnTick(){for (int i=0; i<64; ++i) for(int j=0; j<64; ++j) {}}",
        "void OnTick(){break;}",
        "void OnTick(){continue;}",
        "void OnTick(){f(1);} void f(int n){f(n);}",
        "void OnTick(){f(1);} void f(int n){g(n);} void g(int n){f(n);}",
        "void OnTick(){int n=4;f();} void f(){Mend(n);}",
        "void OnTick(){int n=f();} int f(){if(alive)return 1;}",
        "void OnTick(){int n=f();} void f(){}",
        "void OnTick(){} int f(){return false;}",
        "void OnTick(){} int f(int n,int n){return 1;}",
        "void OnTick(){Mend(1?2:3);}",
        "void OnTick(){Mend(alive?2:false);}",
        "void OnTick(){for (int i=0; i<5; ++i){bad();}} void bad(){break;}",
        "void OnCheckpoint(int n){}",
    ] {
        assert!(compile(body).is_err(), "accepted {body}");
    }
}

#[test]
fn event_hooks_are_ordered_atomic_and_serialized() {
    use lichenthrope::script::{Events, run_events};
    let program = compile(
        r#"
        void OnCheckpoint() { add(7); Experience(Recall(0)%1000+checkpoint+chapter); }
        void OnDeath(){add(2);}
        void OnRound(){add(4);}
        void OnBattery(){add(5);}
        void OnWave(){add(6);}
        void OnRespawn(){add(3);}
        void OnKill(){add(1);}
        void OnTick(){Remember(0,0);}
        void add(int n){Remember(0,10*Recall(0)+n);}
    "#,
    )
    .unwrap();
    let p: Program = rmp_serde::from_slice(&rmp_serde::to_vec(&program).unwrap()).unwrap();
    let events = Events {
        death: true,
        respawn: true,
        round: true,
        battery: true,
        wave: true,
        checkpoint: true,
    };
    let (effects, cells) = run_events(&p, &game(), 1, 1, Memory::default(), events).unwrap();
    assert_eq!(effects, [Experience(567)]);
    assert_eq!(cells[0], 1_234_567);
    assert!(run(&p, &game(), 1, 0).unwrap().is_empty());
    let invalid =
        compile("void OnRespawn(){Remember(0,2);Mend(3);}void OnCheckpoint(){Armor(1/0);}")
            .unwrap();
    assert!(
        run_events(&invalid, &game(), 1, 0, Memory::default(), events)
            .unwrap_err()
            .starts_with("OnCheckpoint:")
    );
}

#[test]
fn fixed_point_decimals_vectors_and_actor_properties() {
    let p=compile(r#"
        const float ratio = 0.25f;
        float norm2(vec3 p) { return dot(p,p); }
        void OnTick(){
            vec3 a = vec3(3.0f,4.,0.0);
            vec3 b(0,1,0);
            vec3 c = cross(a,b);
            vec3 d;
            d.z = c.z + .5;
            d.y += 1e-1f * 10.0f;
            Mend(int(2*d.z));
            Armor(int(10*length(a)));
            Experience(int(norm2(a)));
            if(length_squared(c)==9 && normalize(vec3(0))==vec3() && position==this_mo.position && velocity==this_mo.velocity && facing==this_mo.GetFacing() && id==this_mo.GetID()) {
                Haste(int(dot(normalize(a),a)*10.0 + 0.5));
            }
            vec3 p=position+4.0*b-2*b;
            Damage(int(distance_squared(p,position)));
            Mend(int(4*mix(0.0, 14.0,ratio)));
            Armor(int(floor(-0.2)+ceil(1.2)+sqrt(49.0)));
            Damage(int(clamp(abs(-8.0),0,5)));
            Damage(int((2*a/4).x*2));
            Haste(int(1.0f/3.0f*4096));
            Haste(int(time_step*4096.0));
        }"#).unwrap();
    let p: Program = rmp_serde::from_slice(&rmp_serde::to_vec(&p).unwrap()).unwrap();
    assert_eq!(
        run(&p, &game(), 1, 0).unwrap(),
        [
            Mend(7),
            Armor(50),
            Experience(25),
            Haste(50),
            Damage(4),
            Mend(14),
            Armor(8),
            Damage(5),
            Damage(3),
            Haste(1365),
            Haste(34)
        ]
    );
}

#[test]
fn math_rejects_invalid_types_and_bounds() {
    for src in [
        "vec3 x=true;",
        "float a=vec3(2);",
        "vec3 x=vec3(2,1);",
        "vec3 v;v.q=3;",
        "vec3 v;v.z=false;",
        "vec3 v;float a = 2/v;",
        "float f=1.0e;",
        "for (float i=0;i<2;++i) {}",
        "vec3 p=position;Mend(int(p/0));",
        "Mend(int(sqrt(-1.)));",
        "Mend(int(clamp(0,2,1)));",
        "vec3 p=vec3(8192);Damage(int(dot(p,p)));",
        "vec3 p=vec3(1);p.x/=0;",
        "float x=8192.0 * 8192.0;",
    ] {
        assert!(execute(src).is_err(), "accepted {src}");
    }
    let p = compile("void OnTick(){ vec3 v;Mend(int(length(v)));}").unwrap();
    for ops in [
        serde_json::json!([{"Load":0},{"Axis":4}]),
        serde_json::json!([{"Fixed":1},{"SetAxis":[0,3]}]),
        serde_json::json!([{"Fixed":1},{"Math":"Dot"}]),
        serde_json::json!([{"Fixed":1},{"Cast":"Vec3"}]),
    ] {
        let mut json = serde_json::to_value(&p).unwrap();
        json["tick"]["ops"] = ops;
        assert!(serde_json::from_value::<Program>(json).is_err());
    }
}

#[test]
fn fixed_point_legacy_math_and_random_streams() {
    let src = r#"
        float a=RangedRandomFloat(-4.0,6.0);
        float b=RangedRandomFloat(1.0,1.0);
        if (a>=-4 && a<=6 && b==1) Armor(7);
        if (rand()>=0 && mix(vec3(2),vec3(8),0.5).y==5) Haste(5);
        if (sin(M_PI/2)==1 && sin(-M_PI/2)==-1 && cos(M_PI)==-1 && cos(0)==1) Damage(4);
        if (abs(sin(1)-.84147)<.001 && abs(cos(-1)-.5403)<.001) Damage(6);
        if (abs(acos(-1)-M_PI)<.001 && asin(0)==0 && abs(atan(1)-M_PI/4)<.001) Damage(8);
        if (abs(atan2(-1,-1)+3*M_PI/4)<.001) Damage(9);
        if (pow(4,.5)==2 && pow(2,-3)==.125 && pow(-2,3)==-8 && pow(.0625,-.5)==4) Mend(25);
        Experience(int((a+4)*100));
    "#;
    let first = execute(src).unwrap();
    assert_eq!(first, execute(src).unwrap());
    assert_eq!(
        &first[..7],
        &[
            Armor(7),
            Haste(5),
            Damage(4),
            Damage(6),
            Damage(8),
            Damage(9),
            Mend(25)
        ]
    );
    for op in [
        "pow(2,1000)",
        "pow(0,-1)",
        "pow(-1,.25)",
        "asin(2)",
        "acos(-2)",
    ] {
        assert!(execute(&format!("float f={op};")).is_err(), "{op}");
    }
}
