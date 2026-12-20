//! The gameplay witness omits local latency, feed text and network
//! publication timing. A resume point needs the complete scoreboard.
use super::*;
use crate::online::checkpoint::{
    Archive, Flag, Format, List, Map, Name, Result, Set, Unsigned, Word, Words, record,
};

record!(Stats(20,4) {
    STATS_KILLS => Word, STATS_DEATHS => Word, STATS_ASSISTS => Word,
    STATS_CAPTURES => Word, STATS_RETURNS => Word,
});
record!(Life(32,4) {
    LIFE_AVATAR => Word, LIFE_SPAWN_AT => Word,
    LIFE_DOWN => Flag, LIFE_HELD => Flag, LIFE_AWAITING_PLACEMENT => Flag,
    LIFE_SEARCHES => Word, LIFE_PLACED_AT => Word, LIFE_SPAWN => Words<3>,
});
record!(Base(20,4) {
    BASE_TEAM => Word, BASE_POS => Words<3>, BASE_RADIUS => Word,
});
record!(Zone(32,4) {
    ZONE_POS => Words<3>, ZONE_OWNER => Word, ZONE_CLAIMANT => Word,
    ZONE_PROGRESS => Word, ZONE_RADIUS => Word, ZONE_LOCKED => Flag,
});
record!(Blade(60,4) {
    BLADE_HOME => Words<3>, BLADE_POS => Words<3>, BLADE_ID => Word,
    BLADE_TEAM => Word, BLADE_CARRIER => Word, BLADE_TARGET => Word,
    BLADE_PLANTED_BY => Word, BLADE_TIMER => Word, BLADE_ARMING => Word,
    BLADE_DISARMING => Word, BLADE_PLANTED => Flag, BLADE_MOVED => Flag,
});
type Scores = Map<Word, Word>;
record!(Objectives(720,8) {
    OBJECTIVES_STARTED => Word, OBJECTIVES_LAST => Word, OBJECTIVES_TICK => Word,
    OBJECTIVES_MOVE => Word, OBJECTIVES_OVERTIME => Word, OBJECTIVES_NEXT_JUG => Word,
    OBJECTIVES_CURRENT => Word, OBJECTIVES_JUG => Word, OBJECTIVES_JUG_PENDING => Word,
    OBJECTIVES_FIRST_INFECTED => Word, OBJECTIVES_DEFENDER => Word,
    OBJECTIVES_MOVING => Flag, OBJECTIVES_PRESSURES => Flag, OBJECTIVES_ENTERED => Flag,
    OBJECTIVES_ZONES => List<Zone>, OBJECTIVES_BLADES => List<Blade>,
    OBJECTIVES_VIP => Scores, OBJECTIVES_CONVERSIONS => Scores, OBJECTIVES_VIP_WAIT => Scores,
    OBJECTIVES_POINTS => Scores, OBJECTIVES_STREAKS => Scores, OBJECTIVES_PENALTIES => Scores,
    OBJECTIVES_CONTROL => Scores, OBJECTIVES_ALPHAS => Set<Word>,
    OBJECTIVES_LAST_BONUS => Set<Word>, OBJECTIVES_CARRIERS => Set<Word>,
    OBJECTIVES_RESPAWN_NOW => Set<Word>, OBJECTIVES_VIP_AT_GOAL => Set<Word>,
    OBJECTIVES_BETRAYALS => List<Word>, OBJECTIVES_MARKERS => crate::json::jsonhelper::checkpoint::Root,
});

use crate::online::checkpoint::EventQueue as Feed;

unsafe fn visit(archive: &mut impl Archive, full: bool) -> Result<()> {
    unsafe {
        let p = ffi::global_state();
        macro_rules! field {
            ($at:ident, $ty:ty) => {
                <$ty as Format>::visit(p.add($at), archive)?;
            };
        }
        field!(STATE_GAME, Objectives);
        field!(STATE_NEXT_ALPHA, List<Word>);
        if full {
            field!(STATE_SAVED_ELAPSED, Word);
        }
        field!(STATE_SCORES,Map<Unsigned,Stats>);
        field!(STATE_ROUND_POINTS, Scores);
        field!(STATE_ROUND_WINS, Scores);
        field!(STATE_TEAM_CAPTURES, Scores);
        field!(STATE_ROUND_DEATHS,Map<Unsigned,Word>);
        field!(STATE_BASES, List<Base>);
        if full {
            field!(STATE_MARKERS, List<Words<3>>);
        }
        field!(STATE_PENDING_DEATHS, List<Unsigned>);
        field!(STATE_ROUND, Word);
        field!(STATE_ROUND_WINNER, Word);
        field!(STATE_TEAMS_READY, Flag);
        field!(STATE_BASES_READY, Flag);
        field!(STATE_FINAL, Flag);
        field!(STATE_PENDING_FINISH, Flag);
        field!(STATE_ROUND_SHOP_OFFERED, Flag);
        field!(STATE_LIVES,Map<Unsigned,Life>);
        field!(STATE_DEFEATED, Set<Word>);
        field!(STATE_WINNER, Name);
        field!(STATE_OBJECTIVE, Name);
        if full {
            field!(STATE_FEED, Feed);
            field!(STATE_PING,Map<Unsigned,Word>);
            field!(STATE_FINISHED, Word);
            field!(STATE_NEXT_PUBLISH, Word);
            field!(STATE_NEXT_UPDATE, Word);
            field!(STATE_INITIALIZED, Flag);
            field!(STATE_SCORE_CHANGED, Flag);
        } else {
            field!(STATE_INITIALIZED, Flag);
            field!(STATE_NEXT_UPDATE, Word);
        }
    }
    Ok(())
}

/// # Safety
/// The active match is at a tick boundary, with no UI, game or network
/// thread concurrently accessing a scoreboard entry.
pub unsafe fn score(archive: &mut impl Archive) -> Result<()> {
    unsafe { visit(archive, true) }
}

/// # Safety
/// Same requirements as `score`. Only supports the read-only digest pass.
pub unsafe fn points(archive: &mut impl Archive) -> Result<()> {
    if archive.reading() {
        return Err("cannot restore from a score witness");
    }
    unsafe { visit(archive, false) }
}
