//! Exercise the loader through the ABI used by the music streamer.
//! Compare against independent FFmpeg reads of local Steam content.
//! No sound device, game session, or copied asset is required.
use lichenthrope_storage::OsStrExt;
use std::{ffi::CString, path::Path};

type Raw = *mut u8;
#[repr(C)]
struct GamePath {
    module: i32,
    request: [u8; 2048],
    resolved: [u8; 2048],
    flags: u32,
    valid: u8,
}

unsafe extern "C" {
    #[link_name = "_ZN9oggLoaderC1E4Path"]
    fn create(p: Raw, path: GamePath);
    #[link_name = "_ZN9oggLoaderD1Ev"]
    fn destroy(p: Raw);
    #[link_name = "_ZN9oggLoader19stream_buffer_int16EPci"]
    fn read(p: Raw, data: Raw, len: i32) -> i32;
    #[link_name = "_ZN9oggLoader16get_sample_countEv"]
    fn count(p: Raw) -> u64;
    #[link_name = "_ZN9oggLoader12get_channelsEv"]
    fn channels(p: Raw) -> u64;
    #[link_name = "_ZN9oggLoader15get_sample_rateEv"]
    fn rate(p: Raw) -> i32;
    #[link_name = "_ZN9oggLoader11get_pcm_posEv"]
    fn tell(p: Raw) -> i64;
    #[link_name = "_ZN9oggLoader11set_pcm_posEl"]
    fn seek(p: Raw, pos: i64);
    #[link_name = "_ZN9oggLoader9is_at_endEv"]
    fn ended(p: Raw) -> bool;
    #[link_name = "_ZN9oggLoader6rewindEv"]
    fn rewind_stream(p: Raw) -> i32;

}

struct Player(Raw);
impl Drop for Player {
    fn drop(&mut self) {
        unsafe { destroy(self.0) }
    }
}
impl Player {
    fn block(&self, len: usize) -> Vec<u8> {
        let mut out = [0x5a; 8208];
        let n = unsafe { read(self.0, out.as_mut_ptr(), len as i32) };
        assert!((0..=len as i32).contains(&n));
        assert_eq!(unsafe { ended(self.0) }, n == 0);
        assert!(
            out[n as usize..].iter().all(|&b| b == 0x5a),
            "write crossed the PCM extent"
        );
        out[..n as usize].to_vec()
    }
}

fn compare(path: &Path, frames: i64) -> usize {
    let file = CString::new(path.as_os_str().as_bytes()).unwrap();
    let mut game = GamePath {
        module: -1,
        request: [0; 2048],
        resolved: [0; 2048],
        flags: 8,
        valid: 1,
    };
    let name = file.as_bytes_with_nul();
    game.request[..name.len()].copy_from_slice(name);
    game.resolved[..name.len()].copy_from_slice(name);

    let mut loader = [0_u64; 128];
    let l = loader.as_mut_ptr().cast();
    unsafe {
        create(l, game);
    }
    let player = Player(l);
    assert_eq!(unsafe { count(l) }, frames as u64);
    let width = unsafe { channels(l) } as usize * 2;
    assert!(width > 0 && unsafe { rate(l) } > 0);
    let mut pcm = vec![];
    for len in [2048, 4096, 192, 8192].into_iter().cycle() {
        let block = player.block(len);
        if block.is_empty() {
            break;
        }
        pcm.extend_from_slice(&block);
        assert_eq!(unsafe { tell(l) }, (pcm.len() / width) as i64);
    }
    assert_eq!(pcm.len(), frames as usize * width);
    assert_eq!(unsafe { rewind_stream(l) }, 0);
    assert!(!unsafe { ended(l) });
    assert_eq!(player.block(1024), pcm[..1024]);
    for target in [frames / 2, frames - 8, 0, frames / 7] {
        unsafe { seek(l, target) };
        assert_eq!(unsafe { tell(l) }, target);
        let start = target as usize * width;
        assert_eq!(
            player.block(4096),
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
