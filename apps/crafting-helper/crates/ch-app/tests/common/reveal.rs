//! The app over a fake screen whose reveal window (the Well of Souls) the
//! test opens, changes and closes, ticked by hand on a clock the test moves:
//! what the labels' tests share, with a guided craft on its reveal step
//! (`tests/reveal.rs`) and without one (`tests/reveal_without_craft.rs`).

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use ch_app::ch_engine::Target;
use ch_app::{
    App, ClientRect, CraftMode, GameWindow, GuideStatusView, OcrReadiness, ReadCounts, RevealView,
    ScreenBackend, TooltipRead, View, WatchFailure, WatchLineView,
};
use serde_json::Value;

use super::*;

pub const LIFE: (&str, u32) = ("prefix-to-maximum-life", 3);
pub const ARMOUR: (&str, u32) = ("prefix-to-armour", 2);
pub const FIRE: (&str, u32) = ("suffix-to-fire-resistance", 3);
pub const COLD: (&str, u32) = ("suffix-to-cold-resistance", 2);
pub const SLAM: &str = "rare-clean-then-slam";
/// With these blocked nothing takes a modifier off, so a missed exalt ends the
/// craft and the options differ in their chance to finish.
pub const NO_REMOVAL: [&str; 2] = ["orb-of-annulment", "chaos-orb"];

// What the window's rows say (constructed). On the belt that waits for a
// prefix, Armour its one missing target (T2 or better):
pub const ARMOUR_T2: &str = "+290 to Armour";
pub const ARMOUR_T3: &str = "+240 to Armour";
pub const CHARMS: &str = "14% chance for Charms you use to not consume Charges";
/// Fits both tiers of its modifier.
pub const FLASKS: &str = "12% chance for Flasks you use to not consume Charges";
/// A ring's: no belt's reveal offers it.
pub const REMNANTS: &str = "Remnants you create have 12% increased effect";
/// Nothing any modifier says.
pub const GARBLED: &str = "l2lo qv";
// On the belt that waits for a suffix, Cold Resistance missing. The first two
// keep an ordinary suffix out of the exalt that follows, the third nothing.
pub const STRENGTH_DEXTERITY: &str = "+12 to Strength and Dexterity";
pub const STRENGTH_INTELLIGENCE: &str = "+12 to Strength and Intelligence";
pub const IGNITE: &str = "25% reduced Ignite Duration on you";

/// The belt that waits for the reveal of a suffix.
pub fn suffix_belt() -> String {
    format!(
        "{}\n{{ Unrevealed Desecrated Suffix Modifier }}\n",
        reveal_belt("belt-2p1s").trim_end()
    )
}

/// [`Craft::prefix`]'s belt in a copy that names a second unrevealed modifier,
/// without its side: the reveal is the next step all the same, and what it can
/// offer is not known.
pub fn unclear_belt() -> String {
    let belt = reveal_belt("belt-unrevealed");
    let one = "{ Unrevealed Desecrated Prefix Modifier }\n";
    assert!(belt.contains(one));
    belt.replace(one, &format!("{one}{{ Unrevealed Desecrated Modifier }}\n"))
}

/// The fake screen as a backend with no reader for the reveal window: it has
/// the calls a backend must have, and the trait's own `read_reveal`.
pub struct NoReader(pub Box<dyn ScreenBackend>);

impl ScreenBackend for NoReader {
    fn game_window(&mut self) -> Result<GameWindow, WatchFailure> {
        self.0.game_window()
    }

    fn ocr_readiness(&mut self) -> Result<OcrReadiness, WatchFailure> {
        self.0.ocr_readiness()
    }

    fn read_tooltips(
        &mut self,
        handle: isize,
        client: ClientRect,
    ) -> Result<TooltipRead, WatchFailure> {
        self.0.read_tooltips(handle, client)
    }

    fn take_counts(&mut self) -> ReadCounts {
        self.0.take_counts()
    }
}

/// The app over a fake screen, mostly with a guided craft on its reveal step,
/// its watch ticked by hand.
pub struct Craft {
    pub tmp: tempfile::TempDir,
    pub shell: FakeShell,
    pub screen: FakeScreen,
    pub app: Arc<App>,
    pub ms: Arc<AtomicU64>,
}

