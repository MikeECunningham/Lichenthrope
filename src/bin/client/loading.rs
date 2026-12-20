//! The importer never touches a running simulation. Only a complete,
//! validated roster whose lobby revision still matches can start a timeline.
use super::*;
use lichenthrope::lobby::Preset;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use std::thread::JoinHandle;

pub(super) struct Import {
    revision: Option<u64>,
    progress: Arc<AtomicUsize>,
    job: JoinHandle<Result<Snapshot, String>>,
}

pub(super) fn begin(
    c: &Client,
    p: &Preset,
    revision: Option<u64>,
) -> Result<Option<Import>, String> {
    if p.mode != Mode::Campaign || p.map.is_some() {
        return Ok(None);
    }
    if revision.is_none() && p.seats.iter().filter(|a| a.human).count() > 2 {
        return Err("Local play supports two human slots".into());
    }
    let (path, start, count) = if let Some(story) = p.story {
        (story.manifest()?, 0, 0)
    } else if let Some(selection) = &c.campaign {
        selection.clone()
    } else if let Some(path) = setup::stock_campaign() {
        (path.clone(), 0, 0)
    } else {
        return Ok(None);
    };
    let p = p.clone();
    let progress = Arc::new(AtomicUsize::new(0));
    let weak = Arc::downgrade(&progress);
    let job = std::thread::Builder::new()
        .name("campaign-loader".to_owned())
        .spawn(move || {
            p.campaign_reporting(&path, start, count, |done, total| {
                let Some(cell) = weak.upgrade() else {
                    return false;
                };
                cell.store(done * 100 / total.max(1), Ordering::Relaxed);
                true
            })
        })
        .map_err(|e| format!("Cannot start level import. {e}"))?;
    Ok(Some(Import {
        revision,
        progress,
        job,
    }))
}

pub(super) fn poll(c: &mut Client) -> Result<(), String> {
    let Some(task) = c.loading.take() else {
        return Ok(());
    };
    if !task.job.is_finished() {
        if let Some(epoch) = task.revision {
            network::loading_tick(c, epoch, None)?;
        }
        c.loading = Some(task);
        return Ok(());
    }
    let s = task.job.join().map_err(|_| "Campaign importer stopped")??;
    if let Some(epoch) = task.revision {
        network::loading_tick(c, epoch, Some(s))?;
    } else {
        c.play(s);
    }
    Ok(())
}
impl Import {
    pub(super) fn draw(&self, ink: &mut overlay::Ink) {
        use overlay::{BACK, DARK, FOG, WARM, WHITE, rect};
        let percent = self.progress.load(Ordering::Relaxed);
        ink.panel(rect(0., 0., 4096., 4096.), Color::srgba(0., 0., 0., 0.45));
        ink.panel(rect(344., 278., 592., 164.), BACK);
        ink.text(374., 301., 25., WHITE, "Loading campaign");
        ink.text(800., 305., 19., WARM, format!("{percent}%"));
        ink.panel(rect(374., 353., 532., 7.), DARK);
        ink.panel(rect(374., 353., 5.32 * percent as f32, 7.), WARM);
        ink.text(
            374.,
            385.,
            16.,
            FOG,
            "Preparing terrain and cast     /     Esc   Cancel",
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lichenthrope::lobby::Story;
    #[test]
    #[ignore = "Requires mounted campaign data"]
    fn installed_stories_and_background_import_use_the_selected_roster() {
        for story in [
            Story::Overgrowth,
            Story::Lugaru,
            Story::Drika,
            Story::Therium,
            Story::Training,
        ] {
            assert_eq!(story.cycle(false).cycle(true), story);
            assert!(story.manifest().unwrap().is_file());
        }
        let mut c = Client::launch(std::iter::empty()).unwrap();
        c.setup.select_mode(Mode::Campaign);
        c.setup.set_split(true);
        c.campaign = Some((Story::Overgrowth.manifest().unwrap(), 0, 1));
        c.loading = begin(&c, &c.setup.preset, None).unwrap();
        assert!(c.screen == Screen::Menu);
        let mut ink = overlay::Ink::default();
        c.loading.as_ref().unwrap().draw(&mut ink);
        assert!(ink.has("Loading campaign"));
        while c.loading.is_some() {
            poll(&mut c).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(c.screen == Screen::Play);
        assert_eq!(c.partner, Some(2));
        assert_eq!(c.state().arena.name, "White Flags");
        assert_eq!(c.state().tick, 0);
        let stopped = lichenthrope::campaign::load_reporting(
            &Story::Drika.manifest().unwrap(),
            7,
            0,
            0,
            |_, _| false,
        );
        assert!(stopped.unwrap_err().contains("cancelled"));
    }
}
