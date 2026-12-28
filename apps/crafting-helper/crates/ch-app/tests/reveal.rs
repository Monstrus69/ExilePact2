//! The labels on the game's reveal window (the Well of Souls) while a guided
//! craft is on its reveal step, through `App` with a recording fake shell and
//! a fake screen whose reveal window the test opens, changes and closes, the
//! watch ticked by hand on a clock the test moves. The belts are `ch-engine`'s
//! constructed ones, and so are the options' texts: the places, sizes and
//! timing of the game's own window are not established here. Two tests of
//! where the labels go take places measured on the owner's screenshots, as
//! plain numbers ([`measured_wide`]), and say which are scaled from those.
//!
//! The two `_baseline` tests pin what the app does without the feature: the
//! window is never looked for outside a guided craft's reveal step, nor with
//! *Label the reveal options* off.

mod common;

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ch_app::ch_engine::{GuideError, Target};
use ch_app::{
    place_badges, App, BadgeAsk, ClientRect, CraftMode, GameWindow, GuideStatusView, OcrReadiness,
    OptionPlace, OverlayPosition, ReadCounts, RevealAsk, RevealBadgeKind, RevealLayout, RevealLook,
    RevealPanel, RevealPlace, RevealRect, RevealView, ScreenBackend, TooltipRead, View,
    WatchFailure, WatchLineView, WATCH_STOP_DEADLINE,
};
use common::*;
use serde_json::{json, Value};

const LIFE: (&str, u32) = ("prefix-to-maximum-life", 3);
const ARMOUR: (&str, u32) = ("prefix-to-armour", 2);
const FIRE: (&str, u32) = ("suffix-to-fire-resistance", 3);
const COLD: (&str, u32) = ("suffix-to-cold-resistance", 2);
const SLAM: &str = "rare-clean-then-slam";
/// With these blocked nothing takes a modifier off, so a missed exalt ends the
/// craft and the options differ in their chance to finish.
const NO_REMOVAL: [&str; 2] = ["orb-of-annulment", "chaos-orb"];

// What the window's rows say (constructed). On the belt that waits for a
// prefix, Armour its one missing target (T2 or better):
const ARMOUR_T2: &str = "+290 to Armour";
const ARMOUR_T3: &str = "+240 to Armour";
const CHARMS: &str = "14% chance for Charms you use to not consume Charges";
/// Fits both tiers of its modifier.
const FLASKS: &str = "12% chance for Flasks you use to not consume Charges";
/// A ring's: no belt's reveal offers it.
const REMNANTS: &str = "Remnants you create have 12% increased effect";
/// Nothing any modifier says.
const GARBLED: &str = "l2lo qv";
// On the belt that waits for a suffix, Cold Resistance missing. The first two
// keep an ordinary suffix out of the exalt that follows, the third nothing.
const STRENGTH_DEXTERITY: &str = "+12 to Strength and Dexterity";
const STRENGTH_INTELLIGENCE: &str = "+12 to Strength and Intelligence";
const IGNITE: &str = "25% reduced Ignite Duration on you";

/// The belt that waits for the reveal of a suffix.
fn suffix_belt() -> String {
    format!(
        "{}\n{{ Unrevealed Desecrated Suffix Modifier }}\n",
        reveal_belt("belt-2p1s").trim_end()
    )
}

/// [`Craft::prefix`]'s belt in a copy that names a second unrevealed modifier,
/// without its side: the reveal is the next step all the same, and what it can
/// offer is not known.
fn unclear_belt() -> String {
    let belt = reveal_belt("belt-unrevealed");
    let one = "{ Unrevealed Desecrated Prefix Modifier }\n";
    assert!(belt.contains(one));
    belt.replace(one, &format!("{one}{{ Unrevealed Desecrated Modifier }}\n"))
}

/// The fake screen as a backend with no reader for the reveal window: it has
/// the calls a backend must have, and the trait's own `read_reveal`.
struct NoReader(Box<dyn ScreenBackend>);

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

/// A guided craft on its reveal step, its watch ticked by hand.
struct Craft {
    tmp: tempfile::TempDir,
    shell: FakeShell,
    screen: FakeScreen,
    app: Arc<App>,
    ms: Arc<AtomicU64>,
}

impl Craft {
    fn on(item: &str, wanted: &[(&str, u32)], block: &[&str], saved: Option<Value>) -> Craft {
        Craft::over(FakeScreen::backend, item, wanted, block, saved)
    }

