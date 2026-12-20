//! Player-specific prompts from the current campaign hotspot. These use
//! Lichenthrope's actual bindings and update in place as the player moves.
use super::*;

fn instruction(topic: &str, a: &Actor, pad: bool) -> (&'static str, String) {
    let key = |keyboard, controller| if pad { controller } else { keyboard };
    let jump = key("Space", "A");
    let evade = key("Left Shift", "B");
    let use_key = key("E", "X");
    let attack = key("left mouse", "RT");
    let guard = key("right mouse", "LT");
    let sneak = key("Ctrl", "LB");
    let grab = key("Q", "Y");
    let throw = key("F", "RB");
    match topic {
        "basic" => (
            "Movement",
            key(
                "Move with WASD and turn the camera with the mouse.",
                "Move with the left stick and look with the right stick.",
            )
            .into(),
        ),
        "jump_climb" if a.parkour.grip.is_some() => (
            "Climbing",
            format!(
                "Push forward to pull up. Move sideways to shimmy, or press {evade} to let go."
            ),
        ),
        "jump_climb" => (
            "Climbing",
            format!(
                "Hold {jump} toward a ledge to grab it. Keep moving forward to pull yourself up."
            ),
        ),
        "walljump" => (
            "Wall jump",
            format!("Run into the wall, release {jump}, then press it again as you steer away."),
        ),
        "jump_higher" => (
            "Jump height",
            format!("Hold {jump} through takeoff for extra height. Release early for a short hop."),
        ),
        "jump_long" => (
            "Long jump",
            format!(
                "Build up speed and hold {jump} as you reach the edge. Keep steering in the air."
            ),
        ),
        "combat" if a.guard < 300 => (
            "Guard",
            format!("Your guard is low. Step back or dodge with {evade} to recover."),
        ),
        "combat" => (
            "Combat",
            format!("Attack with {attack}, block with {guard} or move and press {evade} to dodge."),
        ),
        "jumpkick" => (
            "Air attack",
            format!("Jump with {jump}, then press {attack} as you close the distance."),
        ),
        "knife" if a.gear == Gear::Empty => (
            "Equipment",
            format!(
                "Press {use_key} near a loose item to pick it up. Step away from incoming strikes."
            ),
        ),
        "knife" => (
            "Equipment",
            format!("Attack with {attack} or face a nearby target and press {throw} to throw."),
        ),
        "throw" if a.gear != Gear::Empty => (
            "Throwing",
            format!(
                "Face your target and press {throw}. Use {use_key} to retrieve a dropped item."
            ),
        ),
        "throw" => (
            "Defense",
            format!("Face your opponent and hold {guard} to block, or dodge with {evade}."),
        ),
        "flip_roll" => (
            "Evasion",
            format!("Move and press {evade} to dodge. Change direction to avoid another attack."),
        ),
        "stealth" => (
            "Stealth",
            format!("Hold {sneak} to move quietly. Get close from behind and hold {grab} to grab."),
        ),
        "talk" => ("Conversation", format!("Press {use_key} to interact.")),
        _ => ("Hint", topic.chars().take(83).collect()),
    }
}

pub(super) fn draw(ink: &mut Ink, c: &Client, height: f32) {
    let state = c.state();
    if c.screen != Screen::Play
        || state.progression.until.is_some()
        || state.game.campaign.is_none()
    {
        return;
    }
    for (id, pad, bottom) in [(
        c.actor,
        c.setup.nav.active,
        if c.partner.is_some() {
            height * 0.5
        } else {
            height
        },
    )]
    .into_iter()
    .chain(c.partner.map(|id| (id, true, height)))
    {
        let Some(a) = state.actors.get(&id) else {
            continue;
        };
        let (title, text) = if !a.alive() {
            let delay = state
                .game
                .options
                .respawn_ticks
                .saturating_sub(a.dead_ticks)
                .div_ceil(HZ);
            (
                "Regroup",
                format!("Returning to the last rally point in {delay}s."),
            )
        } else if let Some((index, total, task)) = lichenthrope::campaign::training::lesson(state) {
            use lichenthrope::campaign::training::Lesson::*;
            let key = |kb, gp| if pad { gp } else { kb };
            let (goal, button) = match task {
                Move => ("Move two metres", key("WASD", "left stick")),
                Jump => ("Jump from the ground", key("Space", "A")),
                Sneak => ("Crouch", key("Ctrl", "LB")),
                Dodge => ("Dodge on the ground", key("Left Shift", "B")),
                Climb => ("Hold jump into a ledge or wall", key("Space", "A")),
                Strike => ("Hit the sparring partner", key("LMB", "RT")),
                Air => (
                    "Jump and attack near the partner",
                    key("Space then LMB", "A then RT"),
                ),
                Grab => ("Get behind your partner and grab", key("Q", "Y")),
                Guard => ("Raise your guard", key("RMB", "LT")),
                Defeat => ("Defeat your sparring partner", key("LMB", "RT")),
                Knife => ("Pick up the dagger", key("E", "X")),
                Throw => ("Throw the dagger", key("F", "RB")),
                Sword => ("Pick up the sword", key("E", "X")),
                Wolf => ("Defeat the wolf", key("LMB", "RT")),
            };
            (
                "Training",
                format!(
                    "{index}/{total}    {goal} ({button})    ·    Hold {} 2s to skip",
                    key("RMB", "LT")
                ),
            )
        } else if let Some(topic) = lichenthrope::campaign::story::lesson(state, id) {
            instruction(topic, a, pad)
        } else {
            continue;
        };
        let y = if c.partner.is_some() {
            bottom - 78.
        } else {
            (bottom - 143.).min(575.)
        };
        ink.panel(rect(203., y, 874., 61.), BACK);
        ink.panel(rect(203., y, 3., 61.), WARM);
        ink.text(221., y + 7., 15., WARM, title);
        ink.text(221., y + 29., 18., WHITE, text);
    }
}