impl Craft {
    pub fn on(item: &str, wanted: &[(&str, u32)], block: &[&str], saved: Option<Value>) -> Craft {
        Craft::over(FakeScreen::backend, item, wanted, block, saved)
    }

    /// [`Craft::on`] with the watch over what `backend` makes of the screen.
    pub fn over(
        backend: impl Fn(&FakeScreen) -> Box<dyn ScreenBackend>,
        item: &str,
        wanted: &[(&str, u32)],
        block: &[&str],
        saved: Option<Value>,
    ) -> Craft {
        let c = Craft::none_over(backend, saved);
        guide(&c.app, item, wanted, block);
        c
    }

    /// The app started with `saved` as its settings and no craft, the game in
    /// front.
    pub fn none(saved: Option<Value>) -> Craft {
        Craft::none_over(FakeScreen::backend, saved)
    }

    /// [`Craft::none`] with the watch over what `backend` makes of the screen.
    pub fn none_over(
        backend: impl Fn(&FakeScreen) -> Box<dyn ScreenBackend>,
        saved: Option<Value>,
    ) -> Craft {
        let tmp = tempfile::tempdir().unwrap();
        if let Some(saved) = saved {
            save_settings(tmp.path(), &saved);
        }
        let shell = FakeShell::default();
        let screen = FakeScreen::in_front();
        screen.sees(&shell);
        let (app, ms) = start_watching_over(tmp.path(), &shell, backend(&screen));
        Craft {
            tmp,
            shell,
            screen,
            app,
            ms,
        }
    }

    /// The belt that waits for a prefix, Armour its one missing target; the
    /// step uses Omen of Abyssal Echoes.
    pub fn prefix() -> Craft {
        Craft::on(
            &reveal_belt("belt-unrevealed"),
            &[LIFE, ARMOUR, FIRE],
            &[],
            None,
        )
    }

    /// [`Craft::prefix`] over a backend with no reader for the window.
    pub fn without_a_reader() -> Craft {
        Craft::over(
            |screen| Box::new(NoReader(screen.backend())),
            &reveal_belt("belt-unrevealed"),
            &[LIFE, ARMOUR, FIRE],
            &[],
            None,
        )
    }

    /// The belt that waits for a suffix, Cold Resistance missing, with nothing
    /// to take a missed modifier off.
    pub fn suffix(block: &[&str]) -> Craft {
        Craft::on(&suffix_belt(), &[LIFE, FIRE, COLD], block, None)
    }

    /// Half a second later: one look of the watch.
    pub fn tick(&self) {
        self.ms.fetch_add(500, Ordering::SeqCst);
        self.app.tick_watch();
    }

    pub fn ticks(&self, n: usize) {
        for _ in 0..n {
            self.tick();
        }
    }

    /// The window shows `options` from now on.
    pub fn open(&self, options: &[&str]) {
        self.screen.open(Some(FakeReveal::of(options)));
    }

    /// Opens the window with `options` and reads them twice alike.
    pub fn offer(&self, options: &[&str]) {
        self.open(options);
        self.ticks(2);
    }

    /// `n` looks, the window showing `sets` in turn, one for each look.
    pub fn take_turns(&self, n: usize, sets: &[&[&str]]) {
        for set in sets.iter().cycle().take(n) {
            self.open(set);
            self.tick();
        }
    }

    pub fn view(&self) -> View {
        self.app.get_view()
    }

    /// The badges the view carries, which the last view sent to the windows
    /// carries too, and whose window is shown while there are any.
    pub fn badges(&self) -> Option<RevealView> {
        let reveal = self.view().reveal;
        assert_eq!(self.shell.last_view().reveal, reveal, "the last view sent");
        assert_eq!(
            self.shell.rec().reveal.last() == Some(&true),
            reveal.is_some(),
            "the window is shown while there are badges"
        );
        reveal
    }