    /// [`Craft::on`] with the watch over what `backend` makes of the screen.
    fn over(
        backend: impl Fn(&FakeScreen) -> Box<dyn ScreenBackend>,
        item: &str,
        wanted: &[(&str, u32)],
        block: &[&str],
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
        guide(&app, item, wanted, block);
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
    fn prefix() -> Craft {
        Craft::on(
            &reveal_belt("belt-unrevealed"),
            &[LIFE, ARMOUR, FIRE],
            &[],
            None,
        )
    }

    /// [`Craft::prefix`] over a backend with no reader for the window.
    fn without_a_reader() -> Craft {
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
    fn suffix(block: &[&str]) -> Craft {
        Craft::on(&suffix_belt(), &[LIFE, FIRE, COLD], block, None)
    }

    /// Half a second later: one look of the watch.
    fn tick(&self) {
        self.ms.fetch_add(500, Ordering::SeqCst);
        self.app.tick_watch();
    }

    fn ticks(&self, n: usize) {
        for _ in 0..n {
            self.tick();
        }
    }

    /// The window shows `options` from now on.
    fn open(&self, options: &[&str]) {
        self.screen.open(Some(FakeReveal::of(options)));
    }

    /// Opens the window with `options` and reads them twice alike.
    fn offer(&self, options: &[&str]) {
        self.open(options);
        self.ticks(2);
    }

    /// `n` looks, the window showing `sets` in turn, one for each look.
    fn take_turns(&self, n: usize, sets: &[&[&str]]) {
        for set in sets.iter().cycle().take(n) {
            self.open(set);
            self.tick();
        }
    }

    fn view(&self) -> View {
        self.app.get_view()
    }

    /// The badges the view carries, which the last view sent to the windows
    /// carries too, and whose window is shown while there are any.
    fn badges(&self) -> Option<RevealView> {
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
    fn words(&self) -> Vec<String> {
        let reveal = self.badges().expect("badges");
        let words = |b: &ch_app::RevealBadgeView| {
            let parts = [b.tag.as_deref(), Some(b.tier.as_str()), b.fact.as_deref()];
            parts.into_iter().flatten().collect::<Vec<_>>().join(" | ")
        };
        reveal.badges.iter().map(words).collect()
    }

    /// The watch line, the same in the guiding card and on the overlay.
    fn line(&self) -> WatchLineView {
        let view = self.view();
        let line = view.craft.guiding.as_ref().and_then(|g| g.watch.clone());
        let on_overlay = view.overlay.guide.and_then(|g| g.watch);
        assert_eq!(on_overlay, line);
        line.expect("a watch line")
    }

    fn says(&self, text: &str) {
        assert_eq!(self.line(), quiet(text));
    }

    fn warns(&self, text: &str) {
        assert_eq!(
            self.line(),
            WatchLineView {
                text: text.to_string(),
                warning: true
            }
        );
    }

    /// The `reveal: …` lines so far.
    fn log(&self) -> Vec<String> {
        diag_lines(self.tmp.path())
            .into_iter()
            .filter(|l| l.contains("reveal"))
            .collect()
    }

    /// What each `watch: minute: ...` line so far says after its busy time.
    fn minutes(&self) -> Vec<String> {
        let log = diag_lines(self.tmp.path());
        let minutes = log.iter().filter(|l| l.starts_with("watch: minute: "));
        minutes
            .map(|l| l.split_once(" ms").expect("a busy time").1.to_string())
            .collect()
    }

    /// One look more, a minute later, which ends the minute; what its line
    /// says of the looks.
    fn end_minute(&self) -> String {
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

fn quiet(text: &str) -> WatchLineView {
    WatchLineView {
        text: text.to_string(),
        warning: false,
    }
}

/// Guides `item` with `wanted` (id and floor) on [`SLAM`].
fn guide(app: &App, item: &str, wanted: &[(&str, u32)], block: &[&str]) {
    guide_on(SLAM, app, item, wanted, block);
}

fn guide_on(route: &str, app: &App, item: &str, wanted: &[(&str, u32)], block: &[&str]) {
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

fn status(view: &View) -> GuideStatusView {
    view.craft.guiding.as_ref().expect("guiding").status
}

/// What the watch line says with no tooltip and no reveal window seen.
const WATCHING: &str = "Watching: after the step, hover the item in the game.";
/// What it says in its place while the reveal window is not looked for.
const NO_LABELS: &str = "No labels for these options: after the step, hover the item in the game.";
/// What it says while the window's options are not read twice alike yet.
const READING: &str = "Reading the options: keep the window open.";

// -- the baseline ------------------------------------------------------------

/// Baseline (1.0.7): outside a guided craft's reveal step the app reads the
/// tooltips and never looks for the reveal window, though the switch is on
/// and the window is open.
#[test]
fn no_reveal_read_outside_a_reveal_step_baseline() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    screen.open(Some(FakeReveal::of(&[CHARMS, ARMOUR_T2])));
    let (app, _ms) = start_watching(tmp.path(), &shell, &screen);
    let quiet_so_far = |what: &str, reads: usize| {
        assert_eq!(screen.looks(), [], "{what}");
        assert_eq!(screen.reads(), reads, "{what}");
        assert_eq!(app.get_view().reveal, None, "{what}");
        // Not even considered: the log does not know of the window.
        let log = diag_lines(tmp.path());
        assert!(!log.iter().any(|l| l.contains("reveal")), "{what}: {log:?}");
    };

    // No craft, then a base planned and an item planned: nothing is read.
    app.tick_watch();
    app.grab_text(Some(&reveal_belt("belt-unrevealed")));
    app.tick_watch();
    quiet_so_far("planning the belt that waits for its reveal", 0);

    // Guided, at a step that is no reveal: the tooltip read alone.
    app.grab_text(Some(&ring("01-start")));
    app.set_targets(&ring_targets());
    app.choose_route(WHITTLE);
    app.accept_craft();
    for _ in 0..3 {
        app.tick_watch();
    }
    quiet_so_far("guiding the ring", 3);
    let watch = |view: View| view.craft.guiding.unwrap().watch;
    assert_eq!(watch(app.get_view()), Some(quiet(WATCHING)));

    // The control: at the reveal step the same screen is looked at.
    app.end_craft();
    guide(
        &app,
        &reveal_belt("belt-unrevealed"),
        &[LIFE, ARMOUR, FIRE],
        &[],
    );
    app.tick_watch();
    assert_eq!((screen.looks().len(), screen.reads()), (1, 3));

    // Once the item is revealed the craft is done: nothing is read.
    let view = app.grab_text(Some(&reveal_belt("belt-revealed-armour")));
    assert_eq!(status(&view), GuideStatusView::Done);
    app.tick_watch();
    assert_eq!((screen.looks().len(), screen.reads()), (1, 3));
    app.shutdown();
    let rec = shell.rec();
    assert!(rec.reveal.is_empty() && rec.reveal_placed.is_empty());
}

/// Baseline (1.0.7): with *Label the reveal options* off, a reveal step is
/// watched as every other step is, and the views, the log and the shell know
/// nothing of the window. A hover before the reveal shows the item unchanged,
/// as at every other step; until 1.0.8 its unrevealed modifier made it
/// unreadable.
#[test]
fn reveal_overlay_off_reads_as_before_baseline() {
    let off = Some(json!({ "schema": 1, "reveal_overlay": false }));
    let wanted = [LIFE, ARMOUR, FIRE];
    let c = Craft::on(&reveal_belt("belt-unrevealed"), &wanted, &[], off);
    c.open(&[CHARMS, ARMOUR_T2]);
    c.screen.show(tooltip_of(&reveal_belt("belt-unrevealed")));
    c.ticks(4);
    assert_eq!((c.screen.looks().len(), c.screen.reads()), (0, 4));
    c.says("Watching: the item has not changed yet.");
    let sent = serde_json::to_value(c.view()).unwrap();
    assert!(sent.get("reveal").is_none(), "absent, not null");
    assert_eq!(c.log(), Vec::<String>::new());
    let rec = c.shell.rec();
    assert!(rec.reveal.is_empty() && rec.reveal_placed.is_empty());
    drop(rec);

    // Turned on, the window is looked for; turned off again, no longer.
    c.app
        .update_settings(&json!({ "reveal_overlay": true }))
        .unwrap();
    c.ticks(2);
    assert_eq!((c.screen.looks().len(), c.screen.reads()), (2, 4));
    assert!(c.badges().is_some());
    c.app
        .update_settings(&json!({ "reveal_overlay": false }))
        .unwrap();
    assert_eq!(c.badges(), None);
    c.ticks(2);
    assert_eq!((c.screen.looks().len(), c.screen.reads()), (2, 6));
    let log = c.log();
    assert_eq!(log.first().unwrap(), "reveal overlay: on");
    assert_eq!(
        &log[log.len() - 2..],
        ["reveal overlay: off", "reveal: badges hidden (off)"]
    );
}

// -- reading -----------------------------------------------------------------

/// The look for the window and the tooltip read share one copy: with no
/// window there the tooltips come from the look, and say what they say with
/// the switch off; with the window there no tooltip is judged.
#[test]
fn one_copy_serves_both_reads() {
    let off = Some(json!({ "schema": 1, "reveal_overlay": false }));
    let wanted = [LIFE, ARMOUR, FIRE];
    let item = reveal_belt("belt-unrevealed");
    let (on, off) = (Craft::prefix(), Craft::on(&item, &wanted, &[], off));
    let tooltips = [
        TooltipRead::NoTooltip,
        tooltip_of(&item),
        tooltip_of(&ring("01-start")),
        tooltip_of(&reveal_belt("belt-revealed-armour")),
        TooltipRead::Covered,
        TooltipRead::Black,
    ];
    for tooltip in &tooltips {
        for c in [&on, &off] {
            c.screen.show(tooltip.clone());
            c.tick();
        }
        assert_eq!(on.line(), off.line(), "{tooltip:?}");
    }
    let n = tooltips.len();
    assert_eq!((on.screen.looks().len(), on.screen.reads()), (n, 0));
    assert_eq!((off.screen.looks().len(), off.screen.reads()), (0, n));
    assert_eq!(on.screen.rec().reveal_areas[0], (0x1234, CLIENT));

    // With the window there its frame is no hover.
    let tooltip_lines = |c: &Craft| {
        let log = diag_lines(c.tmp.path());
        log.iter().filter(|l| l.contains("tooltip")).count()
    };
    let before = tooltip_lines(&on);
    on.screen.show(tooltip_of(&ring("01-start")));
    on.offer(&[CHARMS, ARMOUR_T2]);
    assert_eq!(on.screen.reads(), 0);
    assert_eq!(tooltip_lines(&on), before);
    on.says("Take option 2: +# to Armour (T2 of 10), a target.");
}

/// A set counts when two reads at least `CONFIRM_AFTER` apart gave the same
/// options in the same order; from then on the text is read once a second.
#[test]
fn a_set_needs_two_alike_reads() {
    let c = Craft::prefix();
    c.tick();
    c.says(WATCHING);
    c.open(&[CHARMS, ARMOUR_T2]);
    c.tick();
    c.says(READING);
    assert_eq!(c.badges(), None);
    // The same options in another order are not the same set, however often.
    for k in 0..4 {
        c.open(if k % 2 == 0 {
            &[ARMOUR_T2, CHARMS]
        } else {
            &[CHARMS, ARMOUR_T2]
        });
        c.tick();
        c.says(READING);
        assert_eq!(c.badges(), None);
    }
    // Alike, but too soon after the first.
    c.ms.fetch_add(300, Ordering::SeqCst);
    c.app.tick_watch();
    c.says(READING);
    c.ms.fetch_add(100, Ordering::SeqCst);
    c.app.tick_watch();
    c.says("Take option 2: +# to Armour (T2 of 10), a target.");
    assert_eq!(c.words(), ["T1 of 1", "Best | T2 of 10 | target"]);

    let texts = |c: &Craft| -> Vec<bool> { c.screen.looks().iter().map(|a| a.text).collect() };
    assert!(texts(&c).iter().all(|t| *t), "read on every look so far");
    let so_far = texts(&c).len();
    c.ticks(6);
    assert_eq!(
        texts(&c)[so_far..],
        [false, true, false, true, false, true],
        "confirmed: once a second"
    );
    assert_eq!(c.shell.rec().reveal, [true], "shown once");
    let log = c.log();
    assert_eq!(
        log,
        [
            "reveal: looking",
            "reveal: window found",
            // Six reads by then, and the two orders among them.
            "reveal: not settled (options 1, 2)",
            "reveal: options T1/1, T2/10",
            "reveal: pick option 2 (target)",
            "reveal: badges shown"
        ]
    );
}

/// The badges stand by the options wherever the window is, in the scale of
/// the display, and a copy that holds them reads as the same offer: beside the
/// panel, and in the rows, where a panel that was not measured puts them.
#[test]
fn badges_follow_the_options() {
    badges_follow(RevealPlace::PanelRight);
    badges_follow(RevealPlace::RowRight);
}

fn badges_follow(place: RevealPlace) {
    let c = Craft::prefix();
    let beside = place == RevealPlace::PanelRight;
    let mut window = FakeReveal::of(&[CHARMS, ARMOUR_T2]);
    window.panel_measured = beside;
    // Room in the rows for the badges at 150 percent too.
    window.row = (720, 110);
    c.screen.open(Some(window.clone()));
    c.ticks(2);
    let first = c.badges().unwrap();
    assert_eq!((first.place, first.scale_percent), (place, 100));
    // 8 px past the end of the rows, the notch reaching 6 back towards
    // them, or in them, 4 px from their end; each on its row's middle.
    let (left, right) = if beside { (2, 100) } else { (-96, -4) };
    let on_screen = c.shell.badges_on_screen();
    for (k, b) in on_screen.iter().enumerate() {
        let row = window.row_rect(k);
        assert_eq!((b.left, b.right), (row.right + left, row.right + right));
        assert_eq!(b.top + b.bottom, row.top + row.bottom);
    }

    // The next looks are told where the badges are.
    c.ticks(8);
    let looks = c.screen.looks();
    assert_eq!(looks.last().unwrap().badges, on_screen);
    assert_eq!(c.shell.rec().reveal, [true], "the same offer all along");
    assert_eq!(c.badges(), Some(first.clone()));
    // The control: a look that is not told of them reads those in the rows as
    // text.
    let ask = RevealAsk {
        badges: Vec::new(),
        text: true,
    };
    let look = c.screen.backend().read_reveal(0x1234, CLIENT, &ask);
    let Ok(RevealLook::Options(polluted)) = look else {
        panic!("{look:?}");
    };
    let last = polluted.set.options[1].lines.last().unwrap();
    assert_eq!(last.text, if beside { ARMOUR_T2 } else { "T2 of 8" });

    // The window moves: the badges go with it, the words as they were.
    let mut moved = window.clone();
    moved.at = (700, 300);
    c.screen.open(Some(moved.clone()));
    c.ticks(2);
    assert_eq!(
        c.badges(),
        Some(first.clone()),
        "the window's own size and words"
    );
    let now = c.shell.badges_on_screen();
    assert_eq!(
        (
            now[0].left - on_screen[0].left,
            now[0].top - on_screen[0].top
        ),
        (-300, -120)
    );
    assert_eq!(c.shell.rec().reveal, [true]);

    // The game's window moves on the screen: the badges with it, at once.
    let shifted = ClientRect {
        left: CLIENT.left + 50,
        right: CLIENT.right + 50,
        ..CLIENT
    };
    c.screen.set(in_front(shifted));
    c.tick();
    assert_eq!(c.shell.badges_on_screen()[0].left, now[0].left + 50);
    // The looks take the badges in the client's pixels.
    c.tick();
    assert_eq!(c.screen.looks().last().unwrap().badges, now);

    // Another size of client: everything measured is measured again.
    let smaller = ClientRect {
        right: 1920,
        bottom: 1080,
        ..CLIENT
    };
    c.screen.set(in_front(smaller));
    c.tick();
    assert_eq!(c.badges(), None);
    c.says(READING);
    c.tick();
    assert!(c.badges().is_some());

    // At 150 percent the boxes are one and a half times as large.
    c.shell.rec().reveal_scale = Some(Ok(1.5));
    c.tick();
    let large = c.badges().unwrap();
    assert_eq!((large.place, large.scale_percent), (place, 150));
    let sizes = |r: &RevealView| -> Vec<(u32, u32)> {
        r.badges.iter().map(|b| (b.width, b.height)).collect()
    };
    assert_eq!(sizes(&first), [(92, 28), (92, 64)]);
    assert_eq!(sizes(&large), [(138, 42), (138, 96)]);
}

// -- looking or not ----------------------------------------------------------

/// A backend that cannot read the reveal window never finds one: the log says
/// that, not that the app is looking, the line promises no labels, and the
/// tooltips are read as at any other step.
#[test]
fn a_backend_with_no_reader_is_not_looking() {
    let c = Craft::without_a_reader();
    c.open(&[CHARMS, ARMOUR_T2]);
    c.says(WATCHING);
    // A look that failed says nothing of a reader.
    let failed = WatchFailure {
        call: "copy".to_string(),
        error: "os error 5".to_string(),
    };
    c.screen.rec().tooltip = Err(failed.clone());
    c.ticks(2);
    assert_eq!(c.log(), Vec::<String>::new());
    c.warns("Can't read the screen (copy failed): grab the item after each step.");
    c.screen.show(TooltipRead::NoTooltip);
    c.ticks(4);
    assert_eq!(c.log(), ["reveal: not looking (no reader)"], "said once");
    c.says(NO_LABELS);
    assert_eq!((c.screen.looks().len(), c.screen.reads()), (0, 6));
    assert_eq!(c.badges(), None);

    // What a tooltip says is what it says with the switch off.
    let item = reveal_belt("belt-unrevealed");
    let saved = Some(json!({ "schema": 1, "reveal_overlay": false }));
    let off = Craft::on(&item, &[LIFE, ARMOUR, FIRE], &[], saved);
    for tooltip in [
        tooltip_of(&item),
        tooltip_of(&ring("01-start")),
        tooltip_of(&reveal_belt("belt-revealed-armour")),
        TooltipRead::Covered,
    ] {
        for c in [&c, &off] {
            c.screen.show(tooltip.clone());
            c.tick();
        }
        assert_eq!(c.line(), off.line(), "{tooltip:?}");
        assert_ne!(c.line(), quiet(NO_LABELS), "{tooltip:?}");
    }

    // The control: a backend with a reader, whose first look fails too.
    let c = Craft::prefix();
    c.screen.rec().reveal_fails = Some(failed);
    c.ticks(2);
    assert_eq!(c.screen.looks().len(), 2);
    assert_eq!(c.log(), Vec::<String>::new());
    c.screen.rec().reveal_fails = None;
    c.ticks(2);
    assert_eq!(c.log(), ["reveal: looking"]);
    c.says(WATCHING);
}

/// Looking and not looking are told apart in the log each time it changes,
/// with the reason, and the line says when no labels will come.
#[test]
fn looking_and_not_looking_are_each_said() {
    const LOOKING: &str = "reveal: looking";
    const NO_READER: &str = "reveal: not looking (no reader)";
    const NOT_SAID: &str = "reveal: not looking (the item does not say what it can reveal)";
    let turn = |c: &Craft, on: bool| {
        c.app
            .update_settings(&json!({ "reveal_overlay": on }))
            .unwrap();
    };

    // A reader that goes and comes back while the step stays the reveal.
    let c = Craft::prefix();
    let belt = reveal_belt("belt-unrevealed");
    let mut said = Vec::new();
    for (reader, log, line) in [
        (true, LOOKING, WATCHING),
        (false, NO_READER, NO_LABELS),
        (true, LOOKING, WATCHING),
    ] {
        c.screen.rec().no_reader = !reader;
        c.ticks(2);
        said.push(log);
        assert_eq!(c.log(), said);
        c.says(line);
        // A grab that changes nothing starts the looks over: not said again.
        c.app.grab_text(Some(&belt));
        c.ticks(2);
        assert_eq!(c.log(), said);
        c.says(line);
    }

    // What the item's text does not say no reader can look for.
    let c = Craft::on(&unclear_belt(), &[LIFE, ARMOUR, FIRE], &[], None);
    c.offer(&[CHARMS, ARMOUR_T2]);
    c.says(NO_LABELS);
    assert_eq!(c.badges(), None);
    assert_eq!((c.screen.looks().len(), c.screen.reads()), (0, 2));
    assert_eq!(c.log(), [NOT_SAID]);

    // No longer wanted, the line is what it is without the feature; wanted
    // again, it is said again.
    turn(&c, false);
    c.says(WATCHING);
    c.tick();
    c.says(WATCHING);
    turn(&c, true);
    c.ticks(2);
    c.says(NO_LABELS);
    assert_eq!(
        c.log(),
        [
            NOT_SAID,
            "reveal overlay: off",
            "reveal overlay: on",
            NOT_SAID
        ]
    );

    // Every other state of the watch speaks in its own words.
    c.screen.show(TooltipRead::Covered);
    c.tick();
    c.warns("The overlay covers the item: move it in Settings, or grab the item.");
    c.screen.show(TooltipRead::NoTooltip);
    c.tick();
    c.says(NO_LABELS);
    c.screen.set(Ok(GameWindow::NotInFront));
    c.tick();
    c.says("Paused: the game is not in front.");

    // So does an item no hover can read, before one is tried.
    let marked = format!(
        "{}\n{{ Suffix Modifier \"\" (Tier: 1) }}\nBloodmarked by Rithva — Unscalable Value\n",
        belt.trim_end()
    );
    let c = Craft::on(&marked, &[LIFE, ARMOUR, FIRE], &[], None);
    c.screen.rec().no_reader = true;
    c.ticks(2);
    assert_eq!(c.log(), [NO_READER]);
    c.warns("Can't read the item (a Forgemark or Bloodmark): grab the item after each step.");
}

// -- the minute line ---------------------------------------------------------

/// The minute line tells a window that never opened, or was never found,
/// from no look at all.
#[test]
fn the_minute_line_tells_a_look_that_found_nothing() {
    let c = Craft::prefix();
    c.ticks(3);
    assert_eq!(c.minutes(), Vec::<String>::new());
    assert_eq!(
        c.end_minute(),
        ", 4 reveal looks, 0 found the window (no reason 4)"
    );

    // Found, however the look went on: the text read twice, only seen to be
    // there, and with an option under the guide overlay.
    c.open(&[CHARMS, ARMOUR_T2]);
    c.ticks(3);
    assert!(!c.screen.looks().last().unwrap().text);
    let mut covered = FakeReveal::of(&[CHARMS, ARMOUR_T2]);
    covered.covered = true;
    c.screen.open(Some(covered));
    c.tick();
    c.screen.open(None);
    c.tick();
    assert_eq!(
        c.end_minute(),
        ", 6 reveal looks, 4 found the window (no reason 2)"
    );
    c.open(&[CHARMS, ARMOUR_T2]);
    assert_eq!(c.end_minute(), ", 1 reveal looks, 1 found the window");

    // Wanted all along, and the game never in front: no look.
    c.screen.set(Ok(GameWindow::NotInFront));
    assert_eq!(c.end_minute(), ", 0 reveal looks, 0 found the window");

    // Turned off, that minute still tells of it; the next is as it was
    // without the feature.
    c.screen.set(in_front(CLIENT));
    c.tick();
    c.app
        .update_settings(&json!({ "reveal_overlay": false }))
        .unwrap();
    assert_eq!(c.end_minute(), ", 1 reveal looks, 1 found the window");
    assert_eq!(c.end_minute(), "");
    // Turned on in a minute that began without it, it tells of it too.
    c.tick();
    c.app
        .update_settings(&json!({ "reveal_overlay": true }))
        .unwrap();
    assert_eq!(c.end_minute(), ", 1 reveal looks, 1 found the window");
}

/// A look that found no window says how far the reader got, in its fixed
/// words; a black copy and a reader that gives no word are told apart.
#[test]
fn the_minute_line_says_why_a_window_was_not_found() {
    let c = Craft::prefix();
    let look = |tooltip: TooltipRead, miss: Option<&'static str>, n: usize| {
        c.screen.show(tooltip);
        c.screen.rec().reveal_miss = miss;
        c.ticks(n);
    };
    look(TooltipRead::NoTooltip, Some("stage two"), 1);
    look(TooltipRead::Black, None, 2);
    look(TooltipRead::NoTooltip, None, 1);
    look(TooltipRead::NoTooltip, Some("stage one"), 3);
    look(TooltipRead::NoTooltip, Some("stage two"), 1);
    c.open(&[CHARMS, ARMOUR_T2]);
    assert_eq!(
        c.end_minute(),
        ", 9 reveal looks, 1 found the window (black copy 2, no reason 1, stage one 3, stage two 2)"
    );
    // A minute's reasons are its own.
    c.screen.open(None);
    assert_eq!(
        c.end_minute(),
        ", 1 reveal looks, 0 found the window (stage two 1)"
    );
    // What the hover shows has no part in it.
    c.screen.show(tooltip_of(&reveal_belt("belt-unrevealed")));
    assert_eq!(
        c.end_minute(),
        ", 1 reveal looks, 0 found the window (stage two 1)"
    );
}

/// Only a look that a reader answered counts: not one with no reader, not a
/// failed call, and none where the item does not say what to look for.
#[test]
fn no_looks_are_counted_without_a_reader() {
    const NONE: &str = ", 0 reveal looks, 0 found the window";
    let c = Craft::without_a_reader();
    c.ticks(3);
    assert_eq!(c.end_minute(), NONE);

    let c = Craft::on(&unclear_belt(), &[LIFE, ARMOUR, FIRE], &[], None);
    c.ticks(3);
    assert_eq!(c.end_minute(), NONE);

    let c = Craft::prefix();
    c.screen.rec().reveal_fails = Some(WatchFailure {
        call: "copy".to_string(),
        error: "os error 5".to_string(),
    });
    c.ticks(3);
    assert_eq!(c.end_minute(), NONE);
    // The control: the same calls, answered.
    c.screen.rec().reveal_fails = None;
    c.ticks(3);
    assert_eq!(
        c.end_minute(),
        ", 4 reveal looks, 0 found the window (no reason 4)"
    );
}

/// A craft often ends with its reveal: the looks of a minute cut short are
/// said when guiding ends, once.
#[test]
fn looks_of_a_cut_short_minute_are_said() {
    let wait_for = |c: &Craft, n: usize| {
        wait_until("the minute line", || c.minutes().len() >= n);
        // Whatever the thread was sent before this tick, it has done.
        c.app.tick_watch();
        let minutes = c.minutes();
        assert_eq!(minutes.len(), n, "{minutes:?}");
        minutes
    };
    let belt = reveal_belt("belt-unrevealed");
    let again = |c: &Craft| guide(&c.app, &belt, &[LIFE, ARMOUR, FIRE], &[]);

    // The reveal taken and grabbed: the craft is done, and then ended.
    let c = Craft::prefix();
    c.tick();
    c.offer(&[CHARMS, ARMOUR_T2]);
    let view = c.app.grab_text(Some(&reveal_belt("belt-revealed-armour")));
    assert_eq!(status(&view), GuideStatusView::Done);
    c.tick();
    assert_eq!(c.minutes(), Vec::<String>::new());
    c.app.end_craft();
    let said = wait_for(&c, 1);
    assert_eq!(said, [", 3 reveal looks, 2 found the window (no reason 1)"]);

    // The next craft counts from nothing, and looks already said are not
    // said again.
    again(&c);
    c.tick();
    assert_eq!(c.end_minute(), ", 2 reveal looks, 2 found the window");
    c.app.end_craft();
    wait_for(&c, 2);

    // Nothing looked at, nothing to say: as without the feature.
    again(&c);
    c.screen.set(Ok(GameWindow::NotInFront));
    c.ticks(2);
    c.app.end_craft();
    again(&c);
    wait_for(&c, 2);

    // The look that ends the minute is in flight as the craft ends.
    c.screen.set(in_front(CLIENT));
    c.tick();
    c.ms.fetch_add(60_000, Ordering::SeqCst);
    let ticker = look_in_flight(&c);
    c.app.end_craft();
    c.screen.hold_read(false);
    ticker.join().unwrap();
    let said = wait_for(&c, 3);
    assert_eq!(said[2], ", 2 reveal looks, 2 found the window");
}

// -- found, and settled or not -----------------------------------------------

/// The log says that the window was found before its options are known, once
/// for each time it opens.
#[test]
fn a_found_window_is_said_before_it_is_settled() {
    let c = Craft::prefix();
    c.ticks(2);
    assert_eq!(c.log(), ["reveal: looking"]);
    c.open(&[CHARMS, ARMOUR_T2]);
    c.tick();
    c.says(READING);
    assert_eq!(c.log(), ["reveal: looking", "reveal: window found"]);
    // A grab that changes nothing reads it again: the same opening.
    c.app.grab_text(Some(&reveal_belt("belt-unrevealed")));
    c.ticks(2);
    let found = |c: &Craft| {
        let log = c.log();
        let count = |line: &str| log.iter().filter(|l| *l == line).count();
        (count("reveal: window found"), count("reveal: window gone"))
    };
    assert!(c.badges().is_some());
    assert_eq!(found(&c), (1, 0));
    c.screen.open(None);
    c.ticks(2);
    assert_eq!(found(&c), (1, 1));

    // Found with an option under the overlay, before any text is read.
    let mut covered = FakeReveal::of(&[CHARMS, ARMOUR_T2]);
    covered.covered = true;
    c.screen.open(Some(covered));
    c.ticks(2);
    assert_eq!(found(&c), (2, 1));
    c.offer(&[CHARMS, ARMOUR_T2]);
    assert_eq!(found(&c), (2, 1));
    c.screen.open(None);
    c.tick();
    assert_eq!(found(&c), (2, 2));
}

/// A row that OCR reads only now and then never gives two reads alike: after
/// six it is named as one the app cannot read, with no pick.
#[test]
fn a_flickering_row_is_settled_as_unread() {
    let c = Craft::prefix();
    let flicker: [&[&str]; 2] = [&[ARMOUR_T2, CHARMS], &[ARMOUR_T2, GARBLED]];
    c.take_turns(5, &flicker);
    c.says(READING);
    assert_eq!(c.badges(), None);
    assert_eq!(c.log(), ["reveal: looking", "reveal: window found"]);
    c.open(flicker[1]);
    c.tick();
    assert_eq!(c.words(), ["T2 of 10 | target", "Can't read this one"]);
    c.warns("Read option 2 yourself: the app can't, so no best is marked.");
    let log = [
        "reveal: looking",
        "reveal: window found",
        "reveal: not settled (option 2)",
        "reveal: options T2/10, unread",
        "reveal: no pick (option unread)",
        "reveal: badges shown",
    ];
    assert_eq!(c.log(), log);

    // Still flickering, one read of the text a second: as it is.
    for _ in 0..4 {
        for set in flicker {
            c.open(set);
            c.ticks(2);
        }
    }
    assert_eq!(c.log(), log);
    // Read twice alike after all, it joins the set, and the pick comes.
    c.open(flicker[0]);
    c.ticks(4);
    assert_eq!(c.words(), ["Best | T2 of 10 | target", "T1 of 1"]);
    assert_eq!(c.shell.rec().reveal, [true], "never hidden");
}

/// Rows read as different things may be a misread or a reroll: neither is a
/// set, however often, and the log says which rows differ, once.
#[test]
fn known_rows_that_differ_never_confirm() {
    let c = Craft::prefix();
    c.tick();
    for (other, line) in [
        (&[CHARMS, ARMOUR_T3][..], "reveal: not settled (option 2)"),
        (&[ARMOUR_T2, CHARMS], "reveal: not settled (options 1, 2)"),
        // The number of rows is no better known.
        (&[CHARMS], "reveal: not settled (option count)"),
        // No fit is known too: clear text of another item.
        (&[CHARMS, REMNANTS], "reveal: not settled (option 2)"),
    ] {
        let before = c.log().len();
        c.take_turns(20, &[&[CHARMS, ARMOUR_T2], other]);
        c.says(READING);
        assert_eq!(c.badges(), None);
        // Once for each time the window opens.
        assert_eq!(
            c.log()[before..],
            ["reveal: window found", line],
            "{other:?}"
        );
        c.screen.open(None);
        c.tick();
    }
    // The control: one of them for good.
    c.offer(&[CHARMS, ARMOUR_T2]);
    assert!(c.badges().is_some());
}

// -- text under a badge ------------------------------------------------------

/// A longer option under a badge in its row is read only up to the badge's
/// edge, so its box touches the badge and never lies across it. The badges go,
/// the options are read without them, and they are placed clear of the whole
/// text: nowhere, until there is room beside the panel.
#[test]
fn text_cut_at_a_badge_is_read_again() {
    let c = Craft::prefix();
    let window = |options: &[&str]| {
        let mut w = FakeReveal::of(options).no_room_beside();
        w.char_width = 16;
        w
    };
    c.screen.open(Some(window(&[ARMOUR_T3, ARMOUR_T2])));
    c.ticks(2);
    let shown = c.badges().unwrap();
    assert_eq!(shown.place, RevealPlace::RowRight);
    let badges = c.shell.badges_on_screen();

    // Another first row, long enough to reach under its badge. The second
    // row still says it is the same offer.
    let long = window(&[CHARMS, ARMOUR_T2]);
    assert!(badges[0].intersects(&long.line_rect(0, 0)));
    c.screen.open(Some(long.clone()));
    let ask = RevealAsk {
        badges: badges.clone(),
        text: true,
    };
    let look = c.screen.backend().read_reveal(0x1234, CLIENT, &ask);
    let Ok(RevealLook::Options(cut)) = look else {
        panic!("{look:?}");
    };
    let line = &cut.set.options[0].lines[0];
    assert_eq!(line.bbox.right, badges[0].left, "it ends at the badge");
    assert!(CHARMS.starts_with(&line.text) && line.text != CHARMS);

    c.ticks(2);
    assert_eq!(c.badges(), None);
    c.says(READING);
    assert_eq!(
        c.log().last().unwrap(),
        "reveal: badges hidden (reading again)"
    );
    c.ticks(2);
    assert_eq!(c.badges(), None);
    c.says("Take option 2: +# to Armour (T2 of 10), a target. No room for the labels.");
    c.app
        .update_settings(&json!({ "overlay_position": "bottom-right" }))
        .unwrap();
    assert_eq!(c.words(), ["T1 of 1", "Best | T2 of 10 | target"]);
    assert_eq!(c.badges().unwrap().place, RevealPlace::PanelRight);
    let now = c.shell.badges_on_screen();
    assert!(!now.iter().any(|b| b.intersects(&long.line_rect(0, 0))));
}

/// The badges stand 8 px from the text beside them, and nearer to an option
/// that fills the panel they stand beside: neither is text under a badge,
/// also when a measured edge wobbles.
#[test]
fn a_badge_beside_untouched_text_is_not_over_it() {
    // In the rows, the panel not measured, 8 px from the second one's text.
    let mut in_rows = FakeReveal::of(&[ARMOUR_T2, CHARMS]);
    in_rows.panel_measured = false;
    in_rows.char_width = 8;
    in_rows.row.0 = 8 * CHARMS.len() as i32 + 2 * (92 + 4 + 8);
    // Beside the panel, 2 px with the notch from an option of which no text
    // was read, so that its text is taken to fill the row.
    let beside = FakeReveal::of(&[ARMOUR_T2, ""]);
    for (window, place, gap) in [
        (in_rows, RevealPlace::RowRight, 8),
        (beside, RevealPlace::PanelRight, 2),
    ] {
        let c = Craft::prefix();
        c.screen.open(Some(window.clone()));
        c.ticks(2);
        assert_eq!(c.badges().unwrap().place, place);
        let text = match window.options[1].is_empty() {
            true => window.row_rect(1),
            false => window.line_rect(1, 0),
        };
        assert_eq!(c.shell.badges_on_screen()[1].left - text.right, gap);
        let log = c.log();
        for by in [0, 3, -3, 0] {
            let mut wobbled = window.clone();
            wobbled.at.0 += by;
            c.screen.open(Some(wobbled));
            c.ticks(4);
            assert_eq!(c.log(), log, "{place:?} {by}");
        }
        assert_eq!(c.shell.rec().reveal, [true], "{place:?}");
    }
}

// -- another offer -----------------------------------------------------------

/// The old badges go with the first read that shows another offer, the new
/// ones come once it is read twice, and the second set drops the reroll. A
/// window that closed starts over: whether it shows the same offer then is
/// not established.
#[test]
fn a_reroll_replaces_the_badges_and_the_pick() {
    let c = Craft::suffix(&NO_REMOVAL);
    c.offer(&[IGNITE, STRENGTH_DEXTERITY]);
    assert_eq!(c.words(), ["T1 of 1", "Best if no reroll | T1 of 1"]);
    let reroll = "Reroll if Abyssal Echoes is active, else take option 2: +# to Strength and Dexterity (T1 of 1), not a target but the likeliest to finish (~9.9%).";
    c.says(reroll);

    c.open(&[STRENGTH_INTELLIGENCE, IGNITE]);
    c.ticks(2);
    assert_eq!(c.badges(), None, "no Best on a row that changed");
    c.says(READING);
    c.tick();
    assert_eq!(c.words(), ["Best | T1 of 1", "T1 of 1"]);
    c.says("Take option 1: +# to Strength and Intelligence (T1 of 1), not a target but the likeliest to finish (~9.9%).");
    assert_eq!(c.shell.rec().reveal, [true, false, true]);

    // Closed, and opened with the first offer: the reroll advice is back.
    c.screen.open(None);
    c.tick();
    c.says(WATCHING);
    c.offer(&[IGNITE, STRENGTH_DEXTERITY]);
    c.says(reroll);

    let log = c.log();
    assert_eq!(
        log,
        [
            "reveal: looking",
            "reveal: window found",
            "reveal: options T1/1, T1/1",
            "reveal: no target, option 2 unless rerolled",
            "reveal: badges shown",
            "reveal: badges hidden (reading again)",
            // The same tiers, but another set: said again.
            "reveal: options T1/1, T1/1",
            "reveal: pick option 1 (more likely)",
            "reveal: badges shown",
            "reveal: window gone",
            "reveal: badges hidden (window gone)",
            "reveal: window found",
            "reveal: options T1/1, T1/1",
            "reveal: no target, option 2 unless rerolled",
            "reveal: badges shown",
        ]
    );
}

/// A row that lights up may read worse for a while, or not at all: the same
/// offer, so the badges and the line stay, and no reroll is counted.
#[test]
fn a_changed_highlight_is_not_a_reroll() {
    let c = Craft::suffix(&NO_REMOVAL);
    c.offer(&[IGNITE, STRENGTH_DEXTERITY]);
    let (badges, line) = (c.badges(), c.line());
    for lit in [
        [IGNITE, GARBLED],
        [GARBLED, STRENGTH_DEXTERITY],
        [IGNITE, STRENGTH_DEXTERITY],
    ] {
        c.open(&lit);
        c.ticks(4);
        assert_eq!(
            (c.badges(), c.line()),
            (badges.clone(), line.clone()),
            "{lit:?}"
        );
    }
    assert_eq!(c.shell.rec().reveal, [true]);
    assert_eq!(c.log().len(), 5);

    // Read again after the badges went, it is still the first set. The
    // control is `a_reroll_replaces_the_badges_and_the_pick`.
    c.open(&[GARBLED, GARBLED]);
    c.ticks(2);
    assert_eq!(c.badges(), None, "nothing read says it is the same offer");
    c.offer(&[IGNITE, STRENGTH_DEXTERITY]);
    assert_eq!((c.badges(), c.line()), (badges, line));
}

/// The badges go as soon as what they need stops holding, each time with its
/// reason in the log, and the watch line is what it is without them.
#[test]
fn closing_the_window_hides_the_badges() {
    let c = Craft::prefix();
    let shown = |c: &Craft| {
        c.offer(&[CHARMS, ARMOUR_T2]);
        assert!(c.badges().is_some());
    };
    let hidden = |c: &Craft, why: &str| {
        assert_eq!(c.badges(), None, "{why}");
        let line = format!("reveal: badges hidden ({why})");
        assert_eq!(c.log().last(), Some(&line));
    };
    shown(&c);
    c.screen.open(None);
    c.tick();
    hidden(&c, "window gone");
    c.says(WATCHING);

    shown(&c);
    c.screen.set(Ok(GameWindow::NotInFront));
    c.tick();
    hidden(&c, "game not in front");
    c.says("Paused: the game is not in front.");
    c.screen.set(Ok(GameWindow::Minimized));
    c.tick();
    c.says("Paused: the game is minimized.");
    c.screen.set(in_front(CLIENT));
    c.tick();
    c.says(READING);
    c.tick();
    assert!(c.badges().is_some());

    // The screen watch off, and on again.
    let set = |patch: Value| c.app.update_settings(&patch).unwrap();
    set(json!({ "screen_watch": false }));
    hidden(&c, "off");
    c.says("Screen reading is off: grab the item after each step.");
    set(json!({ "screen_watch": true }));
    c.ticks(2);
    assert!(c.badges().is_some());

    // An option under the guide overlay.
    let mut covered = FakeReveal::of(&[CHARMS, ARMOUR_T2]);
    covered.covered = true;
    c.screen.open(Some(covered));
    c.tick();
    hidden(&c, "covered");
    c.warns("The overlay covers the options: move it in Settings.");
    shown(&c);

    // Copies that are black, one or two and then a row of them.
    c.screen.open(None);
    c.screen.show(TooltipRead::Black);
    c.ticks(9);
    assert!(
        c.badges().is_some(),
        "a black copy says nothing of the window"
    );
    c.tick();
    hidden(&c, "not read");
    c.warns("Can't copy the game's window: grab the item after each step.");
    c.screen.show(TooltipRead::NoTooltip);
    shown(&c);

    // A failed call.
    c.screen.rec().reveal_fails = Some(WatchFailure {
        call: "copy".to_string(),
        error: "os error 5".to_string(),
    });
    c.tick();
    hidden(&c, "not read");
    c.warns("Can't read the screen (copy failed): grab the item after each step.");
    c.screen.rec().reveal_fails = None;
    shown(&c);

    // The player took the option and grabbed the item.
    let view = c.app.grab_text(Some(&reveal_belt("belt-revealed-armour")));
    assert_eq!(status(&view), GuideStatusView::Done);
    hidden(&c, "step done");
    assert_eq!(view.reveal, None);
}

/// The options go blank while the window stays open: the labels over them go,
/// the line says that they are being read, and the log says it once until
/// something else is seen. The same answer to a look that did not ask for
/// their text says nothing.
#[test]
fn options_gone_blank_take_the_labels_down() {
    const BLANK: &str = "reveal: options without text";
    const GONE: &str = "reveal: badges hidden (reading again)";
    let c = Craft::prefix();
    let mut blank = FakeReveal::of(&[CHARMS, ARMOUR_T2]);
    blank.blank = true;
    let asked = |c: &Craft| c.screen.looks().last().unwrap().text;
    c.offer(&[CHARMS, ARMOUR_T2]);
    let (badges, line, mut log) = (c.badges(), c.line(), c.log());
    assert!(badges.is_some());

    c.screen.open(Some(blank.clone()));
    c.tick();
    assert!(!asked(&c));
    assert_eq!(c.badges(), badges);
    assert_eq!((c.line(), c.log()), (line, log.clone()));

    c.tick();
    assert!(asked(&c));
    assert_eq!(c.badges(), None);
    c.says(READING);
    log.extend([BLANK, GONE].map(String::from));
    assert_eq!(c.log(), log);
    for _ in 0..4 {
        c.tick();
        assert!(asked(&c), "their text is what is waited for");
    }
    c.says(READING);
    assert_eq!(c.log(), log);

    // Two reads alike bring the labels back, and blank again is said again.
    c.open(&[CHARMS, ARMOUR_T2]);
    c.tick();
    assert_eq!(c.badges(), None);
    c.tick();
    assert_eq!(c.badges(), badges);
    c.screen.open(Some(blank.clone()));
    c.ticks(3);
    c.says(READING);
    log.extend(["reveal: badges shown", BLANK, GONE].map(String::from));
    assert_eq!(c.log(), log);
    c.screen.open(None);
    c.tick();
    c.says(WATCHING);
    log.push("reveal: window gone".to_string());
    assert_eq!(c.log(), log);

    // Blank from the start, it is a window found all the same.
    c.screen.open(Some(blank));
    c.ticks(2);
    c.says(READING);
    assert_eq!(c.badges(), None);
    log.extend(["reveal: window found", BLANK].map(String::from));
    assert_eq!(c.log(), log);
}

// -- no best -----------------------------------------------------------------

#[test]
fn an_unread_option_shows_no_best() {
    let c = Craft::prefix();
    c.offer(&[ARMOUR_T2, GARBLED, CHARMS]);
    // The target on offer is still told, and marked best nowhere.
    assert_eq!(
        c.words(),
        ["T2 of 10 | target", "Can't read this one", "T1 of 1"]
    );
    let kinds: Vec<RevealBadgeKind> = c.badges().unwrap().badges.iter().map(|b| b.kind).collect();
    assert_eq!(
        kinds,
        [
            RevealBadgeKind::Plain,
            RevealBadgeKind::Unread,
            RevealBadgeKind::Plain
        ]
    );
    c.warns("Read option 2 yourself: the app can't, so no best is marked.");
    assert!(c
        .log()
        .contains(&"reveal: options T2/10, unread, T1/1".to_string()));
    assert!(c
        .log()
        .contains(&"reveal: no pick (option unread)".to_string()));

    // Read later, it joins the set, and the pick comes in place.
    c.open(&[ARMOUR_T2, FLASKS, CHARMS]);
    c.ticks(4);
    assert_eq!(
        c.words(),
        ["Best | T2 of 10 | target", "T1 or T2 of 2", "T1 of 1"]
    );
    assert_eq!(c.shell.rec().reveal, [true], "never hidden");
}

#[test]
fn an_incomplete_set_shows_no_best() {
    let c = Craft::prefix();
    let mut part = FakeReveal::of(&[ARMOUR_T2, CHARMS]);
    part.complete = false;
    c.screen.open(Some(part.clone()));
    c.ticks(2);
    assert_eq!(c.words(), ["T2 of 10 | target", "T1 of 1"]);
    c.warns("Compare them yourself: the app may not see every option, so no best is marked.");
    assert_eq!(c.badges().unwrap().place, RevealPlace::PanelRight);
    let log = c.log();
    assert_eq!(
        &log[2..4],
        [
            "reveal: options T2/10, T1/1 (may be incomplete)",
            "reveal: no pick (may be incomplete)"
        ]
    );
    // The control: the same options, every one of them found.
    part.complete = true;
    c.screen.open(Some(part.clone()));
    c.ticks(4);
    assert_eq!(c.words(), ["Best | T2 of 10 | target", "T1 of 1"]);
    assert_eq!(c.badges().unwrap().place, RevealPlace::PanelRight);

    // With no room beside the panel there are no labels, though the rows have
    // room: no badge may lie on an option the app did not see.
    for (complete, place) in [(false, None), (true, Some(RevealPlace::RowRight))] {
        let c = Craft::prefix();
        let mut tight = part.clone().no_room_beside();
        tight.complete = complete;
        c.screen.open(Some(tight));
        c.ticks(2);
        assert_eq!(c.badges().map(|b| b.place), place);
    }
}

#[test]
fn another_items_options_show_no_best() {
    let c = Craft::prefix();
    c.offer(&[REMNANTS, ARMOUR_T2]);
    assert_eq!(c.words(), ["Doesn't fit your item", "T2 of 10 | target"]);
    assert_eq!(c.badges().unwrap().badges[0].kind, RevealBadgeKind::NoFit);
    c.warns("Check the item: option 1 does not fit the one you grabbed, so no best is marked.");
    assert!(c
        .log()
        .contains(&"reveal: options no fit, T2/10".to_string()));
    assert!(c
        .log()
        .contains(&"reveal: no pick (not the grabbed item)".to_string()));
}

/// Flasks at 12% may be either of its tiers, and only the better one is
/// wanted: the set is labelled, and no best named.
#[test]
fn a_span_that_decides_shows_no_best() {
    let flasks = (
        "desecrated-prefix-chance-for-flasks-you-use-to-not-consume-charges",
        1,
    );
    let c = Craft::on(
        &reveal_belt("belt-unrevealed"),
        &[LIFE, flasks, FIRE],
        &[],
        None,
    );
    c.offer(&[CHARMS, FLASKS]);
    assert_eq!(
        c.words(),
        ["T1 of 1", "T1 or T2 of 2 | target if T1 or better"]
    );
    c.warns("Compare them yourself: option 2 could be T1 or T2, so no best is marked.");
    assert_eq!(
        c.log()[2..4],
        [
            "reveal: options T1/1, T1-2/2",
            "reveal: no pick (tier not settled)"
        ]
    );
}

/// Equal options are a tie, on their badges and in the line.
#[test]
fn equal_options_are_shown_as_a_tie() {
    let c = Craft::suffix(&["orb-of-annulment", "chaos-orb", "omen-of-abyssal-echoes"]);
    c.offer(&[STRENGTH_DEXTERITY, IGNITE, STRENGTH_INTELLIGENCE]);
    assert_eq!(
        c.words(),
        ["Equal best | T1 of 1", "T1 of 1", "Equal best | T1 of 1"]
    );
    c.says("Take option 1 or 3: equally good, none a target.");
    assert!(c.log().contains(&"reveal: tie options 1, 3".to_string()));
}

/// Live 3's helmet on that session's route, and what its reveal offered: no
/// target, no known chance to finish, and still one best before the choice,
/// with its reason on the line. The owner took the same one.
#[test]
fn a_best_is_marked_when_none_is_a_target() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    let (app, ms) = start_watching(tmp.path(), &shell, &screen);
    let wanted = [
        ("prefix-increased-armour-and-evasion-2", 1),
        COLD,
        ("suffix-to-dexterity", 3),
        LIFE,
        ("prefix-to-armour-2", 1),
    ];
    let helmet = reveal_belt("helmet-unrevealed");
    guide_on("essence-desecrate-double-slam", &app, &helmet, &wanted, &[]);
    let c = Craft {
        tmp,
        shell,
        screen,
        app,
        ms,
    };
    c.offer(&[
        "10% increased Rarity of Items found",
        "47% increased Armour and Evasion",
        "+10 to maximum Mana",
    ]);
    assert_eq!(
        c.words(),
        ["T3 of 3", "T5 of 7", "Best if no reroll | T10 of 10"]
    );
    c.says("Reroll if Abyssal Echoes is active, else take option 3: +# to maximum Mana (T10 of 10), not a target but the easiest to remove later: the lowest level.");
    assert_eq!(
        c.log()[2..4],
        [
            "reveal: options T3/3, T5/7, T10/10",
            "reveal: no target, option 3 unless rerolled (easier to remove)"
        ]
    );
}

/// What the watch line says of options the engine would not rank.
const NOT_RANKED: &str =
    "Compare them yourself: the app could not rank these options, so no best is marked.";
const NOT_RANKED_HIDDEN: &str = "reveal: badges hidden (not ranked)";
const REFUSED: &str = "error: reveal: the options were not ranked: the guide refused";

/// The engine refuses to rank from now on, or no longer. No item that
/// reaches a reveal step is known to make it.
fn refuse(c: &Craft, refused: bool) {
    c.app
        .set_reveal_refusal(refused.then(|| GuideError::UnknownStep {
            step: "reveal".to_string(),
        }));
}

/// Options the engine will not rank are said to be: no badges, and the
/// player is told to compare them, for as long as the window shows them.
#[test]
fn a_set_not_ranked_is_said_in_words() {
    let c = Craft::prefix();
    refuse(&c, true);
    c.offer(&[CHARMS, ARMOUR_T2]);
    c.warns(NOT_RANKED);
    assert_eq!(c.badges(), None);
    // Looked at again and again, it is said once.
    c.ticks(6);
    c.warns(NOT_RANKED);
    let mut log = vec![
        "reveal: looking",
        "reveal: window found",
        "reveal: options T1/1, T2/10",
        REFUSED,
        NOT_RANKED_HIDDEN,
    ];
    assert_eq!(c.log(), log);

    // Another set is ranked as any other is.
    refuse(&c, false);
    c.open(&[FLASKS, ARMOUR_T2]);
    c.ticks(2);
    c.says(READING);
    c.tick();
    c.says("Take option 2: +# to Armour (T2 of 10), a target.");
    assert_eq!(c.words(), ["T1 or T2 of 2", "Best | T2 of 10 | target"]);
    log.extend([
        "reveal: options T1-2/2, T2/10",
        "reveal: pick option 2 (target)",
        "reveal: badges shown",
    ]);
    assert_eq!(c.log(), log);

    // It ends as a ranked set does. The window closed:
    refuse(&c, true);
    let not_ranked = |c: &Craft| {
        c.offer(&[CHARMS, ARMOUR_T2]);
        c.tick();
        c.warns(NOT_RANKED);
        assert_eq!(c.badges(), None);
    };
    not_ranked(&c);
    c.screen.open(None);
    c.tick();
    c.says(WATCHING);
    // Read again, after a grab that changed nothing and in a client of
    // another size:
    not_ranked(&c);
    c.app.grab_text(Some(&reveal_belt("belt-unrevealed")));
    c.says(READING);
    not_ranked(&c);
    let smaller = ClientRect {
        bottom: CLIENT.bottom - 100,
        ..CLIENT
    };
    c.screen.set(in_front(smaller));
    c.tick();
    c.says(READING);
    // The step left:
    not_ranked(&c);
    let view = c.app.grab_text(Some(&reveal_belt("belt-revealed-armour")));
    assert_eq!(status(&view), GuideStatusView::Done);
    assert_eq!(view.reveal, None);
    assert_eq!(view.craft.guiding.unwrap().watch, None);
}

/// A refused set is kept: a change of the costs ranks it again with no other
/// read, and a refusal is written once for a set and its reason.
#[test]
fn a_cost_change_ranks_a_refused_set_again() {
    let c = Craft::prefix();
    refuse(&c, true);
    c.offer(&[CHARMS, ARMOUR_T2]);
    let looks = c.screen.looks().len();
    let cost = |on: bool| {
        c.app.update_settings(&json!({ "show_cost": on })).unwrap();
    };
    let errors = |c: &Craft| {
        let mut log = c.log();
        log.retain(|l| l.starts_with("error: "));
        log
    };
    // Refused again, for the same reason, for another, and for the first.
    let other = || GuideError::StepNotTakeable {
        step: "reveal".to_string(),
        why: "it names a modifier".to_string(),
    };
    let not_takeable = "error: reveal: the options were not ranked: the step cannot be taken";
    for (error, said) in [
        (None, vec![REFUSED]),
        (Some(other()), vec![REFUSED, not_takeable]),
        (None, vec![REFUSED, not_takeable]),
    ] {
        match error {
            Some(error) => c.app.set_reveal_refusal(Some(error)),
            None => refuse(&c, true),
        }
        cost(true);
        cost(false);
        c.warns(NOT_RANKED);
        assert_eq!(c.badges(), None);
        assert_eq!(errors(&c), said);
    }

    // Ranked at last, on the set as it was read.
    refuse(&c, false);
    cost(true);
    c.says("Take option 2: +# to Armour (T2 of 10), a target.");
    assert_eq!(c.words(), ["T1 of 1", "Best | T2 of 10 | target"]);
    assert_eq!(
        c.shell.last_view().overlay.guide.unwrap().watch,
        Some(c.line())
    );
    // And refused after that: the badges go, and come back with the answer.
    refuse(&c, true);
    cost(false);
    c.warns(NOT_RANKED);
    assert_eq!(c.badges(), None);
    refuse(&c, false);
    cost(true);
    assert!(c.badges().is_some());
    assert_eq!(c.screen.looks().len(), looks, "no other read");
    assert_eq!(errors(&c), [REFUSED, not_takeable]);
    assert_eq!(
        c.log()[6..],
        [
            "reveal: pick option 2 (target)",
            "reveal: badges shown",
            NOT_RANKED_HIDDEN,
            "reveal: pick option 2 (target)",
            "reveal: badges shown",
        ]
    );

    // Prices that come rank it again too.
    let tmp = tempfile::tempdir().unwrap();
    save_settings(tmp.path(), &json!({ "schema": 1, "show_cost": true }));
    let shell = FakeShell::default();
    shell.answer_feed(Ok(priced_hour(ch_app::DEFAULT_TRADE_LEAGUE, &[], &[])));
    shell.hold_feed(true);
    let screen = FakeScreen::in_front();
    let (app, ms) = start_watching(tmp.path(), &shell, &screen);
    let belt = reveal_belt("belt-unrevealed");
    guide(&app, &belt, &[LIFE, ARMOUR, FIRE], &[]);
    let c = Craft {
        tmp,
        shell,
        screen,
        app,
        ms,
    };
    refuse(&c, true);
    c.offer(&[CHARMS, ARMOUR_T2]);
    c.warns(NOT_RANKED);
    refuse(&c, false);
    c.shell.hold_feed(false);
    wait_until("the prices to rank the options", || {
        c.shell.last_view().reveal.is_some()
    });
    c.says("Take option 2: +# to Armour (T2 of 10), a target.");
}

/// With *Show average cost* on the cost ranks them: at once when the prices
/// come or the switch turns, on the set already read.
#[test]
fn the_cost_ranks_again_without_another_read() {
    let tmp = tempfile::tempdir().unwrap();
    save_settings(tmp.path(), &json!({ "schema": 1, "show_cost": true }));
    let shell = FakeShell::default();
    shell.answer_feed(Ok(priced_hour(ch_app::DEFAULT_TRADE_LEAGUE, &[], &[])));
    shell.hold_feed(true);
    let screen = FakeScreen::in_front();
    let (app, ms) = start_watching(tmp.path(), &shell, &screen);
    guide(&app, &suffix_belt(), &[LIFE, FIRE, COLD], &[]);
    screen.open(Some(FakeReveal::of(&[IGNITE, STRENGTH_DEXTERITY])));
    for _ in 0..2 {
        ms.fetch_add(500, Ordering::SeqCst);
        app.tick_watch();
    }
    let line = || app.get_view().craft.guiding.unwrap().watch.unwrap();
    // The route takes a miss off and tries again: both always finish, and the
    // next exalt tells them apart.
    let by_step = "Reroll if Abyssal Echoes is active, else take option 2: +# to Strength and Dexterity (T1 of 1), not a target but the next step hits more often (~9.9%).";
    assert_eq!(line(), quiet(by_step));

    let looks = screen.looks().len();
    shell.hold_feed(false);
    let by_cost = "Reroll if Abyssal Echoes is active, else take option 2: +# to Strength and Dexterity (T1 of 1), not a target but the cheapest finish (";
    wait_until("the prices to rank the options", || {
        line().text.starts_with(by_cost)
    });
    let said = line().text;
    assert!(said.ends_with(" per finished item)."), "{said}");

    app.update_settings(&json!({ "show_cost": false })).unwrap();
    assert_eq!(line(), quiet(by_step));
    let kinds = shell.last_view().reveal.unwrap().badges;
    let kinds: Vec<_> = kinds.iter().map(|b| b.kind).collect();
    assert_eq!(kinds, [RevealBadgeKind::Plain, RevealBadgeKind::Best]);
    assert_eq!(screen.looks().len(), looks, "no other read");
    app.shutdown();
}

// -- threads -----------------------------------------------------------------

/// A look held in flight, on a thread of its own.
fn look_in_flight(c: &Craft) -> std::thread::JoinHandle<()> {
    c.ms.fetch_add(500, Ordering::SeqCst);
    c.screen.hold_read(true);
    let ticker = {
        let app = Arc::clone(&c.app);
        std::thread::spawn(move || app.tick_watch())
    };
    wait_until("a look in flight", || c.screen.rec().in_read);
    ticker
}

/// The read that would confirm the set is in flight while the player grabs:
/// it is dropped, whether the grab ended the step or changed nothing.
#[test]
fn an_older_generation_reveal_read_is_dropped() {
    for (grabbed, after) in [
        ("belt-revealed-armour", GuideStatusView::Done),
        ("belt-unrevealed", GuideStatusView::Active),
    ] {
        let c = Craft::prefix();
        c.open(&[CHARMS, ARMOUR_T2]);
        c.tick();
        let ticker = look_in_flight(&c);
        let view = c.app.grab_text(Some(&reveal_belt(grabbed)));
        assert_eq!(status(&view), after);
        c.screen.hold_read(false);
        ticker.join().unwrap();
        assert_eq!(c.badges(), None, "{grabbed}");
        assert!(!c.log().iter().any(|l| l.contains("options")), "{grabbed}");
        if after == GuideStatusView::Active {
            // The step still waits: the set is read twice from here.
            c.says(READING);
            c.tick();
            assert_eq!(c.badges(), None);
            c.tick();
            assert!(c.badges().is_some());
        }
    }
}

/// A ranking in flight is of the item before the grab: its answer is not
/// applied, and the options are read again. The grab is sent once the set's
/// line is written, right before the engine ranks, and a long list keeps the
/// engine busy; a ranking may still end first, and then the grab clears its
/// answer. So the rounds go on until the grab beat three of them, which shows
/// as a set with no answer in the log. A grab that lands before the ranking
/// begins leaves the same log, so it counts as one of the three too.
#[test]
fn a_ranking_in_flight_is_dropped_by_a_grab() {
    let c = Craft::suffix(&NO_REMOVAL);
    let count = |c: &Craft, what: &str| c.log().iter().filter(|l| l.contains(what)).count();
    let mut dropped = 0;
    for round in 0..24 {
        // Another list each time, so that its line is written.
        let mut list = [IGNITE; 24];
        list[round] = STRENGTH_DEXTERITY;
        c.open(&list);
        c.tick();
        let sets = count(&c, "reveal: options");
        let answers = count(&c, "unless rerolled");
        c.ms.fetch_add(500, Ordering::SeqCst);
        let ticker = {
            let app = Arc::clone(&c.app);
            std::thread::spawn(move || app.tick_watch())
        };
        wait_until("the set's line", || count(&c, "reveal: options") > sets);
        c.app.grab_text(Some(&suffix_belt()));
        ticker.join().unwrap();
        c.says(READING);
        assert_eq!(c.badges(), None, "{round}");
        if count(&c, "unless rerolled") == answers {
            dropped += 1;
        }
        if dropped == 3 {
            break;
        }
    }
    assert_eq!(dropped, 3, "{:?}", c.log());
    // The control: with no grab the same two reads give the answer.
    let answers = count(&c, "unless rerolled");
    c.ticks(2);
    assert_eq!(count(&c, "unless rerolled"), answers + 1);
}

#[test]
fn a_slow_reveal_read_holds_no_lock() {
    let c = Craft::prefix();
    c.offer(&[CHARMS, ARMOUR_T2]);
    let ticker = look_in_flight(&c);
    // Commands that take the app's lock, one that moves the overlay and the
    // badges with it, and a grab: all return with the read still held.
    let done = Arc::new(AtomicBool::new(false));
    let worker = {
        let (app, done) = (Arc::clone(&c.app), Arc::clone(&done));
        std::thread::spawn(move || {
            app.get_view();
            app.update_settings(&json!({ "overlay_position": "top-left" }))
                .unwrap();
            app.update_settings(&json!({ "reveal_overlay": false }))
                .unwrap();
            app.grab_text(Some(&reveal_belt("belt-unrevealed")));
            done.store(true, Ordering::SeqCst);
        })
    };
    wait_until("the commands, with a look in flight", || {
        done.load(Ordering::SeqCst)
    });
    assert!(c.screen.rec().in_read, "still in flight");
    assert_eq!(c.badges(), None, "hidden without waiting for it");
    worker.join().unwrap();
    c.screen.hold_read(false);
    ticker.join().unwrap();
    assert_eq!(c.badges(), None);
}

/// A look in flight is not interrupted: the shutdown returns by its deadline
/// and says so, the thread ends when the call does, and what it read changes
/// nothing.
#[test]
fn shutdown_meets_its_deadline_during_a_reveal_read() {
    let c = Craft::prefix();
    c.open(&[CHARMS, ARMOUR_T2]);
    c.tick();
    let ticker = look_in_flight(&c);
    let (began, log) = (Instant::now(), c.log().len());
    c.app.shutdown();
    let took = began.elapsed();
    assert!(
        took < WATCH_STOP_DEADLINE + Duration::from_secs(2),
        "{took:?}"
    );
    assert!(!c.screen.dropped());
    let late = "error: watch: did not end within 2000 ms".to_string();
    assert!(diag_lines(c.tmp.path()).contains(&late));
    c.screen.hold_read(false);
    wait_until("the thread to end", || c.screen.dropped());
    ticker.join().unwrap();
    assert_eq!(c.view().reveal, None);
    assert_eq!(c.log().len(), log);
    assert!(c.shell.rec().reveal.is_empty());

    // With no call in flight it ends at once.
    let c = Craft::prefix();
    c.offer(&[CHARMS, ARMOUR_T2]);
    c.app.shutdown();
    assert!(c.screen.dropped());
    assert!(!diag_lines(c.tmp.path()).contains(&late));
}

// -- places ------------------------------------------------------------------

fn grown(r: RevealRect, by: i32) -> RevealRect {
    RevealRect::new(r.left - by, r.top - by, r.right + by, r.bottom + by)
}

/// Every place found, over many windows, texts, overlays and scales, keeps
/// clear of everything it must, and each kind of place is found somewhere, as
/// is none.
#[test]
fn badges_never_cover_text_or_the_guide_overlay() {
    let mut found = [0usize; 4];
    let mut none = 0usize;
    let clients = [(1280, 720), (1920, 1080), (2560, 1440), (3840, 2160)];
    let shapes: [(&[(i32, i32)], &[u32]); 4] = [
        (&[(0, 200), (0, 90), (0, 260)], &[1, 3, 2]),
        // A text past its row's middle leaves the left end free alone.
        (&[(140, 220), (0, 60)], &[2, 2]),
        (&[(0, 420), (0, 300), (0, 500), (0, 380)], &[3, 3, 1, 2]),
        (&[(-150, 180)], &[3]),
    ];
    for (client, scale) in clients
        .iter()
        .flat_map(|c| [100u32, 125, 150, 200].map(|s| (*c, s)))
    {
        for (texts, lines) in shapes {
            for (row_w, row_h, gap) in [(420, 72, 4), (640, 96, 0), (560, 40, 2), (900, 110, 12)] {
                for left in [8, client.0 / 2 - row_w / 2, client.0 - row_w - 8] {
                    let top = client.1 / 5;
                    let rows: Vec<RevealRect> = (0..texts.len() as i32)
                        .map(|k| {
                            let t = top + k * (row_h + gap);
                            RevealRect::new(left, t, left + row_w, t + row_h)
                        })
                        .collect();
                    let options = rows.iter().zip(texts).map(|(row, (off, width))| {
                        let middle = (row.left + row.right) / 2 + off;
                        let y = (row.top + row.bottom) / 2;
                        OptionPlace {
                            rect: *row,
                            text: RevealRect::new(
                                middle - width / 2,
                                y - 9,
                                middle + width / 2,
                                y + 9,
                            ),
                            row: Some(*row),
                        }
                    });
                    let panel =
                        RevealRect::new(left, top, left + row_w, rows.last().unwrap().bottom);
                    let layout = RevealLayout {
                        options: options.collect(),
                        panel: Some(RevealPanel {
                            rect: panel,
                            // The title and the close button stand out past
                            // the panel's sides; the Confirm button under it.
                            keep_clear: vec![
                                RevealRect::new(left - 20, top - 60, left + row_w + 60, top - 10),
                                RevealRect::new(
                                    left + 60,
                                    panel.bottom + 10,
                                    left + row_w - 60,
                                    panel.bottom + 50,
                                ),
                            ],
                        }),
                    };
                    for (x, y) in [
                        (12, 12),
                        (client.0 - 432, 12),
                        (client.0 - 432, client.1 / 5),
                        (12, client.1 / 4),
                    ] {
                        let overlay = RevealRect::new(x, y, x + 420, y + 160);
                        for (complete, wide) in [(true, false), (true, true), (false, false)] {
                            let ask = BadgeAsk {
                                client: (client.0 as u32, client.1 as u32),
                                layout: &layout,
                                complete,
                                overlay: Some(overlay),
                                lines,
                                wide,
                                scale_percent: scale,
                            };
                            let Some(places) = place_badges(&ask) else {
                                none += 1;
                                continue;
                            };
                            found[places.place as usize] += 1;
                            check_places(&ask, &places, overlay);
                            // In the rows only where neither side had room.
                            if places.notch == 0 {
                                let mut no_rows = layout.clone();
                                no_rows.options.iter_mut().for_each(|o| o.row = None);
                                let ask = BadgeAsk {
                                    layout: &no_rows,
                                    ..ask
                                };
                                assert_eq!(place_badges(&ask), None, "{ask:?}");
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(found.iter().all(|n| *n > 0) && none > 0, "{found:?} {none}");
}

fn check_places(ask: &BadgeAsk, places: &ch_app::BadgePlaces, overlay: RevealRect) {
    let px = |x: i32| (x * ask.scale_percent as i32 + 50) / 100;
    let options = &ask.layout.options;
    let panel = ask.layout.panel.as_ref().unwrap();
    let in_row = matches!(places.place, RevealPlace::RowRight | RevealPlace::RowLeft);
    let client = RevealRect::new(0, 0, ask.client.0 as i32, ask.client.1 as i32);
    assert_eq!(places.boxes.len(), options.len());
    assert!(
        ask.complete || !in_row,
        "an incomplete set is labelled beside the panel"
    );
    let covers = places.covers();
    for (k, (badge, cover)) in places.boxes.iter().zip(&covers).enumerate() {
        let context = format!("{ask:?} {places:?}");
        assert_eq!(badge.width(), px(if ask.wide { 136 } else { 92 }));
        assert_eq!(badge.height(), px(10 + 18 * ask.lines[k] as i32));
        assert_eq!(badge.left, places.boxes[0].left, "one column");
        let middle = options[k].rect.top + options[k].rect.bottom;
        assert!((badge.top + badge.bottom - middle).abs() <= 2, "{context}");
        assert!(client.contains(cover), "{context}");
        assert!(!cover.intersects(&overlay), "{context}");
        for o in options {
            assert!(!cover.intersects(&o.text), "{context}");
        }
        for keep in &panel.keep_clear {
            assert!(!cover.intersects(keep), "{context}");
        }
        for other in &covers[..k] {
            assert!(!grown(*other, px(4)).intersects(cover), "{context}");
        }
        if in_row {
            assert_eq!(places.notch, 0);
            assert!(
                grown(options[k].row.unwrap(), -px(4)).contains(cover),
                "{context}"
            );
            assert!(options
                .iter()
                .all(|o| !grown(o.text, px(8)).intersects(cover)));
        } else {
            assert_eq!(places.notch, px(6));
            assert!(!grown(panel.rect, px(8)).intersects(badge), "{context}");
            assert!(!panel.rect.intersects(cover), "{context}");
        }
        assert!(places.window().unwrap().contains(cover));
    }
}

/// The reveal window as measured on the owner's screenshot at 3440 x 1417
/// (2026-12-27), in client pixels: the panel, its rows, the box around each
/// option's text, and the title, the close button and the Confirm button.
fn measured_wide() -> RevealLayout {
    measured(
        RevealRect::new(940, 637, 1627, 972),
        (947, 1620),
        [645, 751, 858, 964],
        [
            RevealRect::new(1078, 675, 1490, 722),
            RevealRect::new(1078, 781, 1490, 829),
            RevealRect::new(1078, 902, 1490, 921),
        ],
        [
            RevealRect::new(1147, 269, 1420, 315),
            RevealRect::new(1422, 272, 1460, 311),
            RevealRect::new(1172, 974, 1396, 1026),
        ],
    )
}

/// About where the guide overlay is on that screenshot: the top centre.
const WIDE_OVERLAY: RevealRect = RevealRect::new(1480, 35, 1960, 203);

/// A panel whose rows lie between the lines `ys`, each with its text.
fn measured(
    panel: RevealRect,
    (left, right): (i32, i32),
    ys: [i32; 4],
    texts: [RevealRect; 3],
    keep_clear: [RevealRect; 3],
) -> RevealLayout {
    let options = texts.iter().enumerate().map(|(k, text)| {
        let row = RevealRect::new(left, ys[k], right, ys[k + 1]);
        OptionPlace {
            rect: row,
            text: *text,
            row: Some(row),
        }
    });
    RevealLayout {
        options: options.collect(),
        panel: Some(RevealPanel {
            rect: panel,
            keep_clear: keep_clear.to_vec(),
        }),
    }
}

/// Where the labels of three options go at scale 1.
fn places_of(
    client: (u32, u32),
    layout: &RevealLayout,
    complete: bool,
    overlay: RevealRect,
) -> Option<ch_app::BadgePlaces> {
    let ask = BadgeAsk {
        client,
        layout,
        complete,
        overlay: Some(overlay),
        lines: &[1, 3, 2],
        wide: false,
        scale_percent: 100,
    };
    let places = place_badges(&ask)?;
    check_places(&ask, &places, overlay);
    Some(places)
}

/// The helmet's options at 3440 x 1417 leave room in their rows, and the
/// labels stand beside the panel all the same, as they do at 2560 x 1440: the
/// place does not hang on how long the options are.
#[test]
fn labels_stand_beside_the_panel_when_there_is_room() {
    let wide = places_of((3440, 1417), &measured_wide(), true, WIDE_OVERLAY).unwrap();
    assert_eq!(wide.place, RevealPlace::PanelRight);
    assert_eq!((wide.boxes[0].left, wide.boxes[0].right), (1635, 1727));

    // The same options at 2560 x 1440. The panel is the one measured there
    // (the gloves'); the rest is the wide window's, scaled by the two panels'
    // heights (340 to 335).
    let layout = measured(
        RevealRect::new(487, 647, 1186, 987),
        (494, 1179),
        [655, 763, 871, 979],
        [
            RevealRect::new(627, 686, 1045, 733),
            RevealRect::new(627, 793, 1045, 842),
            RevealRect::new(627, 916, 1045, 935),
        ],
        [
            RevealRect::new(697, 274, 974, 320),
            RevealRect::new(976, 277, 1015, 316),
            RevealRect::new(722, 989, 950, 1042),
        ],
    );
    let overlay = RevealRect::new(1040, 35, 1520, 203);
    let places = places_of((2560, 1440), &layout, true, overlay).unwrap();
    assert_eq!(places.place, RevealPlace::PanelRight);
    assert_eq!((places.boxes[0].left, places.boxes[0].right), (1194, 1286));
}

/// The rows are for a window with the client's edge on one side of its panel
/// and the guide overlay on the other, and then only when every option was
/// found.
#[test]
fn labels_go_in_the_rows_only_with_no_room_beside() {
    let client = (3440, 1417);
    let place = |layout: &RevealLayout, complete: bool, overlay: RevealRect| {
        places_of(client, layout, complete, overlay).map(|p| p.place)
    };
    // The overlay, as large as it was, level with the options on the right of
    // a panel whose right edge is at `x`.
    let level = |x: i32| RevealRect::new(x + 40, 600, x + 520, 768);
    // The window 900 px further left: 40 px from the client's edge.
    let shift = |r: RevealRect| RevealRect::new(r.left - 900, r.top, r.right - 900, r.bottom);
    let mut at_edge = measured_wide();
    for o in &mut at_edge.options {
        (o.rect, o.text, o.row) = (shift(o.rect), shift(o.text), o.row.map(shift));
    }
    let panel = at_edge.panel.as_mut().unwrap();
    panel.rect = shift(panel.rect);
    panel.keep_clear.iter_mut().for_each(|r| *r = shift(*r));

    // One side taken away: the labels stand on the other, every option found
    // or not.
    for complete in [true, false] {
        assert_eq!(
            place(&measured_wide(), complete, level(1627)),
            Some(RevealPlace::PanelLeft)
        );
        assert_eq!(
            place(&at_edge, complete, WIDE_OVERLAY),
            Some(RevealPlace::PanelRight)
        );
    }
    // Both.
    assert_eq!(
        place(&at_edge, true, level(727)),
        Some(RevealPlace::RowRight)
    );
    assert_eq!(place(&at_edge, false, level(727)), None);
}

/// The first kind of place that holds every badge is taken, and through the
/// app the badges keep off the overlay wherever the setting puts it.
#[test]
fn the_badges_take_the_first_place_that_holds_them() {
    let c = Craft::prefix();
    let place = |c: &Craft| c.badges().map(|b| b.place);
    // The rows have room for the badges too.
    let mut window = FakeReveal::of(&[CHARMS, ARMOUR_T2]);
    window.at = (1480, 100);
    c.app
        .update_settings(&json!({ "overlay_position": "bottom-right" }))
        .unwrap();
    c.screen.open(Some(window.clone()));
    c.ticks(2);
    assert_eq!(place(&c), Some(RevealPlace::PanelRight));
    let reveal = c.badges().unwrap();
    assert_eq!((reveal.notch, reveal.width), (6, 98));
    // The notch is inside the 8 px between the panel and the badge.
    assert_eq!(c.shell.badges_on_screen()[0].left, 1480 + 640 + 2);
    assert!(reveal.badges.iter().all(|b| b.left == 6 && b.width == 92));

    // The overlay moves to that side: the badges go to the other at once,
    // with no other read.
    let looks = c.screen.looks().len();
    c.app
        .update_settings(&json!({ "overlay_position": "top-right" }))
        .unwrap();
    assert_eq!(place(&c), Some(RevealPlace::PanelLeft));
    assert_eq!(c.screen.looks().len(), looks);
    let badges = c.shell.badges_on_screen();
    assert_eq!(badges[0].right, 1480 - 2);
    let overlay = RevealRect::new(2560 - 432, 12, 2560 - 12, 172);
    assert!(badges.iter().all(|b| !b.intersects(&overlay)));
    assert_eq!(c.view().overlay.position, OverlayPosition::TopRight);

    // The rows come last: with the client's edge on the panel's left and the
    // overlay on its right.
    c.app
        .update_settings(&json!({ "overlay_position": "top-center" }))
        .unwrap();
    c.screen.open(Some(window.clone().no_room_beside()));
    c.ticks(4);
    assert_eq!(place(&c), Some(RevealPlace::RowRight));

    // An overlay whose size nobody can tell may be anywhere.
    c.shell.rec().overlay_size = Some(Err("no window".to_string()));
    c.tick();
    assert_eq!(place(&c), None);
    assert_eq!(
        c.log().last().unwrap(),
        "reveal: badges hidden (not placed)"
    );
    c.says("Take option 2: +# to Armour (T2 of 10), a target.");
}

/// No kind of place holds every badge: there is none, and the line, which
/// has the result, says so.
#[test]
fn no_room_says_the_result_in_words() {
    let c = Craft::prefix();
    let mut wide = FakeReveal::of(&[CHARMS, ARMOUR_T2]);
    wide.at = (20, 420);
    wide.row = (2520, 80);
    wide.rows_measured = false;
    c.screen.open(Some(wide.clone()));
    c.ticks(2);
    assert_eq!(c.badges(), None);
    c.says("Take option 2: +# to Armour (T2 of 10), a target. No room for the labels.");
    assert_eq!(c.log().last().unwrap(), "reveal: badges hidden (no room)");
    let lines = c.log().len();
    c.ticks(4);
    assert_eq!(c.log().len(), lines, "said once");
    assert!(c.shell.rec().reveal.is_empty(), "never shown");

    // Read with an option it cannot read, the reason speaks the same way.
    c.screen.open(None);
    c.tick();
    let mut unread = wide.clone();
    unread.options[0] = vec![GARBLED.to_string()];
    c.screen.open(Some(unread));
    c.ticks(2);
    c.warns("Read option 1 yourself: the app can't, so no best is marked. No room for the labels.");

    // The rows measured, there is room in them: the badges come and the line
    // is the plain one.
    c.screen.open(None);
    c.tick();
    wide.rows_measured = true;
    c.screen.open(Some(wide));
    c.ticks(2);
    assert_eq!(c.badges().unwrap().place, RevealPlace::RowRight);
    c.says("Take option 2: +# to Armour (T2 of 10), a target.");

    // A display whose scale the shell cannot tell: nothing says there was no
    // room, and the log says what failed, once.
    c.shell.rec().reveal_scale = Some(Err("os error 87".to_string()));
    c.ticks(3);
    assert_eq!(c.badges(), None);
    c.says("Take option 2: +# to Armour (T2 of 10), a target.");
    let log = c.log();
    assert_eq!(
        &log[log.len() - 2..],
        [
            "error: reveal window: os error 87",
            "reveal: badges hidden (not placed)"
        ]
    );
}

// -- under the app's own labels ----------------------------------------------

/// A look whose copy holds the labels' own window where the app does not know
/// it leaves the options under it unread. The player is told what an option
/// OCR cannot read is told; the log tells the two apart.
#[test]
fn an_option_under_the_apps_own_labels_is_logged_apart() {
    let said = |c: &Craft| (c.words(), c.line());

    // The control: the OCR's doing.
    let c = Craft::prefix();
    c.offer(&[ARMOUR_T2, GARBLED, CHARMS]);
    let by_ocr = said(&c);
    /// The whole log, `own` between the lines both cases have.
    fn log<'a>(own: &[&'a str]) -> Vec<&'a str> {
        let mut log = vec!["reveal: looking", "reveal: window found"];
        log.extend(own);
        log.extend(["reveal: no pick (option unread)", "reveal: badges shown"]);
        log
    }
    assert_eq!(c.log(), log(&["reveal: options T2/10, unread, T1/1"]));
    drop(c);

    // The labels' doing: the text is one the app reads.
    let c = Craft::prefix();
    let window = FakeReveal::of(&[ARMOUR_T2, FLASKS, CHARMS]);
    let over = |k: usize| window.line_rect(k, 0);
    c.screen.rec().astray = Some(over(1));
    c.screen.open(Some(window.clone()));
    c.ticks(2);
    assert_eq!(said(&c), by_ocr);
    let own = [
        "reveal: option 2 under the labels",
        "reveal: options T2/10, under the labels, T1/1",
    ];
    assert_eq!(c.log(), log(&own));
    // Said once while the window stays open, however many looks it takes.
    c.ticks(6);
    assert_eq!(c.log(), log(&own));

    // Clear of it, the option is read and the pick comes.
    c.screen.rec().astray = None;
    c.ticks(4);
    assert_eq!(
        c.words(),
        ["Best | T2 of 10 | target", "T1 or T2 of 2", "T1 of 1"]
    );
    // Opened again, it is said again.
    c.screen.open(None);
    c.ticks(2);
    c.screen.rec().astray = Some(over(2));
    c.screen.open(Some(window.clone()));
    c.ticks(2);
    let lines = c.log();
    let again = "reveal: option 3 under the labels".to_string();
    assert_eq!(lines.iter().filter(|l| **l == again).count(), 1, "{lines:?}");
}

// -- the log and the setting -------------------------------------------------

/// Whatever the window offered, the log has numbers and kinds: no text read,
/// no modifier's name or id, no window title.
#[test]
fn reveal_diag_lines_name_no_modifier() {
    let mut log = Vec::new();
    let c = Craft::prefix();
    for set in [
        &[CHARMS, ARMOUR_T2, FLASKS][..],
        &[ARMOUR_T3, CHARMS],
        &[ARMOUR_T2, GARBLED],
        &[REMNANTS, ARMOUR_T2],
    ] {
        c.offer(set);
        c.screen.open(None);
        c.tick();
    }
    log.extend(diag_lines(c.tmp.path()));
    let c = Craft::suffix(&NO_REMOVAL);
    c.offer(&[IGNITE, STRENGTH_DEXTERITY]);
    c.open(&[STRENGTH_DEXTERITY, IGNITE, STRENGTH_INTELLIGENCE]);
    c.ticks(4);
    // Never settled, by a row and by the number of rows; and not looked for.
    for other in [&[IGNITE, STRENGTH_INTELLIGENCE][..], &[IGNITE]] {
        c.screen.open(None);
        c.tick();
        c.take_turns(6, &[&[IGNITE, STRENGTH_DEXTERITY], other]);
    }
    let window = FakeReveal::of(&[IGNITE, STRENGTH_DEXTERITY]);
    c.screen.rec().astray = Some(window.line_rect(0, 0));
    c.screen.open(None);
    c.tick();
    c.screen.open(Some(window.clone()));
    c.ticks(2);
    c.screen.rec().astray = None;
    c.screen.open(Some(FakeReveal {
        blank: true,
        ..window
    }));
    c.ticks(2);
    c.screen.rec().no_reader = true;
    c.tick();
    log.extend(diag_lines(c.tmp.path()));
    let c = Craft::on(&unclear_belt(), &[LIFE, ARMOUR, FIRE], &[], None);
    c.tick();
    log.extend(diag_lines(c.tmp.path()));
    // The two keys among options that are no target.
    let c = Craft::suffix(&[]);
    c.offer(&[IGNITE, STRENGTH_DEXTERITY]);
    c.open(&[STRENGTH_DEXTERITY, "+6 to Strength"]);
    c.ticks(4);
    log.extend(diag_lines(c.tmp.path()));
    log.retain(|l| l.contains("reveal:"));
    for said in [
        "reveal: window found",
        "reveal: not settled (option 2)",
        "reveal: not settled (option count)",
        "reveal: not looking (no reader)",
        "reveal: not looking (the item does not say what it can reveal)",
        "reveal: options T1/1, T2/10, T1-2/2",
        "reveal: options T2/10, unread",
        "reveal: options no fit, T2/10",
        "reveal: option 1 under the labels",
        "reveal: options without text",
        "reveal: no pick (not the grabbed item)",
        "reveal: no target, options 1, 3 unless rerolled",
        "reveal: no target, option 2 unless rerolled (better next step)",
        "reveal: pick option 2 (easier to remove)",
    ] {
        assert!(log.iter().any(|l| l == said), "{said}: {log:#?}");
    }

    // Every word of every line is one of these, or a number.
    let known = [
        "reveal", "looking", "options", "option", "unread", "no", "fit", "window", "gone", "pick",
        "target", "more", "likely", "tie", "unless", "rerolled", "not", "the", "grabbed", "item",
        "badges", "shown", "hidden", "reading", "again", "found", "settled", "count", "reader",
        "does", "say", "what", "it", "can", "under", "labels", "better", "next", "step", "easier",
        "to", "remove", "without", "text",
    ];
    for line in &log {
        for word in line.split(|c: char| !c.is_ascii_alphanumeric()) {
            let tier = word.trim_start_matches('T');
            assert!(
                known.contains(&word) || tier.chars().all(|c| c.is_ascii_digit()),
                "{word:?} in {line:?}"
            );
        }
    }
}

#[test]
fn reveal_overlay_defaults_on_and_persists() {
    // On unless the file says `false`.
    for (saved, on) in [
        (None, true),
        (Some(json!({ "schema": 1 })), true),
        (Some(json!({ "schema": 1, "reveal_overlay": "off" })), true),
        (Some(json!({ "schema": 1, "reveal_overlay": null })), true),
        (Some(json!({ "schema": 1, "reveal_overlay": false })), false),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        if let Some(saved) = &saved {
            save_settings(tmp.path(), saved);
        }
        let app = start(tmp.path(), &FakeShell::default());
        assert_eq!(app.get_app_settings().reveal_overlay, on, "{saved:?}");
        app.shutdown();
    }

    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    // A patch of the wrong shape is refused whole.
    for bad in [json!("off"), json!(0), json!(null)] {
        let patch = json!({ "screen_watch": false, "reveal_overlay": bad });
        assert!(app.update_settings(&patch).is_err());
    }
    let view = app.get_app_settings();
    assert!(view.reveal_overlay && view.screen_watch);
    let turn = |on: bool| {
        app.update_settings(&json!({ "reveal_overlay": on }))
            .unwrap()
    };
    assert!(!turn(false).reveal_overlay);
    turn(false);
    assert!(!shell.rec().app_settings.last().unwrap().reveal_overlay);
    app.shutdown();
    assert_eq!(saved_settings(tmp.path())["reveal_overlay"], json!(false));
    let said = |dir: &Path| -> Vec<String> {
        let log = diag_lines(dir).into_iter();
        log.filter(|l| l.starts_with("reveal overlay")).collect()
    };
    assert_eq!(said(tmp.path()), ["reveal overlay: off"], "on change only");

    let app = start(tmp.path(), &FakeShell::default());
    assert!(!app.get_app_settings().reveal_overlay, "kept");
    app.update_settings(&json!({ "reveal_overlay": true }))
        .unwrap();
    app.shutdown();
    assert_eq!(saved_settings(tmp.path())["reveal_overlay"], json!(true));
    assert_eq!(said(tmp.path()).last().unwrap(), "reveal overlay: on");
}
