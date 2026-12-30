//! Exercise the streaming decoder and shared cursor used by the mixer.
#![forbid(unsafe_code)]
//! Compare against independent FFmpeg reads of local Steam content.
//! No sound device, game session, or copied asset is required.
use lichenthrope_storage::OsStrExt;
use std::{ffi::CString, path::Path};

use crate::{audio::Pcm, internal::path::AssetPath, sound::loader::Decoder};

fn block(player: &Decoder, len: usize) -> Vec<u8> {
    let mut pcm = Pcm::empty();
    player.read(&mut pcm, len / 2).unwrap();
    assert!(pcm.bytes() <= len);
    assert_eq!(player.at_end(), pcm.len() == 0);
    bytemuck::cast_slice(pcm.data()).to_vec()
}

fn compare(path: &Path, frames: i64) -> usize {
    let file = CString::new(path.as_os_str().as_bytes()).unwrap();
    let game = AssetPath::resolve(&file, |dst, source, _| {
        let name = file.as_bytes_with_nul();
        dst[..name.len()].copy_from_slice(name);
        *source = 8;
        true
    });
    assert!(game.valid());

    let queued = Decoder::open(&game);
    let player = queued.clone();
    assert_eq!(player.frames(), frames);
    let width = player.channels() * 2;
    assert!(width > 0 && player.rate() > 0);
    let mut pcm = vec![];
    for len in [2048, 4096, 192, 8192].into_iter().cycle() {
        let block = block(&player, len);
        if block.is_empty() {
            break;
        }
        pcm.extend_from_slice(&block);
        assert_eq!(player.position(), (pcm.len() / width) as i64);
    }
    assert_eq!(pcm.len(), frames as usize * width);
    assert_eq!(queued.position(), frames);
    assert!(queued.rewind());
    drop(queued);
    assert!(!player.at_end());
    assert_eq!(block(&player, 1024), pcm[..1024]);
    for target in [frames / 2, frames - 8, 0, frames / 7] {
        player.seek(target);
        assert_eq!(player.position(), target);
        let start = target as usize * width;
        assert_eq!(
            block(&player, 4096),
            pcm[start..(start + 4096).min(pcm.len())]
        );
    }

    let reference = std::process::Command::new("ffmpeg")
        .args(["-nostdin", "-loglevel", "error", "-i"])
        .arg(path)
        .args(["-f", "s16le", "-"])
        .output()
        .unwrap();
    assert!(reference.status.success());
    // FFmpeg strips the final half-window from the all-silent stereo loop.
    let tail = if path.ends_with("silence.ogg") {
        128 * width
    } else {
        0
    };
    assert_eq!(reference.stdout.len() + tail, pcm.len());
    assert!(pcm[reference.stdout.len()..].iter().all(|&s| s == 0));
    let signal = |s: &[u8]| i16::from_le_bytes([s[0], s[1]]);
    let peak = pcm
        .chunks_exact(2)
        .zip(reference.stdout.chunks_exact(2))
        .map(|(a, b)| signal(a).abs_diff(signal(b)))
        .max()
        .unwrap();
    assert!(peak <= 3, "PCM mismatch by {peak} on {}", path.display());
    pcm.len()
}

#[test]
#[ignore = "requires a local Overgrowth install via LICH_TEST_GAME and FFmpeg"]
fn installed_music_and_effects_match_vorbis() {
    let root =
        std::path::PathBuf::from(std::env::var_os("LICH_TEST_GAME").expect("set LICH_TEST_GAME"))
            .join("Data");
    let mut n = 0;
    // Frame counts read independently with libvorbisfile.
    for (name, frames) in [
        ("Music/silence.ogg", 220500),
        ("Music/cats_loop/cats_defeat.ogg", 441588),
        ("Sounds/lugaru/hawk.ogg", 44700),
        ("Sounds/lugaru/consolesuccess.ogg", 63007),
        ("Sounds/lugaru/consolefail.ogg", 14512),
    ] {
        n += compare(&root.join(name), frames);
    }
    eprintln!("5 Ogg tracks, {n} PCM bytes, 5 rewinds and 20 seeks matched");
}
