// Adapted from Game/connection_closed_reason.h. SPDX-License-Identifier: Apache-2.0
//! Wire reasons are shared with Overgrowth Online. A normal disconnect
//! must not display an error dialog.
use crate::logging::logdata;

pub(super) fn unusual(code: i32) -> bool {
    code >= 2000
}

fn description(code: i32) -> &'static str {
    match code {
        1000 => "No error specified!",
        2000 => "Host has received a malformed request and has closed the connection with you!",
        2001 => "This lobby is full!",
        2002 => "This lobby is private, ask for an invite!",
        2003 => "You've been banned from this lobby",
        2004 => "The host has stopped hosting!",
        2005 => "You are missing files, make sure to have the right mods enabled!",
        2006 => "You are not allowed to use the editor in this lobby!",
        2007 => {
            "Your Lichenthrope is older than the host's. Install the same version as the host to join."
        }
        2008 => {
            "The host's Lichenthrope is older than yours. You both need the same version to play together."
        }
        2009 => {
            "You are not using the same mods the host is! The host has received a full list of expected mods!"
        }
        2010 => "This game is in progress and the host has closed late joining.",
        2012 => {
            "The live match could not be synchronized. Check the game version and mods, then reconnect."
        }
        2011 => {
            "The host did not respond or its session identity changed. Check the address and reconnect."
        }
        _ => {
            eprintln!("Unspecified connection close code {code}");
            ""
        }
    }
}
pub(super) fn notification(code: i32, remote: bool) -> (&'static [u8], &'static str) {
    let message = description(code);
    let (title, origin): (&[u8], _) = if remote {
        (b"Connection Closed", "Connection closed by the host")
    } else {
        (b"Connection Lost", "Connection lost")
    };
    let line = format!("{origin}: {message}\n");
    logdata::record(
        logdata::WARNING,
        b"mp",
        b"disconnect.rs",
        line!() as i32,
        line.as_bytes(),
    );
    (title, message)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_abnormal_exits_open_a_dialog() {
        assert!(!unusual(1000));
        assert!(!unusual(1001));
        for n in 2000..=2011 {
            assert!(unusual(n));
            assert!(!description(n).is_empty());
        }
        assert!(description(2009).contains("mods"));
        assert!(description(2010).contains("late joining"));
        assert!(description(-1).is_empty());
    }
}
