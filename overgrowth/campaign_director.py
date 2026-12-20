"""Live Ice Cliff budget test against either engine. Run via multiplayer.py.

The old scaling suite picks an enemy count by searching for an ID-dependent
trait. Shadow and particle objects have separate ID ranges in Lichenthrope,
so that search can change the budget before the first checkpoint. Use the
same six fixtures and explicit equipment seeds for each engine.
"""

from ogmp.campaign_scaling_suite import CAMPAIGN, FACTORS, LEVEL, RENDER_KEYS
from ogmp.newcampaign_local_suite import _ready, _skip
from ogmp.scenarios import script_errors

BASE = (1, 1, 1, 0)


def campaign_scaling(ctx):
    return campaign_director(ctx, network=True)


def campaign_director(ctx, network=False):
    host = ctx.instance("director_host", width=640, height=360, keys=dict(
        RENDER_KEYS, mp_port="27974", difficulty_preset_value="3", game_difficulty="1",
        global_time_scale_mult="1", tutorials="false", auto_ledge_grab="false",
        campaign_mp_scaling="true", difficulty_scaling="true", campaign_ai_scaling="false",
        campaign_armor_scaling="false", campaign_weapon_scaling="false",
        player_invincible="true",
    ))
    bridge = host.bridge

    def run(body, target="level"):
        return bridge.call("exec", target=target, code=body)

    def wait(check, description):
        return bridge.wait(check, 45, step=.12, what=description)

    def party():
        return bridge.status()["online"]["players"]

    def actors():
        return {c["common_id"]: c for c in bridge.state()}

    def stats(record):
        return tuple(record["combat_stats"][k] for k in FACTORS)

    def sample():
        live = actors()
        return [stats(live[n]) for n in originals]

    def reinforcements():
        return sorted((guards.index(c["campaign_scaling_source"]), stats(c))
                      for c in actors().values() if c.get("campaign_scaling_source") in guards)

    run(f'LobbyBeginHost(); LobbySetSelection("{CAMPAIGN}","{CAMPAIGN}","{LEVEL}",false); LobbyStart();', "menu")
    _ready(host)
    _skip(host)
    boss = 67
    run("""
        for (int i=0; i<GetNumCharacters(); ++i) {
            MovementObject@ c = ReadCharacter(i);
            if (c.controlled && !c.network_proxy) c.static_char = true;
        }
        Object@ wolf = ReadObjectFromID(67);
        wolf.SetEnabled(true);
        wolf.GetScriptParams().SetInt("Campaign Boss",1);
        wolf.GetScriptParams().SetInt("Campaign Scaling Seed",334);
        ReadCharacterID(67).ReceiveScriptMessage("set_combat_allowed false");
    """)
    x, y, z = bridge.me()["pos"]
    guards = []
    for i in range(6):
        if network and i == 0:
            # ExtraSeed reads the original ID of the first encounter actor
            # even if a loadout seed is set. Use an authored rabbit, whose
            # ID is stable when transient draw objects receive different IDs.
            actor = 78
            run(f"""
                Object@ rabbit = ReadObjectFromID({actor});
                rabbit.SetEnabled(true);
                rabbit.SetTranslation(vec3({x+2}, {y+.2}, {z+2}));
                rabbit.GetScriptParams().SetString("Teams","scaling_enemy");
                ReadCharacterID({actor}).position = rabbit.GetTranslation();
                ReadCharacterID({actor}).velocity = vec3(0);
            """)
        else:
            actor = bridge.call("spawn", path="Data/Objects/IGF_Characters/IGF_GuardActor.xml",
                                pos=[x+2+.7*i, y+.2, z+2], teams="scaling_enemy")["object_id"]
        guards.append(actor)
        run(f"""
            ScriptParams@ p=ReadObjectFromID({actor}).GetScriptParams();
            p.SetInt("Campaign Boss",0);
            p.SetInt("Wearing Metal Armor",1);
            p.SetInt("Campaign Scaling Seed",{335+i});
            ReadCharacterID({actor}).Execute("SetParameters();");
            ReadCharacterID({actor}).ReceiveScriptMessage("set_combat_allowed false");
        """)
    originals = [boss, *guards]
    goal = "defeat " + " ".join(map(str, guards))
    run("""
        for (int i=0; i<GetNumHotspots(); ++i) {
            Hotspot@ h=ReadHotspot(i);
            ScriptParams@ p=ReadObjectFromID(h.GetID()).GetScriptParams();
            if (!h.HasVar("progress") || !p.HasParam("goal_0")) continue;
            string key = "goal_" + h.GetIntVar("progress");
            p.SetString(key, "%s");
            p.SetString(key+"_pre", "");
            p.SetString(key+"_post", "");
            h.SetFloatVar("win_time",-1.0f);
        }
    """ % goal)
    assert sample() == [BASE]*7
    run("for(int i=0;i<3;++i) LobbyAddBot();")
    wait(lambda: len(party()) == 4 and sum(p["bot"] for p in party()) == 3, "three allies")
    assert sample() == [BASE]*7, "mid-encounter join changed enemy stats"
    run("Online_CaptureEnemyDifficulty();")
    wait(lambda: len(reinforcements()) >= 2, "checkpoint recruits")
    # Two of the original guards buy vitality. One buys damage. The others
    # have no stat change, including both reinforcements.
    health = (1.2200000286102295, 1, 1, 0)
    damage = (1, 1.024999976158142, 1, 0)
    result = sample()
    assert result == [BASE, health, damage, BASE, health, BASE, BASE], result
    hires = reinforcements()
    # The authored civilian is skipped when choosing the reinforcement model here.
    source = int(network)
    assert hires == [(source, BASE), (source + 1, BASE)], hires
    if network:
        owner = next(p["avatar_id"] for p in party() if p["bot"])
        bridge.call("level_messages", prefix="director_throw")
        run('int weapon=CreateObject("Data/Items/DogWeapons/DogSword.xml",true);'
            f'ReadItemID(weapon).last_held_char_id_={owner};ReadItemID(weapon).SetThrown();'
            'ReadObjectFromID(weapon).SetTranslation(vec3(0,1000,0));'
            'level.SendMessage("director_throw "+weapon);')
        thrown = int(bridge.call("level_messages", prefix="director_throw")["messages"][-1].split()[1])
    run("".join(f'LobbyRemovePlayer({p["id"]});' for p in party() if p["bot"]))
    wait(lambda: len(party()) == 1, "allies depart")
    assert sample() == result, "leaving changed the current encounter"
    run("Online_CaptureEnemyDifficulty();")
    wait(lambda: sample() == [BASE]*7, "solo difficulty restored at checkpoint")
    assert not script_errors(host), script_errors(host)
    metrics = {"seeded": result, "extra": hires}
    if not network:
        return {"passed": True, "metrics": metrics, "notes": []}

    # A dropped or thrown weapon can outlive a bot who left the session. The
    # impact should retain its velocity and damage, without an invalid AI target.
    assert owner not in {c["id"] for c in actors().values()}
    bridge.call("level_messages", prefix="director_hit")
    run(f'ItemObject@ item=ReadItemID({thrown});item.SetLinearVelocity(vec3(6,0,0));'
        'bool was_armored=g_wearing_metal_armor;g_wearing_metal_armor=false;'
        'this_mo.velocity=vec3(0);float bone=temp_health;float blood=blood_health;'
        f'HitByItem("metal",this_mo.position,{thrown},1);g_wearing_metal_armor=was_armored;'
        'level.SendMessage("director_hit "+attacked_by_id+"|"+(length(this_mo.velocity)>0)+"|"+'
        '(temp_health<bone||blood_health<blood));', guards[0])
    assert bridge.call("level_messages", prefix="director_hit")["messages"][-1] == "director_hit -1|true|true"

    def read_settings(peer):
        peer.bridge.call("level_messages", prefix="director_options")
        peer.bridge.call("exec", target="level", code=(
            'level.SendMessage("director_options "+GetConfigValueString("difficulty_preset")+"|"+'
            'GetConfigValueBool("campaign_mp_scaling")+"|"+GetConfigValueBool("campaign_ai_scaling")+"|"+'
            'GetConfigValueFloat("game_difficulty"));'))
        return peer.bridge.call("level_messages", prefix="director_options")["messages"][-1].split(" ", 1)[1]

    # The original Ice Cliff director spends discrete upgrades across the
    # seven seeded actors and hired guards. Encode the entire reference
    # distribution as (health purchases, damage purchases) in spawn order.
    expected = {
        2: ([(0, 0), (1, 1), (0, 2), (0, 0), (1, 0), (0, 1), (0, 1)], [(0, 1), (0, 0)]),
        3: ([(1, 0), (2, 1), (0, 4), (0, 2), (2, 2), (1, 1), (0, 2)], [(0, 2), (0, 0)]),
        4: ([(2, 0), (2, 1), (0, 4), (0, 2), (2, 2), (2, 1), (0, 2)], [(1, 2), (1, 0), (0, 3)]),
    }

    def reference(pair):
        health, attack = pair
        vitality = (1, 1.2200000286102295, 1.440000057220459)
        power = (1, 1.024999976158142, 1.0499999523162842, 1.0750000476837158, 1.100000023841858)
        return vitality[health], power[attack], 1, 0

    def measure(n):
        run("Online_CaptureEnemyDifficulty();")
        # Actor revisions and replacement spawns are published by the next
        # campaign poll. Sample after it, even when the last budget was nonzero.
        deadline = bridge.status()["game_time"] + 1.25
        wait(lambda: bridge.status()["game_time"] >= deadline, f"publish {n}-human budget")
        assert sample() != [BASE]*7
        profile = sample()
        hires = reinforcements()
        seats, added = expected[n]
        assert profile == list(map(reference, seats)), (n, "actor purchases", profile)
        assert hires == list(enumerate(map(reference, added), start=source)), (n, "reinforcement purchases", hires)
        print(f"Verified {n} human seats, seven actor budgets and {len(added)} reinforcements", flush=True)
        metrics[f"party_{n}"] = {"stats": profile, "hires": hires}

    run("LobbyAddLocalPlayer();")
    wait(lambda: len(party()) == 2, "two local players")
    measure(2)
    guest = ctx.instance("director_guest", width=640, height=360, keys=dict(
        RENDER_KEYS, mp_port="27975", game_difficulty="0", global_time_scale_mult="0.8",
        tutorials="true", auto_ledge_grab="true", campaign_mp_scaling="false",
        difficulty_scaling="true", campaign_ai_scaling="false", campaign_armor_scaling="false",
        campaign_weapon_scaling="false", player_invincible="true",
    ))
    guest.bridge.call("connect", ip="127.0.0.1:27974")
    _ready(guest)

    def joined(n):
        return len(party()) == len(guest.bridge.status()["online"]["players"]) == n

    wait(lambda: joined(3), "late-joining remote human")
    wait(lambda: read_settings(guest) == read_settings(host), "late guest receives campaign settings")
    measure(3)
    guest.bridge.call("exec", target="level", code="LobbyAddLocalPlayer();")
    wait(lambda: joined(4), "second remote local player")
    measure(4)
    guest.bridge.call("exec", target="level", code=(
        'SetConfigValueString("difficulty_preset","Casual");SetConfigValueBool("campaign_mp_scaling",false);'))
    wait(lambda: read_settings(guest) == read_settings(host) == "Expert|true|false|1", "host authority")

    # Disabling scaling can change the stats, never the fraction of damage
    # already sustained, or the number of knockout shields already used.
    run('ReadCharacterID(67).Execute("permanent_health=0.4f;temp_health=0.4f;blood_health=0.4f;ko_shield=1;");')
    run('SetConfigValueBool("campaign_mp_scaling",false);Online_CaptureEnemyDifficulty();')
    wait(lambda: sample() == [BASE]*7, "host disables stat scaling")
    wait(lambda: read_settings(guest) == "Expert|false|false|1", "guest sees host selection")
    wolf = actors()[boss]
    assert wolf["permanent_health"] <= 0.4001 and wolf["combat_stats"]["ko_shield"] == 1
    for peer in (host, guest):
        assert not script_errors(peer), script_errors(peer)
        assert not peer.bridge.call("nan_scan").get("characters"), peer.name
    return {"passed": True, "metrics": metrics, "notes": []}