    /// Each badge's words, its lines joined by ` | `.
    pub fn words(&self) -> Vec<String> {
        let reveal = self.badges().expect("badges");
        let words = |b: &ch_app::RevealBadgeView| {
            let parts = [b.tag.as_deref(), Some(b.tier.as_str()), b.fact.as_deref()];
            parts.into_iter().flatten().collect::<Vec<_>>().join(" | ")
        };
        reveal.badges.iter().map(words).collect()
    }

    /// The watch line, the same in the guiding card and on the overlay.
    pub fn line(&self) -> WatchLineView {
        let view = self.view();
        let line = view.craft.guiding.as_ref().and_then(|g| g.watch.clone());
        let on_overlay = view.overlay.guide.and_then(|g| g.watch);
        assert_eq!(on_overlay, line);
        line.expect("a watch line")
    }

    pub fn says(&self, text: &str) {
        assert_eq!(self.line(), quiet(text));
    }

    pub fn warns(&self, text: &str) {
        assert_eq!(
            self.line(),
            WatchLineView {
                text: text.to_string(),
                warning: true
            }
        );
    }

    /// The `reveal: …` lines so far.
    pub fn log(&self) -> Vec<String> {
        diag_lines(self.tmp.path())
            .into_iter()
            .filter(|l| l.contains("reveal"))
            .collect()
    }

    /// What each `watch: minute: ...` line so far says after its busy time.
    pub fn minutes(&self) -> Vec<String> {
        let log = diag_lines(self.tmp.path());
        let minutes = log.iter().filter(|l| l.starts_with("watch: minute: "));
        minutes
            .map(|l| l.split_once(" ms").expect("a busy time").1.to_string())
            .collect()
    }

    /// One look more, a minute later, which ends the minute; what its line
    /// says of the looks.
    pub fn end_minute(&self) -> String {
        let before = self.minutes().len();
        self.ms.fetch_add(60_000, Ordering::SeqCst);
        self.app.tick_watch();
        let mut minutes = self.minutes();
        assert_eq!(minutes.len(), before + 1);
        minutes.remove(before)
    }
}

impl Drop for Craft {
    fn drop(&mut self) {
        self.app.shutdown();
    }
}

pub fn quiet(text: &str) -> WatchLineView {
    WatchLineView {
        text: text.to_string(),
        warning: false,
    }
}

/// Guides `item` with `wanted` (id and floor) on [`SLAM`].
pub fn guide(app: &App, item: &str, wanted: &[(&str, u32)], block: &[&str]) {
    guide_on(SLAM, app, item, wanted, block);
}

pub fn guide_on(route: &str, app: &App, item: &str, wanted: &[(&str, u32)], block: &[&str]) {
    app.grab_text(Some(item));
    let targets: Vec<Target> = wanted
        .iter()
        .map(|(id, floor)| Target::new(*id, Some(*floor)))
        .collect();
    app.set_targets(&targets);
    app.choose_route(route);
    let block: Vec<String> = block.iter().map(|b| b.to_string()).collect();
    app.set_craft_blocked(&block);
    let view = app.accept_craft();
    assert_eq!(view.craft.mode, CraftMode::Guiding, "{:?}", view.status);
}

pub fn status(view: &View) -> GuideStatusView {
    view.craft.guiding.as_ref().expect("guiding").status
}

/// What the watch line says with no tooltip and no reveal window seen.
pub const WATCHING: &str = "Watching: after the step, hover the item in the game.";
/// What it says in its place while the reveal window is not looked for.
pub const NO_LABELS: &str =
    "No labels for these options: after the step, hover the item in the game.";
/// What it says while the window's options are not read twice alike yet.
pub const READING: &str = "Reading the options: keep the window open.";

/// A look held in flight, on a thread of its own.
pub fn look_in_flight(c: &Craft) -> std::thread::JoinHandle<()> {
    c.ms.fetch_add(500, Ordering::SeqCst);
    c.screen.hold_read(true);
    let ticker = {
        let app = Arc::clone(&c.app);
        std::thread::spawn(move || app.tick_watch())
    };
    wait_until("a look in flight", || c.screen.rec().in_read);
    ticker
}
