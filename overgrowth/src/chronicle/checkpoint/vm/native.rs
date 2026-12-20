//! Native script fields have no AngelScript member graph to reflect. Only
//! transfer known pointer-free regions. In particular asOBJ_POD is NOT a
//! sufficient condition for byte copying, even for types without a destructor.
use super::{Archive, Handle, Kind, Result};

fn layout(name: &[u8]) -> Option<(u32, &'static [(usize, usize)])> {
    Some(match name {
        b"TokenIterator" => (24, &[(0, 24)]),
        b"CollisionPoint" => (44, &[(0, 44)]),
        b"NavPoint" => (16, &[(0, 13)]),
        // Use the initialized members exclusively, not the alignment
        // bytes after the sequence number or the keyboard modifiers.
        b"KeyboardPress" => (16, &[(0, 2), (4, 10)]),
        b"MousePress" => (8, &[(0, 2), (4, 4)]),
        b"ControllerPress" => (12, &[(0, 12)]),
        _ => return None,
    })
}

pub(super) unsafe fn transfer(
    arc: &mut Archive,
    name: &[u8],
    kind: Kind,
    object: Handle,
) -> Result<bool> {
    let Some((width, ranges)) = layout(name) else {
        return Ok(false);
    };
    if kind.size != width || object.is_null() || kind.handle {
        return Err("unexpected native script storage");
    }
    for &(byte, len) in ranges {
        unsafe { arc.field(object.add(byte), len)? };
    }
    if name == b"NavPoint" && unsafe { *object.cast::<u8>().add(12) } > 1 {
        return Err("invalid navigation validity flag");
    }
    Ok(true)
}

// These handles or behaviors are attached to local renderer and menu
// ownership. Keep this an explicit list. A new binding or user-defined
// type must not implicitly opt out of prediction or replay verification.
fn presentation(name: &[u8]) -> bool {
    matches!(
        name,
        b"CItem"
            | b"GUIState"
            | b"HUDImage"
            | b"HUDImages"
            | b"IMChangeImageFadeOutIn"
            | b"IMChangeTextFadeOutIn"
            | b"IMContainer"
            | b"IMDivider"
            | b"IMElement"
            | b"IMFadeIn"
            | b"IMFixedMessageOnClick"
            | b"IMFixedMessageOnMouseOver"
            | b"IMFuncOnClick"
            | b"IMGUI"
            | b"IMImage"
            | b"IMMessage"
            | b"IMMouseClickBehavior"
            | b"IMMouseOverBehavior"
            | b"IMMouseOverFadeIn"
            | b"IMMouseOverMove"
            | b"IMMouseOverPulseBorder"
            | b"IMMouseOverPulseBorderAlpha"
            | b"IMMouseOverPulseColor"
            | b"IMMouseOverScale"
            | b"IMMouseOverShowBorder"
            | b"IMMouseOverSound"
            | b"IMMoveIn"
            | b"IMPulseAlpha"
            | b"IMPulseBorderAlpha"
            | b"IMSoundOnClick"
            | b"IMSpacer"
            | b"IMText"
            | b"IMTextSelectionList"
            | b"IMUIContext"
            | b"IMUIImage"
            | b"IMUIText"
            | b"IMUpdateBehavior"
            | b"MenuItem"
            | b"ScreenMetrics"
            | b"ScriptableUI"
            | b"SizePolicy"
            | b"TextCanvasTexture"
            | b"TextMetrics"
            | b"TextStyle"
    )
}

pub(super) fn external(arc: &mut Archive, name: &[u8], handle: bool) -> Result<()> {
    let mut label = String::from_utf8_lossy(name);
    if handle {
        label.to_mut().push('@');
    }
    if !presentation(name) {
        eprintln!("No checkpoint binding for native script type {label}");
        return Err("native script state cannot be checkpointed");
    }
    arc.skip(&label);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fail_closed_on_unregistered_native_state() {
        let mut arc = Archive::default();
        for name in [b"IMHiddenRule" as &[u8], b"FutureRule", b"ScriptParams"] {
            assert!(external(&mut arc, name, false).is_err());
            assert!(external(&mut arc, name, true).is_err());
        }
        assert!(arc.unsupported.is_empty());
        external(&mut arc, b"IMGUI", true).unwrap();
        assert_eq!(arc.unsupported.get("IMGUI@"), Some(&1));
    }

    #[test]
    fn keyboard_archive_does_not_read_or_change_padding() {
        let mut arc = Archive::default();
        let mut keys = [0x17u8; 16];
        let kind = Kind {
            size: 16,
            ..Kind::default()
        };
        unsafe {
            assert!(transfer(&mut arc, b"KeyboardPress", kind, keys.as_mut_ptr().cast()).unwrap());
            assert_eq!(arc.bytes, [0x17; 12]);
            keys.fill(0x28);
            arc.reading = true;
            arc.cursor = 0;
            assert!(transfer(&mut arc, b"KeyboardPress", kind, keys.as_mut_ptr().cast()).unwrap());
        }
        assert_eq!(&keys[0..2], &[0x17; 2]);
        assert_eq!(&keys[2..4], &[0x28; 2]);
        assert_eq!(&keys[4..14], &[0x17; 10]);
        assert_eq!(&keys[14..], &[0x28; 2]);
    }
}
