//! [`App`]: the state behind one lock, the commands, the hotkey, the grab
//! and the overlay's state.
//!
//! The grab ([`crate::grab`]): a press of the global hotkey reads the
//! clipboard exactly once ([`Shell::read_clipboard`], from
//! [`App::hotkey_pressed`]); a paste in the main window sends its text with
//! `grab_text` ([`App::grab_text`]) and reads no clipboard. Nothing else
//! reads the clipboard: not the start, a timer, a focus change or another
//! command. A grab that passes replaces the last one and sets the status;
//! a refused one keeps the last grab, sets an error status and, from the
//! hotkey alone (the window may be hidden), beeps. Each grab writes one
//! `grab from the shortcut: N lines`, `grab from a paste: N lines` or
//! `grab refused: <reason>` line to `diag.log`, never the text; the text is
//! kept in memory only and never saved.
//!
//! The hotkey ([`crate::hotkey`]): [`DEFAULT_HOTKEY`] on a first launch;
//! `set_hotkey` refuses an empty key and the game's own Ctrl+Alt+C in any
//! spelling before it asks the shell, and keeps the current one. A saved
//! Ctrl+Alt+C falls back to the default at launch, and says so. A key
//! another program holds is reported and the app keeps running.
//!
//! The craft window ([`crate::craft`]): a grab that passes also goes to the
//! craft, where it becomes the planning item, is refused with the reason,
//! or, while guiding, is the result of the current step (`craft: <hit|miss|
//! unexpected> at <step id>` in `diag.log`). The commands `plan_base` (a
//! white item of a base type in place of a grabbed one, to plan and never
//! to guide), `set_targets`, `set_craft_blocked`, `choose_route`,
//! `accept_craft`, `switch_route`,
//! `keep_route` and `end_craft` each return the [`View`]; a refused one
//! changes nothing, says why in the status line and logs `craft: refused:
//! <reason>`. Since 1.0.2 an outcome, grabbed or read from the screen, that
//! raised a better-route proposal ends its status line with
//! [`crate::craft::PROPOSAL_POINTER`]; `switch_route` takes a route the
//! proposal offers and `keep_route` dismisses it. After the outcome's own
//! line, a kept outcome whose windfall reading found a windfall, was
//! refused, or could not run for want of the step's aims logs one more
//! line (`craft: windfall ...`, `craft: windfalls refused: ...`, `craft:
//! windfalls not read at <step id>: aims unknown`; see
//! `Craft::windfall_line`), from a grab or the screen alike; an outcome
//! with no windfall logs none. Since 1.0.4 an outcome that raised the offer
//! to mark a missed modifier, and since 1.0.5 one that raised the
//! last-resort offer ([`crate::marks`]), ends its status line with a
//! sentence that points at the window and logs `craft: mark offered: ...` or
//! `craft: last resort offered: ...`; `switch_route` with the guide's own
//! route takes it and `keep_route` dismisses it. `open_craft_of_exile`
//! asks the shell to open [`CRAFT_OF_EXILE_URL`] and nothing else. The
//! shipped blueprints are loaded once, when the app is built.
//!
//! The overlay over the game ([`crate::overlay`]): [`View::overlay`] is
//! visible while the craft is guiding, in any guide status, and the screen
//! backend ([`crate::screen`], optional in [`AppConfig`]) last reported the
//! game's window in front; hidden otherwise, and at once when guiding ends.
//! Its content is the guide's current step and last outcome, present
//! whenever the craft is guiding. The app places it through the shell
//! ([`Shell::place_overlay`]) at the `overlay_position` setting inside the
//! game's client area, again when that area, the setting or the overlay's
//! size changes, then shows or hides it ([`Shell::set_overlay_visible`]).
//! Without a backend it never shows. The watch thread looks at the game's
//! window only while the craft is guiding, and for the reveal labels without
//! a craft (below); `App` sends it each change of
//! that, and of whether to read, without waiting, and never waits on it
//! with its lock held.
//!
//! The screen watch ([`crate::screen`]): while the guide is active,
//! `screen_watch` is on and the game is in front, the thread reads the
//! hovered item's tooltip and reports what it saw (`watch: tooltip <state>`
//! in `diag.log` when it changes; `watch: tooltip unreadable (<reason>;
//! <detail>)` for a refusal, by counts and ids, never by what the tooltip
//! says). A refusal another hover may help reaches the watch line only when it
//! lasts ([`crate::screen::REFUSED_FOR`]). A change read twice alike, for the
//! current generation, is classified by the engine on a copy of the guide:
//! a hit or a miss is kept as a grab's is, with the screen as its history
//! entry's source and the read item (no copied text) as the item now
//! (`craft: <hit|miss> at <step id> (from the screen)`); an unexpected
//! change keeps nothing, says to grab the item, and is not applied again
//! (`watch: unexpected change at <step id> not applied`). Every grab and
//! every command moves the generation on, so a read in flight is dropped:
//! a grab wins. A grab after a screen read whose rarity and explicit
//! modifiers (ids and tiers, an unrevealed one's side) are the read item's is
//! not an outcome: it replaces the read item (`craft: grab matches the
//! screen`). No English
//! OCR (`watch: refused: no English OCR`), `screen_watch` off or no backend
//! reads nothing, and grabs drive the guide as in M5. The guiding view and
//! the overlay carry the same watch line ([`WatchLineView`]): what the
//! watch sees and what to do.
//!
//! The reveal labels ([`crate::reveal`]): at a guided craft's reveal step,
//! with `reveal_overlay` on and the watch reading, the thread also looks for
//! the game's reveal window. A set of options that counts is ranked by the
//! engine (`Engine::reveal_pick`) with no lock held, on copies of the
//! guide, the item and the costs, and applied only while the generation, the
//! set and the costs are still those: a grab moves the generation on, a new
//! set or a new cost ranks again. The answer is the watch line while the
//! window is there, and one badge per option in a window of its own
//! ([`View::reveal`]), placed clear of the options' text and of the guide
//! overlay ([`crate::reveal::place_badges`]) and sized, moved, shown and
//! hidden through the shell ([`Shell::place_reveal`],
//! [`Shell::set_reveal_visible`]) in the same order as the overlay. With no
//! room for every badge there is none, and the line says so. A set the engine
//! will not rank gets no badges and a line that says so, and is kept for a new
//! cost to rank (`error: reveal: the options were not ranked: <why>`, once for
//! a set and a reason). `diag.log` gets
//! `reveal: looking` or `reveal: not looking (<why>)`, `reveal: window
//! found` and `reveal: window gone`, `reveal: not settled (<what differs>)`
//! once while a window's options keep reading differently, `reveal: options
//! without text` once while they show none, `reveal: option <k>
//! under the labels` where the badges' own window hid an option from a look,
//! `reveal: options <tiers>` (an option without a tier is `unread`, or `under
//! the labels`), `reveal: pick option <k> (<why>)` and the like, `reveal: badges
//! shown` and `reveal: badges hidden (<why>)`, each when it changes: numbers
//! and kinds, never a modifier. While the window is not looked for, the
//! watch line says that no labels will come. While a craft is guided, nothing
//! of it runs outside a reveal step or with the switch off.
//!
//! The labels without a craft: with no craft guided and `reveal_without_craft`,
//! `reveal_overlay` and `screen_watch` on, the thread looks for that window and
//! for nothing else ([`Watching::RevealAlone`]). A set that counts comes from it
//! as the tiers its options may be, in words ([`crate::reveal::tiers_only`]),
//! and becomes the same badges, with the same rules for their place and no
//! overlay to keep clear of; the engine ranks nothing, and no view has a watch
//! line. A guided craft, whatever its guide says, ends it, and its end brings it
//! back: each is a new demand, so a report of the other case is dropped and its
//! badges go. A grab, a plan or another command that leaves the case as it is
//! sends no demand, and the badges stay. `diag.log` gets `reveal without a
//! craft: on` and `… off` for the switch, `watch: reveal window only (no
//! craft)` in place of `watch: idle (not guiding)`, the lines above, and after
//! `reveal: options <tiers>` what came of them: `reveal: tiers only (no
//! craft)` or `reveal: no tiers (<why>)`. When it should look and cannot, the
//! Settings window says why ([`SettingsView::reveal_without_craft_note`]).
//!
//! The trade panel ([`crate::trade`]): `set_trade_search` takes the panel's
//! whole selection (never an address) and returns the [`View`];
//! `open_trade_search`, which takes nothing, asks the shell to open the link
//! the app builds from its own state ([`crate::trade::TRADE_SEARCH_URL`],
//! the `trade_league` setting and the query) and nothing else, when there is
//! exactly one. With several base types each has its own link, and
//! `open_trade_base` takes the name of one: it is only looked up among the
//! links the app built, and any other value opens nothing. None of them
//! touches the craft, the guide, the watch or the overlay. A refusal changes
//! nothing and says why in the status line; `diag.log` gets `trade: opened,
//! <n> modifiers, at least <k>` (with `, a base to finish a craft`, `, any
//! base` and `, one of <b> base types` where it is so), `trade: refused:
//! <reason>` or `trade: open failed: <error>`, counts and kinds only, never a
//! league, base or modifier. The selection is in memory only.
//!
//! The league list ([`crate::league`]): `refresh_trade_leagues` returns the
//! Settings view at once, marked refreshing, and asks the shell for the
//! same hour of GGG's exchange data the price request would
//! ([`Shell::fetch_exchange_hour`], [`crate::prices::hour_to_ask`]) on a
//! thread of its own that holds the app weakly; a second call while one
//! runs sends nothing, and a clock before the feed's floor sends nothing and
//! says why. It reads league names only, never prices. Its end adds the
//! names the list lacks for this run (never saved; a name is never
//! removed) or keeps the list and says why, logs `trade: leagues refreshed,
//! <n> leagues, <a> added, <s> skipped` or `trade: league refresh refused:
//! <reason>`, and sends the Settings window its view (a taken list also
//! sends the main view, whose trade panel flags a saved league neither list
//! holds); an answer after shutdown began is dropped. Nothing else asks for
//! the list: not the start, a timer, opening a window, a patch, an update
//! check or the price request, which never touches the list.
//!
//! The prices ([`crate::prices`]): with `show_cost` on at
//! [`App::start`], one request for one ended hour
//! ([`Shell::fetch_exchange_hour`]) on a thread of its own named
//! `ch-prices`, which holds the app weakly and calls the shell with no lock
//! held; the answer is read for the Settings league of that moment and
//! kept (never the answer itself) with that league and the hour, and never
//! touches the league list. None is sent with the switch off, on a timer,
//! after a failure, on a league change or when the switch is turned on
//! mid-run (the next open asks). A failed or refused answer leaves every
//! other feature as it was and says why, naming no league. `diag.log` gets
//! `prices: asking for one hour`, `prices: read, <k> items priced, <t> of
//! <m> markets traded`, `prices: none: <reason>` or `prices: not asked:
//! <reason>`; an answer after shutdown began is dropped.
//!
//! The hotkey, `check_updates`, the blocked currencies, `overlay_position`,
//! `screen_watch`, `reveal_overlay`, `reveal_without_craft`, `trade_league`,
//! `theme` and `show_cost` are saved to `settings.json` by a saver thread, [`SAVE_DELAY`] after the last change
//! (debounced), and at once on [`App::flush`] and [`App::shutdown`].
//!
//! The update check and install (`ep-update`'s [`Updater`], behind a lock of
//! its own that is never taken with the app's held): a check from the
//! `check_for_updates` command or, with `check_updates` on, from
//! [`App::tick_updates`] (see [`crate::updates`]); an install only from the
//! `install_update` command. A check or an install runs on a thread of its
//! own and is never waited for; the Settings window hears every change as
//! `ch:app-settings` ([`Shell::emit_app_settings`]), and the main window's
//! view names a newer version found ([`View::update_available`]). A
//! finished install asks the shell to quit ([`Shell::restart`]) through the
//! app's own quit path, whose shutdown saves; the glue then starts the new
//! exe ([`App::restart_requested`]).

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, Weak};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use ep_update::{
    outcome_line, started_line, turned_line, Answer, Begin, InstallEvents, TransportError, Updater,
    Version,
};
use serde_json::{json, Value};

use ch_engine::ch_item::Item;
use ch_engine::{Engine, GuideError, RevealSet, Target};
use ch_watch::{ItemKey, LooseRead, OptionRead, StepChange};

use crate::craft::{
    carried_words, chance_percent, dropped_words, mod_text_of, outcome_title, per_item_cost,
    CommandResult, Costing, Craft, GrabEffect, ScreenEffect, CRAFT_OF_EXILE_URL, PROPOSAL_POINTER,
};
use crate::grab::{self, Refusal};
use crate::hotkey::{is_game_item_copy, DEFAULT_HOTKEY};
use crate::league::{self, load_league, ENDED_LEAGUE_NOTE, TRADE_LEAGUE_KEY};
use crate::overlay::{overlay_guide, overlay_origin};
use crate::reveal::{
    options_diag, placed_badges, reveal_words, under_labels_diag, Confirmed, LookCounts,
    PlacedBadges, RevealRect, RevealWords, TierLabels, TiersOnly, REVEAL_COVERED_LINE,
    REVEAL_NOT_RANKED_LINE, REVEAL_NO_ROOM, REVEAL_READING_LINE,
};
use crate::screen::{
    self, item_unreadable_line, unreadable_line, ClientRect, Demand, GameWindow, Looks,
    OcrReadiness, Report, RevealReport, ScreenSetup, Seen, Watch, WatchFailure, WatchMsg, Watching,
    ANOTHER_ITEM_LINE, BLACK_LINE, BONE_LINE, CHECKING_LINE, COVERED_LINE, MARK_LINE,
    MINIMIZED_LINE, NOT_IN_FRONT_LINE, NO_BACKEND_LINE, NO_LABELS_LINE, NO_OCR_LINE, STUCK_LINE,
    UNCHANGED_LINE, UNEXPECTED_LINE, WATCHING_LINE, WATCH_OFF_LINE, WATCH_STOP_DEADLINE,
};
use crate::prices::{hour_to_ask, read_prices, PriceState, CLOCK_REASON};
use crate::settings::{
    blocked_list, catalogue_groups, load_blocked, load_overlay_position, load_reveal_overlay,
    load_reveal_without_craft, load_screen_watch, load_show_cost, load_theme, read_patch,
    CatalogueGroup, BLOCKED_CURRENCIES_KEY, CHECK_UPDATES_KEY, OVERLAY_POSITION_KEY,
    REVEAL_OVERLAY_KEY, REVEAL_WITHOUT_CRAFT_KEY, SCREEN_WATCH_KEY, SHOW_COST_KEY, THEME_KEY,
};
use crate::store::{Store, StoreError, SETTINGS_SCHEMA};
use crate::trade::{CraftTargets, Trade, TradeLink, TradeRefusal, TradeSelection};
use crate::updates::{Clock, UpdateSetup};
use crate::view::{
    CraftMode, GrabSource, GrabView, GuideStatusView, OutcomeWord, OverlayPosition, OverlayView,
    SettingsView, StatusKind, StatusLine, Theme, View, WatchLineView,
};

/// How long after the last change the settings are written.
pub const SAVE_DELAY: Duration = Duration::from_millis(500);

/// How long [`App::tick_watch`] waits for its tick: a guard against a
/// watch thread that never answers, not a budget. A tick that keeps an
/// outcome works out the windfall and its proposal and emits the view, and
/// with the cost on a debug build under a loaded test run has taken over
/// 10 s for that; a shorter wait handed the test a view from before the
/// tick, and let it move the watch's clock while the tick still ran.
const TICK_WAIT: Duration = Duration::from_secs(120);

/// Why a hotkey was not registered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HotkeyError {
    /// Another program holds the combination (Windows'
    /// `ERROR_HOTKEY_ALREADY_REGISTERED`).
    Taken(String),
    /// The text is not a hotkey.
    Invalid(String),
    /// Any other failure.
    Other(String),
}

impl HotkeyError {
    fn detail(&self) -> &str {
        match self {
            HotkeyError::Taken(e) | HotkeyError::Invalid(e) | HotkeyError::Other(e) => e,
        }
    }
}

/// One sound the shell tried for the error tone, and what the system call
/// returned. "ok" says the call ran, not that anyone heard it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BeepAttempt {
    /// Which sound, as the diagnostic line names it.
    pub kind: String,
    /// The system's error when the call failed.
    pub result: Result<(), String>,
}

impl BeepAttempt {
    pub fn ok(kind: impl Into<String>) -> BeepAttempt {
        BeepAttempt {
            kind: kind.into(),
            result: Ok(()),
        }
    }

    pub fn failed(kind: impl Into<String>, error: impl Into<String>) -> BeepAttempt {
        BeepAttempt {
            kind: kind.into(),
            result: Err(error.into()),
        }
    }

    /// The diagnostic line: `refusal beep: <kind> ok|failed (<error>)`.
    fn diag_line(&self) -> String {
        match &self.result {
            Ok(()) => format!("refusal beep: {} ok", self.kind),
            Err(e) => format!("refusal beep: {} failed ({e})", self.kind),
        }
    }
}

/// What the app needs from outside: implemented by the Tauri glue, and by a
/// recording fake in the tests.
pub trait Shell: Send + Sync {
    /// Registers `hotkey` as the one global hotkey, replacing the one
    /// registered now. When refused, the one registered before stays.
    fn register_hotkey(&self, hotkey: &str) -> Result<(), HotkeyError>;
    /// Reads the clipboard's text once: `Ok(None)` when it holds no text,
    /// `Err` with the reason when it could not be read (the glue retries a
    /// clipboard another program holds for about 100 ms first). Called
    /// from [`App::hotkey_pressed`] alone, once per press.
    fn read_clipboard(&self) -> Result<Option<String>, String>;
    /// The error tone. Returns each sound tried, in order (a fallback
    /// follows a failed call); empty where the platform has none.
    fn beep(&self) -> Vec<BeepAttempt>;
    /// Sends the view (`ch:view`), theme included, to the main window, the
    /// overlay and the reveal labels' window.
    fn emit_view(&self, view: &View);
    /// Sends the Settings window's view to it (`ch:app-settings`), from
    /// whichever thread made the change, with no lock of the app held.
    fn emit_app_settings(&self, _view: &SettingsView) {}
    /// Shows the overlay window without activating it, or hides it. Posted
    /// to the main thread and never waited on: called from the watch thread
    /// and the commands, with no lock of the app held.
    fn set_overlay_visible(&self, visible: bool);
    /// The overlay window's size in physical pixels (width, height), for
    /// its placement. Called from the watch thread and the commands with no
    /// lock of the app held; it must not wait on the main thread.
    fn overlay_size(&self) -> Result<(u32, u32), String> {
        Err("this shell has no overlay window".to_string())
    }
    /// Moves the overlay window's top-left corner to `(x, y)`, physical
    /// pixels on the screen, and nothing else. Posted to the main thread and
    /// never waited on, as [`Shell::set_overlay_visible`] is.
    fn place_overlay(&self, _x: i32, _y: i32) {}
    /// The scale (1.0, 1.25, 1.5) of the display the game's client area
    /// `client` is on, which the reveal labels' boxes are sized by. Called
    /// from the watch thread and the commands with no lock of the app held; it
    /// must not wait on the main thread.
    fn reveal_scale(&self, _client: ClientRect) -> Result<f64, String> {
        Err("this shell has no reveal window".to_string())
    }
    /// Moves the reveal labels' window's top-left corner to `(x, y)` and
    /// makes it `width` by `height`, all physical pixels, without activating
    /// it. Posted to the main thread and never waited on, in the order of the
    /// calls, as [`Shell::set_overlay_visible`] is.
    fn place_reveal(&self, _x: i32, _y: i32, _width: u32, _height: u32) {}
    /// Shows the reveal labels' window without activating it, or hides it;
    /// posted as [`Shell::place_reveal`] is.
    fn set_reveal_visible(&self, _visible: bool) {}
    /// Opens the Settings window, or brings it up when it is open.
    fn open_settings(&self) -> Result<(), String> {
        Err("this shell has no Settings window".to_string())
    }
    /// Opens `address` in the default browser. Called from
    /// [`App::open_craft_of_exile`], always with [`CRAFT_OF_EXILE_URL`], and
    /// from [`App::open_trade_search`] or [`App::open_trade_base`], always
    /// with a link the app built from [`crate::trade::TRADE_SEARCH_URL`]; no
    /// command takes an address.
    fn open_in_browser(&self, _address: &str) -> Result<(), String> {
        Err("this shell cannot open a web browser".to_string())
    }
    /// Fetches one ended hour of GGG's Currency Exchange feed, `hour` the
    /// unix time it starts at (`ep-net`'s one fixed request for it, which
    /// refuses an hour that has not been over for `EXCHANGE_SETTLE` (an
    /// hour)), and returns the answer's status and body, or the error's
    /// text, which names no address. Blocks;
    /// called from the price request's and the league refresh's own threads
    /// alone, with no lock of the app held.
    fn fetch_exchange_hour(&self, _hour: u64) -> Result<Answer, String> {
        Err("this shell cannot reach GGG's exchange data".to_string())
    }
    /// The UTC time now, in unix seconds: the hour asked for is chosen from
    /// it ([`crate::prices::hour_to_ask`]). The system's clock unless the
    /// shell says otherwise (the tests set theirs); one set before 1970
    /// reads as 0, which asks nothing.
    fn utc_now(&self) -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
    }
    /// A new exe is in place: quit through the app's own quit path (whose
    /// shutdown calls [`App::shutdown`]); the shell starts the new exe once
    /// the app has shut down, because [`App::restart_requested`] says so.
    fn restart(&self) {}
}

/// What [`App::new`] is built from.
pub struct AppConfig {
    pub store: Result<Store, StoreError>,
    pub shell: Box<dyn Shell>,
    /// The game's window (and the screen reads); `None`: the overlay never
    /// shows and nothing is read.
    pub screen: Option<ScreenSetup>,
}

/// The game's window, as the watch thread last reported it while it watches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Game {
    /// Not looked at since the thread watches what it does (or no backend).
    Unknown,
    NotInFront,
    Minimized,
    InFront(ClientRect),
    /// The backend's call failed.
    Failed,
}

/// The overlay window and the watch as the app last told the shell, the log
/// and the thread.
#[derive(Debug)]
struct ScreenState {
    /// The game's window, from the last report of this generation.
    game: Game,
    /// The shell was last told to show the overlay.
    shown: bool,
    /// The last placement: the position, the client area and the size.
    placed: Option<(OverlayPosition, ClientRect, (u32, u32))>,
    /// The last `watch:` state line written.
    watch_line: String,
    /// The game's window call that failed and was logged, by name; a
    /// success clears it.
    window_failed: Option<String>,
    /// The overlay's size was unknown, and that was logged.
    size_failed: bool,
    /// The last demand sent to the thread (what it watches, whether to
    /// read, whether to look for the reveal window), and its number; a report
    /// of another number is dropped.
    demand: Option<(Watching, bool, bool)>,
    generation: u64,
    /// A screen backend was given.
    has_screen: bool,
    /// The watch thread could not be started: nothing looks at the screen.
    no_thread: bool,
    /// The OCR reads English (`Some(true)`) or not, once the thread asked.
    ocr: Option<bool>,
    /// What the last read of this generation saw.
    seen: Option<Seen>,
    /// A change the guide did not expect, read and not applied: its key,
    /// never applied again until the next grab.
    unexpected: Option<ItemKey>,
    /// The read or OCR call that failed and was logged, by name; a success
    /// clears it.
    read_failed: Option<String>,
    /// The looks without a craft only get black copies of the game's window.
    black: bool,
    /// The note on those looks as the Settings window last heard it
    /// ([`alone_note`]).
    note: Option<StatusLine>,
    /// The last `watch: idle (guide not active|screen watch off)` line
    /// written while guiding, and the last `watch: tooltip …` (or black)
    /// line; both forgotten when guiding ends.
    read_line: Option<String>,
    tooltip_line: Option<String>,
    /// The game's reveal window and the badges on it.
    reveal: RevealNow,
}

/// What the game's reveal window shows, as the thread last reported it.
#[derive(Debug, Default, PartialEq)]
enum RevealSeen {
    /// It is not there, or not looked for.
    #[default]
    Nothing,
    /// Its options are not yet known.
    Reading,
    /// An option lies under the guide overlay.
    Covered,
    /// Its options, ranked and in words.
    Ranked(RevealWords),
    /// Its options, which the engine would not rank: the set is kept, for a
    /// change of the costs to rank it again.
    NotRanked,
    /// Its options while no craft is guided: their tiers, in words.
    Tiers(TierLabels),
    /// Its options while no craft is guided, none of which has a tier to show.
    NoTiers,
}

/// The reveal window and the badges as the app last told the shell and the
/// log.
#[derive(Debug)]
struct RevealNow {
    seen: RevealSeen,
    /// Why there is nothing, when `seen` says so: for the badges' line.
    gone: &'static str,
    /// The set confirmed last, as read and as the engine ranks it.
    set: Option<Box<(Confirmed, RevealSet)>>,
    /// Raised with each set, each ranking begun and each new demand: a
    /// ranking begun before is not applied.
    ticket: u64,
    /// Whether the window is looked for, as the log last said it since the
    /// reveal was wanted.
    looks: Option<Looks>,
    /// `reveal: window found` was written for the window as it is open now,
    /// and `reveal: not settled (…)` was.
    found: bool,
    unsettled: bool,
    /// `reveal: options without text` was written, and nothing else of the
    /// window was seen since.
    blank: bool,
    /// The options `reveal: option … under the labels` was written of since the
    /// window opened.
    under_labels: Vec<usize>,
    /// The set the last `reveal: options …` line was of (whether it was
    /// complete with it), the last answer's line, and why the engine would not
    /// rank the set, each reason as it was written once; all forgotten when
    /// the window closes.
    said: Option<(Vec<OptionRead>, bool)>,
    /// The same of a set read while no craft is guided.
    said_alone: Option<(Vec<LooseRead>, bool)>,
    pick_line: Option<String>,
    refusals: Vec<&'static str>,
    /// What a test has the engine answer with in place of a ranking
    /// ([`App::set_reveal_refusal`]).
    refusal: Option<GuideError>,
    /// The badges shown now, whether they were shown while no craft was
    /// guided, and their window on the screen.
    badges: Option<Box<PlacedBadges>>,
    badges_alone: bool,
    placed: Option<(i32, i32, u32, u32)>,
    /// The last line that said why a set that was read has no badges.
    hidden_line: Option<String>,
    /// No place holds every badge of the set.
    no_room: bool,
    /// The display's scale was unknown, and that was logged.
    scale_failed: bool,
}

impl Default for RevealNow {
    fn default() -> RevealNow {
        RevealNow {
            seen: RevealSeen::Nothing,
            gone: WINDOW_GONE,
            set: None,
            ticket: 0,
            looks: None,
            found: false,
            unsettled: false,
            blank: false,
            under_labels: Vec::new(),
            said: None,
            said_alone: None,
            pick_line: None,
            refusals: Vec::new(),
            refusal: None,
            badges: None,
            badges_alone: false,
            placed: None,
            hidden_line: None,
            no_room: false,
            scale_failed: false,
        }
    }
}

impl RevealNow {
    /// Nothing is known of the window any more, because of `why`; what was
    /// said of it may be said again. The badges go at the next sync.
    fn lose(&mut self, why: &'static str) {
        if self.seen != RevealSeen::Nothing {
            self.gone = why;
        }
        self.seen = RevealSeen::Nothing;
        self.set = None;
        self.ticket += 1;
        self.said = None;
        self.said_alone = None;
        self.pick_line = None;
        self.refusals.clear();
        self.found = false;
        self.unsettled = false;
        self.blank = false;
        self.under_labels.clear();
    }

    /// The options shown are to be read again.
    fn read_again(&mut self) {
        if self.seen != RevealSeen::Nothing {
            self.seen = RevealSeen::Reading;
        }
        self.set = None;
        self.ticket += 1;
    }
}

// Why the badges went, as `reveal: badges hidden (<why>)` says it.
const WINDOW_GONE: &str = "window gone";
const NOT_READ: &str = "not read";
const NOT_RANKED: &str = "not ranked";
const NO_TIERS: &str = "no tiers";
const READING_AGAIN: &str = "reading again";
const COVERED: &str = "covered";
const NO_ROOM: &str = "no room";
const NOT_PLACED: &str = "not placed";
const STEP_DONE: &str = "step done";
const SWITCHED_OFF: &str = "off";

/// What a sync makes of the badges.
enum Badges {
    Show(Box<PlacedBadges>, ClientRect),
    Hide(&'static str),
    /// The game came to the front between the sync's two locks: as they are,
    /// until the next one.
    AsTheyAre,
}

/// The guide overlay's place, for the badges to stay clear of.
enum OverlayAt {
    Here(RevealRect),
    /// Its size is unknown, so nothing can be shown to be clear of it.
    Unknown,
    /// Not decided in this sync.
    Undecided,
}

impl Default for ScreenState {
    fn default() -> ScreenState {
        ScreenState {
            game: Game::Unknown,
            shown: false,
            placed: None,
            watch_line: idle_line(NOT_GUIDING),
            window_failed: None,
            size_failed: false,
            demand: None,
            generation: 0,
            has_screen: false,
            no_thread: false,
            ocr: None,
            seen: None,
            unexpected: None,
            read_failed: None,
            black: false,
            note: None,
            read_line: None,
            tooltip_line: None,
            reveal: RevealNow::default(),
        }
    }
}

const NOT_GUIDING: &str = "not guiding";
const NOT_IN_FRONT: &str = "game not in front";
/// In place of [`idle_line`]`(`[`NOT_GUIDING`]`)` while the reveal window is
/// looked for without a craft.
const REVEAL_ALONE: &str = "watch: reveal window only (no craft)";

fn idle_line(reason: &str) -> String {
    format!("watch: idle ({reason})")
}

/// The main window's status line, and whether it is about the hotkey (a
/// hotkey that registers clears it).
#[derive(Debug, Clone)]
struct Status {
    line: StatusLine,
    about_hotkey: bool,
}

#[derive(Debug)]
struct State {
    hotkey: String,
    hotkey_status: Option<StatusLine>,
    grab: Option<GrabView>,
    status: Option<Status>,
    /// "Automatically check for updates"; off unless the saved settings say
    /// `true`.
    check_updates: bool,
    blocked_currencies: Vec<String>,
    /// Where the overlay sits over the game.
    overlay_position: OverlayPosition,
    /// Read the hovered item from the screen while guiding; on unless the
    /// saved settings say `false`.
    screen_watch: bool,
    /// *Label the reveal options*: look for the reveal window at a guided
    /// craft's reveal step; on unless the saved settings say `false`.
    reveal_overlay: bool,
    /// *Show tiers without a craft*: look for the reveal window while no craft
    /// is guided, too; off unless the saved settings say `true`.
    reveal_without_craft: bool,
    /// The look every window draws; Exile unless saved `claude`.
    theme: Theme,
    /// The craft window's state, in memory only.
    craft: Craft,
    /// The overlay window and the watch.
    screen: ScreenState,
    /// The trade panel's selection, in memory only.
    trade: Trade,
    /// The status line the trade panel last set: a later change that has
    /// nothing to say clears it, and nothing else's.
    trade_line: Option<StatusLine>,
    /// The league the trade search opens in; saved.
    trade_league: String,
    /// The names this run's refreshes read from the exchange data, added to
    /// the shipped list; `None`: no refresh read any. Never saved.
    trade_leagues: Option<Vec<String>>,
    /// A refresh of the league list is running.
    leagues_refreshing: bool,
    /// What the last refresh or refused league said, for the Settings
    /// window's Trade note.
    league_note: Option<StatusLine>,
    /// *Show average cost*; off unless the saved settings say `true`.
    show_cost: bool,
    /// This open's prices: asked for only when `show_cost` was on at start.
    prices: PriceState,
}

impl State {
    /// Brings the trade panel's answer on which bases finish the craft up to
    /// date, if the selection or the craft changed ([`Trade::ask_starts`]).
    fn ask_starts(&mut self, engine: Option<&Engine>) {
        let craft = self.craft.trade_targets(&self.blocked_currencies);
        self.trade
            .ask_starts(engine, craft.as_ref(), &self.blocked_currencies);
    }

    fn guiding(&self) -> bool {
        self.craft.mode() == CraftMode::Guiding
    }

    /// The overlay should show: guiding, with the game's window in front, as
    /// the watch of this craft found it.
    fn overlay_wanted(&self) -> bool {
        self.guiding()
            && self.watched() == Some(Watching::Craft)
            && matches!(self.screen.game, Game::InFront(_))
    }

    /// The reveal window's options should get their tiers with no craft
    /// guided: *Show tiers without a craft* and the two switches it needs are
    /// on, and there is a screen backend. A guided craft wins whatever its
    /// guide says.
    fn alone_wanted(&self) -> bool {
        self.screen.has_screen
            && !self.guiding()
            && self.reveal_without_craft
            && self.reveal_overlay
            && self.screen_watch
    }

    /// The watch should look for the reveal window with no craft guided: that
    /// is wanted, English OCR not refused, and there is a thread to look.
    fn looks_alone(&self) -> bool {
        self.alone_wanted() && self.screen.ocr != Some(false) && !self.screen.no_thread
    }

    /// What the thread should watch now.
    fn watching(&self) -> Watching {
        if self.guiding() {
            Watching::Craft
        } else if self.looks_alone() {
            Watching::RevealAlone
        } else {
            Watching::Nothing
        }
    }

    /// What the thread was last told to watch.
    fn watched(&self) -> Option<Watching> {
        self.screen.demand.map(|(watching, ..)| watching)
    }

    /// A report for demand `generation` still says something: that demand is
    /// the last one, and what it watches is what should be watched now. A craft
    /// starts and ends before its demand is sent.
    fn takes(&self, generation: u64) -> bool {
        self.screen.generation == generation && self.watched() == Some(self.watching())
    }

    /// The watch should read the tooltips (while the game is in front): a
    /// screen backend, an active guide, `screen_watch` on and English OCR
    /// not refused.
    fn reads(&self) -> bool {
        self.screen.has_screen
            && self.craft.guide_status() == Some(GuideStatusView::Active)
            && self.screen_watch
            && self.screen.ocr != Some(false)
    }

    /// The watch should look for the reveal window and label its options: it
    /// reads, the step is a reveal, and `reveal_overlay` is on. Nothing of the
    /// feature runs otherwise.
    fn reveal_wanted(&self) -> bool {
        self.reveal_overlay && self.reads() && self.craft.at_reveal()
    }

    /// The game's client, with a set to label over it.
    fn reveal_client(&self) -> Option<ClientRect> {
        let labels = match self.screen.reveal.seen {
            RevealSeen::Ranked(_) => self.reveal_wanted(),
            RevealSeen::Tiers(_) => self.looks_alone(),
            _ => false,
        };
        match self.screen.game {
            Game::InFront(client) if labels => Some(client),
            _ => None,
        }
    }

    /// What to do with the badges now, with the guide overlay at `overlay`
    /// and the display's scale as the shell gave it (`None`: not asked in
    /// this sync).
    fn badges(&self, overlay: OverlayAt, scale: Option<Option<u32>>) -> Badges {
        let reveal = &self.screen.reveal;
        let alone = self.looks_alone();
        if !alone {
            if !self.craft.at_reveal() || self.craft.guide_status() != Some(GuideStatusView::Active)
            {
                // Badges of no craft's go because a switch, or a craft, ended
                // them: no step was done.
                return Badges::Hide(if reveal.badges_alone {
                    SWITCHED_OFF
                } else {
                    STEP_DONE
                });
            }
            if !self.reveal_wanted() {
                return Badges::Hide(SWITCHED_OFF);
            }
        }
        let client = match self.screen.game {
            Game::InFront(client) => client,
            // Not looked at since a craft, or the looks without one, began.
            Game::Unknown => return Badges::Hide(READING_AGAIN),
            _ => return Badges::Hide(NOT_IN_FRONT),
        };
        // A set of the one case is no answer in the other, whose own demand is
        // about to be sent.
        let (badges, layout, complete) = match &reveal.seen {
            RevealSeen::Nothing => return Badges::Hide(reveal.gone),
            RevealSeen::Reading => return Badges::Hide(READING_AGAIN),
            RevealSeen::Covered => return Badges::Hide(COVERED),
            RevealSeen::NotRanked => return Badges::Hide(NOT_RANKED),
            RevealSeen::NoTiers => return Badges::Hide(NO_TIERS),
            RevealSeen::Tiers(labels) if alone => (&labels.badges, &labels.layout, labels.complete),
            RevealSeen::Ranked(words) if !alone => {
                let Some(set) = &reveal.set else {
                    return Badges::AsTheyAre;
                };
                (&words.badges, &set.0.layout, set.0.complete)
            }
            RevealSeen::Tiers(_) | RevealSeen::Ranked(_) => return Badges::Hide(READING_AGAIN),
        };
        // Without a craft there is no overlay to stay clear of.
        let overlay = match overlay {
            _ if alone => None,
            OverlayAt::Here(rect) => Some(rect),
            OverlayAt::Unknown => return Badges::Hide(NOT_PLACED),
            OverlayAt::Undecided => return Badges::AsTheyAre,
        };
        let Some(scale) = scale else {
            return Badges::AsTheyAre;
        };
        let (Some(scale), false) = (scale, badges.is_empty()) else {
            return Badges::Hide(NOT_PLACED);
        };
        let placed = placed_badges(
            badges,
            layout,
            complete,
            (client.width(), client.height()),
            overlay,
            scale,
        );
        match placed {
            Some(badges) => Badges::Show(Box::new(badges), client),
            None => Badges::Hide(NO_ROOM),
        }
    }

    /// Why the watch reads nothing while guiding with the game's window
    /// looked at, for its `watch: idle (<reason>)` line.
    fn read_idle(&self) -> Option<&'static str> {
        match self.craft.guide_status() {
            None => None,
            Some(GuideStatusView::Active) if self.screen_watch => None,
            Some(GuideStatusView::Active) => Some("screen watch off"),
            Some(_) => Some("guide not active"),
        }
    }
}

enum SaveMsg {
    Save(Value),
    Flush(Sender<()>),
}

/// The saver thread and the way to it.
struct Saver {
    tx: Sender<SaveMsg>,
    thread: JoinHandle<()>,
}

/// The app: built once, shared by the glue as `Arc<App>`.
pub struct App {
    /// The app itself, for the threads it starts (which never keep it alive).
    me: Weak<App>,
    /// Shared with the league refresh's thread, which holds the app weakly.
    shell: Arc<dyn Shell>,
    store: Option<Arc<Store>>,
    state: Mutex<State>,
    saver: Mutex<Option<Saver>>,
    /// The saved hotkey was the game's item copy and was replaced by the
    /// default: [`App::start`] saves the default.
    hotkey_replaced: bool,
    /// The update check and install, behind a lock of their own.
    updater: Updater,
    clock: Box<dyn Clock>,
    tick_every: Option<Duration>,
    /// The way to the ticker thread; dropping it stops the thread.
    ticker: Mutex<Option<Sender<()>>>,
    /// A finished install asked the shell to quit and start the new exe.
    restart_requested: AtomicBool,
    /// The shipped blueprints, loaded once; `None` when they did not load
    /// (then every grab is refused with that reason).
    engine: Option<Engine>,
    /// The screen backend, until [`App::start`] moves it to the watch
    /// thread.
    screen_setup: Mutex<Option<ScreenSetup>>,
    /// A screen backend was given: the overlay and the watch are in play.
    has_screen: bool,
    /// The watch thread, while it runs.
    watch: Mutex<Option<Watch>>,
    /// Keeps the overlay's shell calls in the order their decisions were
    /// made; never taken with the state's lock held.
    overlay_order: Mutex<()>,
    /// [`App::shutdown`] began: a report from the watch, or a league list,
    /// changes nothing.
    stopped: AtomicBool,
    /// Raised after each change of the Settings view's league part, so
    /// [`App::emit_app_settings`] sends the newest view last (as the
    /// updater's own number does for its part).
    settings_seq: AtomicU64,
    /// The fractured-base refusals the last view carried, as their
    /// `diag.log` lines: a view logs only those the one before it did not
    /// carry, so each refusal is one line, not one per view.
    base_refusals: Mutex<Vec<String>>,
}

impl App {
    /// [`App::with_updates`] with the default [`UpdateSetup`]: no transport,
    /// so a check ends failed without a request and an install is refused.
    pub fn new(config: AppConfig) -> Arc<App> {
        App::with_updates(config, UpdateSetup::default())
    }

    /// Builds the app: reads the saved settings, makes the updater and
    /// starts the saver. Registers nothing, reads no clipboard, emits
    /// nothing and checks nothing until [`App::start`].
    pub fn with_updates(config: AppConfig, updates: UpdateSetup) -> Arc<App> {
        let AppConfig {
            store,
            shell,
            screen,
        } = config;
        let UpdateSetup {
            config: update_config,
            product,
            clock,
            tick_every,
        } = updates;
        let updater = Updater::new(
            product,
            Version::of_package(env!("CARGO_PKG_VERSION")),
            update_config,
        );

        let mut status: Option<Status> = None;
        let mut hotkey_status: Option<StatusLine> = None;
        let mut notes: Vec<String> = Vec::new();
        let mut set_status = |line: StatusLine, about_hotkey: bool, notes: &mut Vec<String>| {
            notes.push(line.text.clone());
            // An error outranks an earlier note.
            if status
                .as_ref()
                .is_none_or(|s| line.kind == StatusKind::Error || s.line.kind != StatusKind::Error)
            {
                status = Some(Status { line, about_hotkey });
            }
        };
        let mut hotkey = DEFAULT_HOTKEY.to_string();
        let mut hotkey_replaced = false;
        let mut check_updates = false;
        let mut blocked_currencies = Vec::new();
        let mut overlay_position = OverlayPosition::default();
        let mut screen_watch = true;
        let mut reveal_overlay = true;
        let mut reveal_without_craft = false;
        let mut theme = Theme::default();
        let mut trade_league = load_league(None);
        let mut show_cost = false;
        let store = match store {
            Ok(s) => Some(Arc::new(s)),
            Err(e) => {
                set_status(
                    StatusLine::error(format!(
                        "Settings are not saved: {e}. Set {} to another folder.",
                        crate::store::DIR_ENV
                    )),
                    false,
                    &mut notes,
                );
                None
            }
        };
        if let Some(store) = &store {
            match store.load_settings() {
                Ok(None) => {}
                Ok(Some(saved)) => {
                    // Any value but `true` leaves it off.
                    check_updates =
                        saved.get(CHECK_UPDATES_KEY).and_then(Value::as_bool) == Some(true);
                    if let Some(h) = saved.get("hotkey").and_then(Value::as_str) {
                        let h = h.trim();
                        if is_game_item_copy(h) {
                            let line = StatusLine::info(format!(
                                "The saved hotkey {h} is the game's own item copy, so the hotkey is {DEFAULT_HOTKEY} again."
                            ));
                            hotkey_status = Some(line.clone());
                            hotkey_replaced = true;
                            set_status(line, true, &mut notes);
                        } else if !h.is_empty() {
                            hotkey = h.to_string();
                        }
                    }
                    overlay_position = load_overlay_position(saved.get(OVERLAY_POSITION_KEY));
                    screen_watch = load_screen_watch(saved.get(SCREEN_WATCH_KEY));
                    reveal_overlay = load_reveal_overlay(saved.get(REVEAL_OVERLAY_KEY));
                    reveal_without_craft =
                        load_reveal_without_craft(saved.get(REVEAL_WITHOUT_CRAFT_KEY));
                    theme = load_theme(saved.get(THEME_KEY));
                    trade_league = load_league(saved.get(TRADE_LEAGUE_KEY));
                    show_cost = load_show_cost(saved.get(SHOW_COST_KEY));
                    let (ids, dropped) = load_blocked(saved.get(BLOCKED_CURRENCIES_KEY));
                    blocked_currencies = ids;
                    if dropped > 0 {
                        set_status(
                            StatusLine::info(format!(
                                "Dropped {dropped} saved blocked currenc{} that {} not valid.",
                                if dropped == 1 { "y" } else { "ies" },
                                if dropped == 1 { "was" } else { "were" }
                            )),
                            false,
                            &mut notes,
                        );
                    }
                }
                Err(e) => set_status(
                    StatusLine::error(format!("The saved settings could not be read: {e}.")),
                    false,
                    &mut notes,
                ),
            }
        }

        let engine = match Engine::shipped() {
            Ok(engine) => Some(engine),
            Err(errors) => {
                set_status(
                    StatusLine::error(format!(
                        "The shipped blueprints did not load ({} error{}), so no craft can be planned.",
                        errors.len(),
                        if errors.len() == 1 { "" } else { "s" }
                    )),
                    false,
                    &mut notes,
                );
                None
            }
        };

        let saver = store.as_ref().map(|s| start_saver(Arc::clone(s)));
        let has_screen = screen.is_some();
        let app = Arc::new_cyclic(|me| App {
            me: me.clone(),
            shell: Arc::from(shell),
            store,
            state: Mutex::new(State {
                hotkey,
                hotkey_status,
                grab: None,
                status,
                check_updates,
                blocked_currencies,
                overlay_position,
                screen_watch,
                reveal_overlay,
                reveal_without_craft,
                theme,
                craft: Craft::default(),
                screen: ScreenState {
                    has_screen,
                    ..ScreenState::default()
                },
                trade: Trade::default(),
                trade_line: None,
                trade_league,
                trade_leagues: None,
                leagues_refreshing: false,
                league_note: None,
                show_cost,
                prices: PriceState::NotAsked,
            }),
            saver: Mutex::new(saver),
            hotkey_replaced,
            updater,
            clock,
            tick_every,
            ticker: Mutex::new(None),
            restart_requested: AtomicBool::new(false),
            engine,
            has_screen,
            screen_setup: Mutex::new(screen),
            watch: Mutex::new(None),
            overlay_order: Mutex::new(()),
            stopped: AtomicBool::new(false),
            settings_seq: AtomicU64::new(0),
            base_refusals: Mutex::new(Vec::new()),
        });
        for n in notes {
            app.diag(&format!("settings: {n}"));
        }
        app
    }

    /// Writes the start line, registers the hotkey, starts the watch thread
    /// (with a screen backend, after its `watch: idle (not guiding)`, or with
    /// `watch: reveal window only (no craft)` when it looks without a craft), with
    /// `show_cost` on sends this open's one price request, sends the first
    /// view, starts the update ticker and, with `check_updates` on, the first
    /// automatic check. Reads no clipboard.
    pub fn start(&self) {
        self.diag(&format!(
            "start: crafting-helper {}; store {}",
            env!("CARGO_PKG_VERSION"),
            self.store
                .as_ref()
                .map(|s| s.dir().display().to_string())
                .unwrap_or_else(|| "none".to_string())
        ));
        let hotkey = self.lock().hotkey.clone();
        if let Err(e) = self.shell.register_hotkey(&hotkey) {
            let base = self.hotkey_refused(&hotkey, &e);
            let mut st = self.lock();
            st.status = Some(Status {
                line: StatusLine::error(format!("{base} Choose another one in Settings.")),
                about_hotkey: true,
            });
            st.hotkey_status = Some(StatusLine::error(format!("{base} Choose another one.")));
        } else {
            self.diag(&format!("hotkey {hotkey} registered"));
        }
        if self.hotkey_replaced {
            let st = self.lock();
            self.save(&st);
        }
        // The watch's first state, said once before any craft (the state
        // starts on it, so the end of a craft says it again, not a tick).
        if self.has_screen && !self.lock().looks_alone() {
            self.diag(&idle_line(NOT_GUIDING));
        }
        self.start_watch();
        self.start_prices();
        self.emit();
        self.start_ticker();
        self.tick_updates(self.clock.now_ms());
    }

    /// The view now. A target the fractured-base note could not build or
    /// plan a base for writes one `diag.log` line, the first view that
    /// carries it.
    pub fn get_view(&self) -> View {
        let newer = self.updater.newer().map(|v| v.to_string());
        let mut refusals = Vec::new();
        let view = {
            let mut st = self.lock();
            if st.trade.selection().open {
                st.ask_starts(self.engine.as_ref());
            }
            view_of(&st, self.engine.as_ref(), newer, &mut refusals)
        };
        let new: Vec<String> = {
            let mut last = self
                .base_refusals
                .lock()
                .unwrap_or_else(|p| p.into_inner());
            let new = refusals
                .iter()
                .filter(|line| !last.contains(line))
                .cloned()
                .collect();
            *last = refusals;
            new
        };
        for line in new {
            self.diag(&line);
        }
        view
    }

    /// A test's builder for the fractured-base note's bases, in place of
    /// `ch_engine::fractured_base_item`: how a test sees a base that cannot
    /// be built, or that the engine refuses. Not for the shell.
    #[doc(hidden)]
    pub fn set_fractured_base_builder(&self, build: ch_engine::BaseBuilder) {
        self.lock().craft.base_builder = Some(build);
    }

    /// While set, the reveal window's options are refused with this instead
    /// of ranked: how a test sees a refusal, since no item that reaches a
    /// reveal step is known to cause one. Not for the shell.
    #[doc(hidden)]
    pub fn set_reveal_refusal(&self, refusal: Option<GuideError>) {
        self.lock().screen.reveal.refusal = refusal;
    }

    /// The global hotkey was pressed: reads the clipboard once and grabs
    /// its text. A refusal beeps.
    pub fn hotkey_pressed(&self) {
        let checked = match self.shell.read_clipboard() {
            Ok(text) => grab::check(text.as_deref(), GrabSource::Shortcut),
            Err(e) => Err(Refusal::Unreadable(e)),
        };
        self.take_grab(checked, GrabSource::Shortcut);
    }

    /// `grab_text`: the text the main window's paste event carried. Reads
    /// no clipboard, and a refusal does not beep (the window is in front).
    pub fn grab_text(&self, text: Option<&str>) -> View {
        self.take_grab(grab::check(text, GrabSource::Paste), GrabSource::Paste);
        self.get_view()
    }

    // -- the overlay and the watch (see `crate::overlay`, `crate::screen`) ---

    /// With manual ticks ([`ScreenSetup::manual`]): one tick of the watch
    /// thread now, waited for (up to [`TICK_WAIT`]) with no lock of the app
    /// held. Does nothing on the thread's own clock, without a screen
    /// backend or after the shutdown. For the tests and the fixtures; no IPC
    /// command calls it.
    pub fn tick_watch(&self) {
        let tx = {
            let watch = self.watch.lock().unwrap_or_else(|p| p.into_inner());
            match watch.as_ref() {
                Some(w) if w.manual => w.tx.clone(),
                _ => return,
            }
        };
        let (ack, done) = mpsc::channel();
        if tx.send(WatchMsg::Tick(ack)).is_ok() {
            let _ = done.recv_timeout(TICK_WAIT);
        }
    }

    /// A report of the watch thread, for demand `generation` (see
    /// [`crate::screen`]). Nothing after the shutdown began.
    pub(crate) fn watch_report(&self, generation: u64, report: Report) {
        if self.stopped.load(Ordering::Acquire) {
            return;
        }
        match report {
            Report::Window(window) => self.window_report(generation, window),
            Report::Ocr(ready) => self.ocr_report(generation, ready),
            Report::Read {
                seen,
                detail,
                off_the_line,
                confirmed,
            } => {
                let line = seen.diag_line(detail.as_ref());
                let seen = (!off_the_line).then_some(seen);
                self.read_report(generation, line, seen, confirmed);
            }
            Report::Reveal(report) => self.reveal_report(generation, report),
            Report::Copied(copied) => self.copied_report(generation, copied),
            Report::ReadFailed(failure) => self.read_failure(generation, failure),
            Report::Minute {
                counts,
                busy_ms,
                left_out,
                looks,
            } => {
                // The looks of a craft that ended since are said all the same;
                // without a craft a minute with none is not.
                let looked = looks.as_ref().is_some_and(LookCounts::any);
                if looked || self.lock().guiding() {
                    let looks = looks.map_or_else(String::new, |l| l.diag_part());
                    let left_out = match left_out {
                        0 => String::new(),
                        n => format!(", {n} reads left out text below the tooltip"),
                    };
                    self.diag(&format!(
                        "watch: minute: {} copies, {} tooltips, {} OCR reads, busy {busy_ms} ms{left_out}{looks}",
                        counts.copies, counts.tooltips, counts.ocr_reads
                    ));
                }
            }
        }
    }

    /// The watch line the views carry now.
    fn watch_now(&self) -> Option<WatchLineView> {
        watch_line_view(&self.lock())
    }

    /// A read or OCR call failed: logged once until a call succeeds, and
    /// the watch line says the screen cannot be read and to grab the item,
    /// so a watch that never reads does not say it is watching. A craft's that
    /// ended since says nothing of the looks without one.
    fn read_failure(&self, generation: u64, failure: WatchFailure) {
        let before = self.watch_now();
        let first = {
            let mut st = self.lock();
            if st.looks_alone() && !st.takes(generation) {
                return;
            }
            let first = st.screen.read_failed.is_none();
            st.screen.read_failed = Some(failure.call.clone());
            // What the reveal window shows now is not known.
            st.screen.reveal.lose(NOT_READ);
            first
        };
        if first {
            self.diag(&format!(
                "error: watch: {} failed: {}",
                failure.call, failure.error
            ));
        }
        if self.sync_screen() || self.watch_now() != before {
            self.emit();
        }
    }

    /// Whether the OCR reads English: said once, and a refusal stops the
    /// reads (the next demand says not to read).
    fn ocr_report(&self, generation: u64, ready: Result<OcrReadiness, WatchFailure>) {
        let (line, changed) = {
            let mut st = self.lock();
            let was = st.screen.ocr;
            let line = match ready {
                Ok(OcrReadiness::Ready { language }) => {
                    st.screen.read_failed = None;
                    st.screen.ocr = Some(true);
                    format!("watch: on (OCR {language})")
                }
                Ok(OcrReadiness::NoEnglish) => {
                    st.screen.read_failed = None;
                    st.screen.ocr = Some(false);
                    "watch: refused: no English OCR".to_string()
                }
                Err(f) => {
                    drop(st);
                    self.read_failure(generation, f);
                    return;
                }
            };
            let changed = was != st.screen.ocr;
            (line, changed)
        };
        if changed {
            self.diag(&line);
            self.screen_changed();
            self.emit();
        }
    }

    /// A read of the tooltips, for demand `generation`: its `line` is written
    /// when it is not the last one's, what it saw becomes the watch's state
    /// (`None`: the state and so the watch line stay as they are), and a change
    /// read twice alike is applied to the craft (see `Craft::screen_change`)
    /// unless it is the unexpected change already turned down. Dropped for
    /// another generation or when the craft is not guiding.
    fn read_report(
        &self,
        generation: u64,
        line: String,
        seen: Option<Seen>,
        confirmed: Option<(Box<Item>, ItemKey)>,
    ) {
        let before = self.watch_now();
        let (lines, kept) = {
            let mut guard = self.lock();
            let st = &mut *guard;
            if st.screen.generation != generation || !st.guiding() {
                return;
            }
            st.screen.read_failed = None;
            let mut lines = Vec::new();
            if st.screen.tooltip_line.as_ref() != Some(&line) {
                lines.push(line.clone());
                st.screen.tooltip_line = Some(line);
            }
            // The tooltip gone tells no more of the bone's work: the grab is
            // still what the line asks for.
            match seen {
                None => {}
                Some(Seen::NoTooltip) if st.screen.seen == Some(Seen::BoneUnclear) => {}
                seen => st.screen.seen = seen,
            }
            let mut kept = None;
            if let Some((item, key)) = confirmed {
                if st.screen.unexpected.as_ref() != Some(&key) {
                    match st.craft.screen_change(self.engine.as_ref(), *item) {
                        ScreenEffect::Kept {
                            result,
                            step,
                            summary,
                        } => {
                            lines.push(format!(
                                "craft: {} at {step} (from the screen)",
                                outcome_name(result)
                            ));
                            lines.extend(outcome_lines(st, self.engine.as_ref()));
                            let pointer = window_pointer(st, self.engine.as_ref());
                            st.status = Some(Status {
                                line: StatusLine::info(format!(
                                    "{}: {summary}. Read from the screen.{pointer}",
                                    outcome_title(result)
                                )),
                                about_hotkey: false,
                            });
                            kept = Some(true);
                        }
                        ScreenEffect::Unexpected { step } => {
                            lines.push(format!("watch: unexpected change at {step} not applied"));
                            st.screen.unexpected = Some(key);
                            st.status = Some(Status {
                                line: StatusLine::error(
                                    "Read from the screen: the item changed in a way the guide did not expect. Grab it to check; the craft is unchanged.",
                                ),
                                about_hotkey: false,
                            });
                            kept = Some(false);
                        }
                        ScreenEffect::Ignored => {}
                    }
                }
            }
            (lines, kept)
        };
        for line in &lines {
            self.diag(line);
        }
        match kept {
            // The item the next step is shown on changed: a new demand.
            Some(true) => {
                self.send_demand(true);
                self.sync_screen();
                self.emit();
            }
            Some(false) => {
                self.sync_screen();
                self.emit();
            }
            None => {
                if self.sync_screen() || self.watch_now() != before {
                    self.emit();
                }
            }
        }
    }

    /// A look without a craft, for demand `generation`: it copied the game's
    /// window, whether or not the copies are all black, or its call failed.
    /// Each failure, and the first of the black copies, is logged once until a
    /// look works, and the Settings window's note follows. Dropped for another
    /// generation or once a craft is guided.
    fn copied_report(&self, generation: u64, copied: Result<bool, WatchFailure>) {
        let line = {
            let mut guard = self.lock();
            let st = &mut *guard;
            if !st.takes(generation) || !st.looks_alone() {
                return;
            }
            match copied {
                Ok(black) => {
                    st.screen.read_failed = None;
                    let new = !std::mem::replace(&mut st.screen.black, black) && black;
                    new.then(|| Seen::Black.diag_line(None))
                }
                Err(failure) => {
                    let WatchFailure { call, error } = failure;
                    let line = format!("error: watch: {call} failed: {error}");
                    // What the reveal window shows now is not known.
                    st.screen.reveal.lose(NOT_READ);
                    let new = st.screen.read_failed.replace(call).is_none();
                    new.then_some(line)
                }
            }
        };
        if let Some(line) = line {
            self.diag(&line);
        }
        if self.sync_screen() {
            self.emit();
        }
    }

    /// What a look for the reveal window changed, for demand `generation`;
    /// dropped for another generation or once the step is no reveal, or, for a
    /// look without a craft, once one is guided. A new set is ranked before
    /// anything is said of it, and one read without a craft never; then the
    /// badges follow, with no lock held.
    fn reveal_report(&self, generation: u64, report: RevealReport) {
        let before = self.watch_now();
        let mut lines = Vec::new();
        let mut rank = false;
        {
            let mut guard = self.lock();
            let st = &mut *guard;
            let alone = st.looks_alone();
            if !st.takes(generation) || !(alone || st.reveal_wanted()) {
                return;
            }
            let reveal = &mut st.screen.reveal;
            if !matches!(report, RevealReport::Looks(_)) {
                // The call worked.
                st.screen.read_failed = None;
            }
            let there = matches!(
                report,
                RevealReport::Reading
                    | RevealReport::Blank
                    | RevealReport::Covered
                    | RevealReport::UnderLabels(_)
                    | RevealReport::Set(..)
                    | RevealReport::Tiers(_)
            );
            if there && !std::mem::replace(&mut reveal.found, true) {
                lines.push("reveal: window found".to_string());
            }
            if !matches!(report, RevealReport::Looks(_) | RevealReport::Blank) {
                reveal.blank = false;
            }
            match report {
                RevealReport::Looks(looks) => {
                    if reveal.looks.replace(looks) != Some(looks) {
                        lines.push(looks.diag_line().to_string());
                    }
                }
                RevealReport::Unsettled(unsettled) => {
                    if !std::mem::replace(&mut reveal.unsettled, true) {
                        lines.push(unsettled.diag_line());
                    }
                }
                RevealReport::Reading => {
                    reveal.seen = RevealSeen::Reading;
                    reveal.read_again();
                }
                RevealReport::Blank => {
                    reveal.seen = RevealSeen::Reading;
                    reveal.read_again();
                    if !std::mem::replace(&mut reveal.blank, true) {
                        lines.push("reveal: options without text".to_string());
                    }
                }
                RevealReport::Covered => {
                    reveal.read_again();
                    reveal.seen = RevealSeen::Covered;
                }
                RevealReport::UnderLabels(options) => {
                    if options.iter().any(|k| !reveal.under_labels.contains(k)) {
                        lines.push(under_labels_diag(&options));
                        reveal.under_labels.extend(options);
                    }
                }
                RevealReport::Set(set, offered, under_labels) => {
                    // Another set is said, and its answer with it, though its
                    // tiers may be the last one's.
                    let read = (set.reads.clone(), set.complete);
                    if reveal.said.as_ref() != Some(&read) {
                        lines.push(options_diag(&set, &under_labels));
                        reveal.said = Some(read);
                        reveal.pick_line = None;
                        reveal.refusals.clear();
                    }
                    reveal.set = Some(Box::new((*set, offered)));
                    rank = true;
                }
                RevealReport::Tiers(tiers) => {
                    let TiersOnly {
                        read,
                        lines: said,
                        labels,
                    } = *tiers;
                    if reveal.said_alone.as_ref() != Some(&read) {
                        lines.extend(said);
                        reveal.said_alone = Some(read);
                    }
                    reveal.seen = labels.map_or(RevealSeen::NoTiers, RevealSeen::Tiers);
                }
                RevealReport::Moved(layout) => match (&mut reveal.seen, &mut reveal.set) {
                    (RevealSeen::Tiers(labels), _) => labels.layout = layout,
                    (_, Some(set)) => set.0.layout = layout,
                    _ => {}
                },
                RevealReport::Gone => {
                    if reveal.found {
                        lines.push("reveal: window gone".to_string());
                    }
                    reveal.lose(WINDOW_GONE);
                }
                RevealReport::NotRead => reveal.lose(NOT_READ),
            }
        }
        for line in &lines {
            self.diag(line);
        }
        if rank {
            self.rank_reveal();
        }
        if self.sync_screen() || self.watch_now() != before {
            self.emit();
        }
    }

    /// Ranks the set confirmed last with the costs of now, on copies and with
    /// no lock held, and puts the answer into words: applied only while the
    /// demand's generation and the set are still those it was begun with, and
    /// no other ranking was begun since. A set the engine refuses to rank is
    /// kept, and the watch line says so. Called from the watch thread for a new
    /// set, and from whoever changed the costs. The caller brings the badges in
    /// line and sends the view.
    fn rank_reveal(&self) {
        let Some(engine) = self.engine.as_ref() else {
            return;
        };
        let (generation, ticket, guide, item, set, costing, refusal) = {
            let mut guard = self.lock();
            let st = &mut *guard;
            if !st.reveal_wanted() {
                return;
            }
            let (Some(set), Some((guide, item))) =
                (st.screen.reveal.set.clone(), st.craft.reveal_copy())
            else {
                return;
            };
            st.screen.reveal.ticket += 1;
            let costing = st.show_cost.then(|| Costing::new(st.prices.read()));
            let ticket = st.screen.reveal.ticket;
            let refusal = st.screen.reveal.refusal.clone();
            let generation = st.screen.generation;
            (generation, ticket, guide, item, set, costing, refusal)
        };
        let (read, offered) = &*set;
        let ranked = match refusal {
            Some(refusal) => Err(refusal),
            None => engine.reveal_pick(&guide, &item, offered, |route| {
                per_item_cost(route, costing.as_ref())
            }),
        };
        let answer = ranked.map(|pick| {
            reveal_words(
                &read.reads,
                &pick,
                |offer| mod_text_of(&item, &offer.mod_id),
                |cost| {
                    let carried = costing.as_ref()?.carried(cost)?;
                    Some(carried_words(&carried, false))
                },
                chance_percent,
            )
        });
        let line = {
            let mut guard = self.lock();
            let st = &mut *guard;
            if st.screen.generation != generation
                || st.screen.reveal.ticket != ticket
                || !st.reveal_wanted()
            {
                return;
            }
            let reveal = &mut st.screen.reveal;
            match answer {
                Ok(words) => {
                    let line = words.diag.clone();
                    let new = reveal.pick_line.as_ref() != Some(&line);
                    reveal.pick_line = Some(line.clone());
                    reveal.seen = RevealSeen::Ranked(words);
                    new.then_some(line)
                }
                Err(e) => {
                    reveal.seen = RevealSeen::NotRanked;
                    // An answer that comes after it is said again.
                    reveal.pick_line = None;
                    // The error's own words may name the item's modifiers.
                    let why = match e {
                        GuideError::NotActive { .. } => "the guide is not active",
                        GuideError::StepNotTakeable { .. } => "the step cannot be taken",
                        GuideError::Rejected { .. } => "the item is not the guide's",
                        _ => "the guide refused",
                    };
                    let new = !reveal.refusals.contains(&why);
                    if new {
                        reveal.refusals.push(why);
                    }
                    new.then(|| format!("error: reveal: the options were not ranked: {why}"))
                }
            }
        };
        if let Some(line) = line {
            self.diag(&line);
        }
    }

    /// The badges shown now, notches included, in the game's client: what the
    /// next look for the reveal window ignores.
    pub(crate) fn reveal_badges(&self) -> Vec<RevealRect> {
        let st = self.lock();
        let badges = st.screen.reveal.badges.as_ref();
        badges.map_or_else(Vec::new, |b| b.covers.clone())
    }

    /// The watch thread's look at the game's window, for demand
    /// `generation`: applied while that is the current demand and what it
    /// watches still is to be watched; then the overlay and the badges follow,
    /// with no lock held.
    fn window_report(&self, generation: u64, window: Result<GameWindow, WatchFailure>) {
        let before = self.watch_now();
        let failure = {
            let mut st = self.lock();
            if !st.takes(generation) {
                return;
            }
            let (game, failure) = match window {
                Ok(GameWindow::InFront { client, .. }) => (Game::InFront(client), None),
                Ok(GameWindow::NotInFront) => (Game::NotInFront, None),
                Ok(GameWindow::Minimized) => (Game::Minimized, None),
                Err(f) => (Game::Failed, Some(f)),
            };
            // Out of front the reveal window is not looked at; in a client of
            // another size it stands elsewhere.
            match (st.screen.game, game) {
                (Game::InFront(a), Game::InFront(b))
                    if (a.width(), a.height()) != (b.width(), b.height()) =>
                {
                    st.screen.reveal.read_again();
                }
                (_, Game::InFront(_)) => {}
                _ => st.screen.reveal.lose(WINDOW_GONE),
            }
            st.screen.game = game;
            // Logged once until a call succeeds.
            let first = failure.is_some() && st.screen.window_failed.is_none();
            st.screen.window_failed = failure.as_ref().map(|f| f.call.clone());
            failure.filter(|_| first)
        };
        if let Some(f) = failure {
            self.diag(&format!("error: watch: {} failed: {}", f.call, f.error));
        }
        if self.sync_screen() || self.watch_now() != before {
            self.emit();
        }
    }

    /// Starts the watch thread over the screen backend and sends it the
    /// first demand. Nothing without a backend.
    fn start_watch(&self) {
        let setup = self
            .screen_setup
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .take();
        let Some(setup) = setup else {
            return;
        };
        self.watch_started(screen::spawn(self.me.clone(), setup));
    }

    /// Keeps the watch thread, or that there is none ([`alone_note`] says so),
    /// and sends the first demand.
    fn watch_started(&self, spawned: std::io::Result<Watch>) {
        match spawned {
            Ok(watch) => *self.watch.lock().unwrap_or_else(|p| p.into_inner()) = Some(watch),
            Err(e) => {
                self.lock().screen.no_thread = true;
                self.diag(&format!("error: the watch thread did not start: {e}"));
            }
        }
        self.send_demand(false);
    }

    /// After a change that may move the craft in or out of guiding, change
    /// what to watch or whether to read, or move the overlay: tells the watch thread and
    /// brings the overlay in line. The caller sends the view after.
    fn screen_changed(&self) {
        self.send_demand(false);
        self.sync_screen();
    }

    /// After a grab or a craft command: as [`App::screen_changed`], with a
    /// new generation whatever changed, so a read in flight is dropped and
    /// the thread matches against the item the step is shown on now. The looks
    /// without a craft depend on none of it and go on.
    fn screen_moved(&self) {
        self.send_demand(true);
        self.sync_screen();
    }

    /// Sends the watch thread the demand when it changed, or with `force`,
    /// never waiting; a new demand has a new generation, and with `force`
    /// the watch's last read and an unexpected change turned down are
    /// forgotten. What the reveal window showed is forgotten with either, and
    /// read again when it is still looked for. Without a craft, `force` alone
    /// sends nothing while the reveal window is looked for: no item and no step
    /// is matched against. A craft that starts or stops guiding, and the looks
    /// without one, forget the game's window, the
    /// reads and a failed call, so what comes next starts from a fresh look
    /// (and a call that still fails is said and logged again).
    fn send_demand(&self, force: bool) {
        let (demand, line) = {
            let mut st = self.lock();
            let watching = st.watching();
            let turned = st.watched() != Some(watching);
            if turned || !watching.any() {
                st.screen.game = Game::Unknown;
                st.screen.window_failed = None;
                st.screen.read_failed = None;
                st.screen.black = false;
                st.screen.seen = None;
                st.screen.unexpected = None;
                st.screen.read_line = None;
                st.screen.tooltip_line = None;
            }
            if turned && watching == Watching::Craft {
                // As after no watch at all: a craft's log names the game's
                // window itself.
                st.screen.watch_line = idle_line(NOT_GUIDING);
            }
            let alone = watching == Watching::RevealAlone;
            let read = alone || st.reads();
            let reveal = alone || st.reveal_wanted();
            if (!force || alone) && st.screen.demand == Some((watching, read, reveal)) {
                return;
            }
            st.screen.demand = Some((watching, read, reveal));
            st.screen.generation += 1;
            if reveal && !turned {
                st.screen.reveal.read_again();
            } else {
                // What the one case saw is not said in the other.
                let why = if reveal { READING_AGAIN } else { WINDOW_GONE };
                st.screen.reveal.lose(why);
                st.screen.reveal.looks = None;
            }
            if force {
                st.screen.seen = None;
                st.screen.unexpected = None;
            }
            // Written before the thread can say what it saw.
            let line = (alone && turned).then(|| {
                st.screen.watch_line = REVEAL_ALONE.to_string();
                REVEAL_ALONE
            });
            let demand = Demand {
                generation: st.screen.generation,
                watching,
                read,
                reveal,
                item: if read && !alone {
                    st.craft.step_item().cloned().map(Box::new)
                } else {
                    None
                },
                step: if read && !alone {
                    st.craft.step_change(self.engine.as_ref())
                } else {
                    StepChange::default()
                },
            };
            (demand, line)
        };
        if let Some(line) = line {
            self.diag(line);
        }
        let watch = self.watch.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(w) = watch.as_ref() {
            let _ = w.tx.send(WatchMsg::Demand(demand));
        }
    }

    /// Brings the overlay window and the watch's state line in line with the
    /// state: the line when it changed, the placement when the position,
    /// the client area or the overlay's size changed, then the show or hide.
    /// Decided under the state's lock and carried out after it, in order
    /// (under `overlay_order`). The reveal badges follow in the same way, after
    /// the overlay they keep clear of, and the Settings window hears of a new
    /// note on the looks without a craft. True when the overlay's visibility or
    /// the badges changed (the views carry both). Nothing without a screen
    /// backend.
    fn sync_screen(&self) -> bool {
        if !self.has_screen || self.stopped.load(Ordering::Acquire) {
            return false;
        }
        // Read with no lock of the app held, `overlay_order` included.
        let (size, scale) = {
            let (overlay, reveal) = {
                let st = self.lock();
                (st.overlay_wanted(), st.reveal_client())
            };
            (
                overlay.then(|| self.shell.overlay_size()),
                reveal.map(|client| self.shell.reveal_scale(client).and_then(scale_percent)),
            )
        };
        let order = self.overlay_order.lock().unwrap_or_else(|p| p.into_inner());
        let mut lines: Vec<String> = Vec::new();
        let (place, show, reveal, noted) = {
            let mut guard = self.lock();
            let st = &mut *guard;
            if let Some(line) = watch_line(st) {
                if line != st.screen.watch_line {
                    lines.push(line.clone());
                    st.screen.watch_line = line;
                }
            }
            match st.read_idle().map(idle_line) {
                Some(line) => {
                    if st.screen.read_line.as_ref() != Some(&line) {
                        lines.push(line.clone());
                        st.screen.read_line = Some(line);
                    }
                }
                None => st.screen.read_line = None,
            }
            let mut place = None;
            let mut show_now = st.overlay_wanted();
            if let (true, Game::InFront(client)) = (show_now, st.screen.game) {
                match &size {
                    // It came to the front between the two locks: shown once
                    // its place is known, at the next sync.
                    None => show_now = st.screen.shown,
                    Some(Ok(size)) => {
                        st.screen.size_failed = false;
                        let key = (st.overlay_position, client, *size);
                        if st.screen.placed != Some(key) {
                            st.screen.placed = Some(key);
                            place = Some(overlay_origin(st.overlay_position, client, *size));
                            lines.push(format!("overlay: placed {}", st.overlay_position.name()));
                        }
                    }
                    // Shown where it is, said once.
                    Some(Err(e)) => {
                        if !st.screen.size_failed {
                            st.screen.size_failed = true;
                            lines.push(format!("error: overlay: its size is unknown: {e}"));
                        }
                    }
                }
            }
            let show = (show_now != st.screen.shown).then_some(show_now);
            if let Some(shown) = show {
                st.screen.shown = shown;
                lines.push(if shown {
                    "overlay: shown".to_string()
                } else {
                    let why = if st.guiding() {
                        NOT_IN_FRONT
                    } else {
                        NOT_GUIDING
                    };
                    format!("overlay: hidden ({why})")
                });
            }
            let reveal = sync_reveal(st, &size, scale, &mut lines);
            let note = alone_note(st);
            let noted = st.screen.note != note;
            st.screen.note = note;
            (place, show, reveal, noted)
        };
        for line in &lines {
            self.diag(line);
        }
        if let Some((x, y)) = place {
            self.shell.place_overlay(x, y);
        }
        if let Some(shown) = show {
            self.shell.set_overlay_visible(shown);
        }
        if reveal.show == Some(false) {
            self.shell.set_reveal_visible(false);
        }
        if let Some((x, y, width, height)) = reveal.place {
            self.shell.place_reveal(x, y, width, height);
        }
        if reveal.show == Some(true) {
            self.shell.set_reveal_visible(true);
        }
        drop(order);
        if noted {
            self.settings_seq.fetch_add(1, Ordering::AcqRel);
            self.emit_app_settings();
        }
        show.is_some() || reveal.changed
    }

    /// `set_hotkey`: registers `hotkey` in place of the current one. An
    /// empty key and the game's Ctrl+Alt+C are refused before the shell is
    /// asked; when the shell refuses, the current one stays (registered and
    /// saved). `hotkey_status` says what happened. Sends both views.
    pub fn set_hotkey(&self, hotkey: &str) -> SettingsView {
        let hotkey = hotkey.trim().to_string();
        let result = if hotkey.is_empty() {
            Err(HotkeyError::Invalid("no hotkey was given".to_string()))
        } else if is_game_item_copy(&hotkey) {
            self.diag(&format!(
                "hotkey {hotkey} refused: it is the game's item copy"
            ));
            let mut st = self.lock();
            st.hotkey_status = Some(StatusLine::error(format!(
                "{hotkey} is the game's own item copy, so it cannot be the hotkey. The hotkey is still {}.",
                st.hotkey
            )));
            drop(st);
            return self.settings_changed();
        } else {
            self.shell.register_hotkey(&hotkey)
        };
        match result {
            Ok(()) => {
                self.diag(&format!("hotkey {hotkey} registered"));
                let mut st = self.lock();
                st.hotkey = hotkey.clone();
                st.hotkey_status = Some(StatusLine::info(format!("The hotkey is now {hotkey}.")));
                if st.status.as_ref().is_some_and(|s| s.about_hotkey) {
                    st.status = None;
                }
                self.save(&st);
            }
            Err(e) => {
                let base = self.hotkey_refused(&hotkey, &e);
                let mut st = self.lock();
                let line = format!("{base} The hotkey is still {}.", st.hotkey);
                st.hotkey_status = Some(StatusLine::error(line));
            }
        }
        self.settings_changed()
    }

    // -- the Settings window and the update check and install (ep-update) -----

    /// `get_app_settings`: what the Settings window shows.
    pub fn get_app_settings(&self) -> SettingsView {
        let (
            theme,
            on,
            hotkey,
            hotkey_status,
            blocked_currencies,
            overlay_position,
            (screen_watch, reveal_overlay, reveal_without_craft, reveal_without_craft_note),
            trade,
            cost,
        ) = {
            let st = self.lock();
            (
                st.theme,
                st.check_updates,
                st.hotkey.clone(),
                st.hotkey_status.clone(),
                st.blocked_currencies.clone(),
                st.overlay_position,
                (
                    st.screen_watch,
                    st.reveal_overlay,
                    st.reveal_without_craft,
                    alone_note(&st),
                ),
                (
                    st.trade_league.clone(),
                    league::offered(st.trade_leagues.as_deref(), &st.trade_league),
                    st.leagues_refreshing,
                    settings_league_note(&st),
                ),
                (
                    st.show_cost,
                    // Turned on in this run: nothing was asked at this open.
                    (st.show_cost && st.prices == PriceState::NotAsked)
                        .then(|| SHOW_COST_NOTE.to_string()),
                ),
            )
        };
        let (trade_league, trade_leagues, trade_leagues_refreshing, trade_league_note) = trade;
        let (show_cost, show_cost_note) = cost;
        SettingsView {
            updates: self.updater.view(on),
            theme,
            hotkey,
            hotkey_status,
            blocked_currencies,
            overlay_position,
            screen_watch,
            reveal_overlay,
            reveal_without_craft,
            reveal_without_craft_note,
            trade_league,
            trade_leagues,
            trade_leagues_refreshing,
            trade_league_note,
            show_cost,
            show_cost_note,
        }
    }

    /// `get_catalogue`: every crafting item the blocked list may name,
    /// grouped by kind with each group's heading and its entries (id, name)
    /// sorted by name ([`catalogue_groups`]). Both windows ask for it once;
    /// it never changes while the app runs.
    pub fn get_catalogue(&self) -> Vec<CatalogueGroup> {
        catalogue_groups()
    }

    /// `update_settings`: `check_updates`, `blocked_currencies`,
    /// `overlay_position`, `screen_watch`, `reveal_overlay`,
    /// `reveal_without_craft`, `trade_league`, `theme` and `show_cost`, any of them (see [`crate::settings`]). Turning
    /// `show_cost` on sends nothing: the next open asks for prices. Anything else, a value of the wrong
    /// shape, a theme other than `exile` or `claude`, a
    /// blocked id outside the catalogue, an unknown position or a league
    /// that is not a league name, is refused whole with nothing changed (a
    /// refused patch naming the league also says why in the Trade note).
    /// Turning the check on ticks at once, so a first check starts now when
    /// one is due; a new position places the overlay again while it shows.
    /// Never asks for the league list or for prices. Sends both views.
    pub fn update_settings(&self, patch: &Value) -> Result<SettingsView, String> {
        let names_league = patch.get(TRADE_LEAGUE_KEY).is_some();
        let patch = match read_patch(patch) {
            Ok(p) => p,
            Err(reason) => {
                self.diag(&format!("settings refused: {reason}"));
                if names_league {
                    self.lock().league_note =
                        Some(StatusLine::error(format!("League not saved: {reason}.")));
                    self.settings_seq.fetch_add(1, Ordering::AcqRel);
                    self.emit_app_settings();
                }
                return Err(reason);
            }
        };
        let (turned, blocked, moved, watch, reveal, alone, league, themed, cost) = {
            let mut st = self.lock();
            let themed = patch.theme.filter(|t| *t != st.theme);
            if let Some(t) = themed {
                st.theme = t;
            }
            let turned = patch.check_updates.filter(|on| *on != st.check_updates);
            if let Some(on) = turned {
                st.check_updates = on;
            }
            let blocked = patch
                .blocked_currencies
                .filter(|ids| *ids != st.blocked_currencies);
            if let Some(ids) = &blocked {
                st.blocked_currencies = ids.clone();
            }
            let moved = patch.overlay_position.filter(|p| *p != st.overlay_position);
            if let Some(p) = moved {
                st.overlay_position = p;
            }
            let watch = patch.screen_watch.filter(|on| *on != st.screen_watch);
            if let Some(on) = watch {
                st.screen_watch = on;
            }
            let reveal = patch.reveal_overlay.filter(|on| *on != st.reveal_overlay);
            if let Some(on) = reveal {
                st.reveal_overlay = on;
            }
            let alone = patch
                .reveal_without_craft
                .filter(|on| *on != st.reveal_without_craft);
            if let Some(on) = alone {
                st.reveal_without_craft = on;
            }
            let cost = patch.show_cost.filter(|on| *on != st.show_cost);
            if let Some(on) = cost {
                st.show_cost = on;
            }
            let named_league = patch.trade_league.is_some();
            let league = patch.trade_league.filter(|l| *l != st.trade_league);
            if let Some(l) = &league {
                st.trade_league = l.clone();
            }
            if named_league {
                // A league taken clears an earlier refusal's note.
                if st
                    .league_note
                    .as_ref()
                    .is_some_and(|n| n.text.starts_with("League not saved"))
                {
                    st.league_note = None;
                }
            }
            if turned.is_some()
                || blocked.is_some()
                || moved.is_some()
                || watch.is_some()
                || reveal.is_some()
                || alone.is_some()
                || league.is_some()
                || themed.is_some()
                || cost.is_some()
            {
                self.save(&st);
            }
            (
                turned,
                blocked.map(|ids| ids.len()),
                moved,
                watch,
                reveal,
                alone,
                league.is_some(),
                themed,
                cost,
            )
        };
        if let Some(on) = cost {
            self.diag(if on { "cost: on" } else { "cost: off" });
            self.settings_seq.fetch_add(1, Ordering::AcqRel);
            // The options on offer are ranked by cost or by chance.
            self.rank_reveal();
            self.sync_screen();
        }
        if let Some(t) = themed {
            self.diag(&format!("theme: {}", t.name()));
        }
        if league {
            // Logged nowhere: a league's name never reaches the log.
            self.settings_seq.fetch_add(1, Ordering::AcqRel);
        }
        if let Some(p) = moved {
            self.diag(&format!("overlay position: {}", p.name()));
        }
        if let Some(on) = watch {
            self.diag(if on {
                "screen watch: on"
            } else {
                "screen watch: off"
            });
        }
        if let Some(on) = reveal {
            self.diag(if on {
                "reveal overlay: on"
            } else {
                "reveal overlay: off"
            });
        }
        if let Some(on) = alone {
            self.diag(if on {
                "reveal without a craft: on"
            } else {
                "reveal without a craft: off"
            });
        }
        if moved.is_some() || watch.is_some() || reveal.is_some() || alone.is_some() {
            self.screen_changed();
        }
        if let Some(n) = blocked {
            self.diag(&format!(
                "blocked currencies: {n} id{}",
                if n == 1 { "" } else { "s" }
            ));
        }
        if let Some(on) = turned {
            self.diag(turned_line(on));
            self.updater.changed();
        }
        let view = self.settings_changed();
        if turned == Some(true) {
            self.tick_updates(self.clock.now_ms());
        }
        Ok(view)
    }

    /// `check_for_updates`: starts a manual check and returns the view at
    /// once, never waiting for the request. While a check or an install
    /// runs, it starts nothing and returns the view as it is.
    pub fn check_for_updates(&self) -> SettingsView {
        let now = self.clock.now_ms();
        self.run_check(true, self.updater.begin_manual(now));
        self.get_app_settings()
    }

    /// `refresh_trade_leagues`: asks GGG's exchange data for the hour the
    /// price request would ask for, on a thread of its own, and returns the
    /// Settings view at once, marked refreshing. While one runs it starts
    /// nothing and returns the view as it is; a clock before the feed's floor
    /// sends nothing and says why. Reads league names only, never prices.
    /// The only way the league list is asked for, and with `show_cost` off
    /// the only thing that contacts the exchange data.
    pub fn refresh_trade_leagues(&self) -> SettingsView {
        let hour = hour_to_ask(self.shell.utc_now());
        {
            let mut st = self.lock();
            if st.leagues_refreshing {
                drop(st);
                return self.get_app_settings();
            }
            st.leagues_refreshing = true;
            st.league_note = None;
        }
        self.settings_seq.fetch_add(1, Ordering::AcqRel);
        let Some(hour) = hour else {
            self.finish_refresh(Err(CLOCK_REASON.to_string()));
            return self.get_app_settings();
        };
        self.emit_app_settings();
        let shell = Arc::clone(&self.shell);
        let app = self.me.clone();
        let spawned = std::thread::Builder::new()
            .name("ch-trade-leagues".to_string())
            .spawn(move || {
                let answer = shell.fetch_exchange_hour(hour);
                drop(shell);
                // A closed app is not kept alive for its answer.
                if let Some(app) = app.upgrade() {
                    app.finish_refresh(answer);
                }
            });
        if let Err(e) = spawned {
            self.finish_refresh(Err(format!("the request's thread did not start ({e})")));
        }
        self.get_app_settings()
    }

    /// A league refresh ended: the names the offered list lacks are added
    /// to it for this run, or the refusal is noted, keeping the list and the
    /// league; logged, then the Settings window hears it. Never touches the
    /// prices. Dropped once shutdown began.
    fn finish_refresh(&self, answer: Result<Answer, String>) {
        if self.stopped.load(Ordering::Acquire) {
            return;
        }
        let result = answer.and_then(|a| league::read_feed_leagues(a.status, &a.body));
        let line = {
            let mut st = self.lock();
            st.leagues_refreshing = false;
            match &result {
                Ok(list) => {
                    let n = list.leagues.len();
                    let before = league::offered(st.trade_leagues.as_deref(), &st.trade_league);
                    let added = list.leagues.iter().filter(|l| !before.contains(l)).count();
                    let mut names = st.trade_leagues.take().unwrap_or_default();
                    for l in &list.leagues {
                        if !names.contains(l) {
                            names.push(l.clone());
                        }
                    }
                    st.trade_leagues = Some(names);
                    st.league_note = Some(StatusLine::info(refreshed_note(n, added)));
                    format!(
                        "trade: leagues refreshed, {n} league{}, {added} added, {} skipped",
                        if n == 1 { "" } else { "s" },
                        list.skipped
                    )
                }
                Err(why) => {
                    st.league_note = Some(StatusLine::error(format!(
                        "Not refreshed: {why}. The list and your league are unchanged."
                    )));
                    format!("trade: league refresh refused: {why}")
                }
            }
        };
        self.settings_seq.fetch_add(1, Ordering::AcqRel);
        self.diag(&line);
        if result.is_ok() {
            // The new list decides whether the trade panel flags the league.
            self.emit();
        }
        self.emit_app_settings();
    }

    /// The ticker's tick at `now_ms` (the app's clock): with `check_updates`
    /// on, starts an automatic check when one is due. Never installs.
    pub fn tick_updates(&self, now_ms: u64) {
        // With the setting off this reads one bool and does nothing else.
        if self.lock().check_updates {
            self.run_check(false, self.updater.begin_auto(now_ms, true));
        }
    }

    /// `install_update`: starts installing the newer, signed release and
    /// returns the view at once, downloading. Refused, with the reason and
    /// the view unchanged, while a check or an install runs, while
    /// restarting, with no newer version known or for a release that is not
    /// signed. The only way an install starts.
    pub fn install_update(&self) -> Result<SettingsView, String> {
        let events: Arc<dyn InstallEvents> = Arc::new(AppEvents(self.me.clone()));
        self.updater.install(events).map_err(|r| r.reason)?;
        Ok(self.get_app_settings())
    }

    /// `cancel_update`: asks a running install to stop (it then deletes its
    /// partial download and goes back to ready) and returns the view.
    pub fn cancel_update(&self) -> SettingsView {
        self.updater.cancel_install();
        self.get_app_settings()
    }

    /// `open_settings`: the main window's *Settings* button.
    pub fn open_settings(&self) -> Result<(), String> {
        self.shell.open_settings().map_err(|e| {
            self.diag(&format!("error: settings window: {e}"));
            e
        })
    }

    // -- the craft window (see `crate::craft`) -------------------------------

    /// `plan_base`: *Plan without an item*. With a base type, a white item
    /// of it at `item_level` (`None`: the level every tier can roll at)
    /// becomes the planning item, marked as one nobody holds; without one,
    /// only the picker's class and level change. Used again it changes the
    /// base or the level; the targets that still fit are kept, the dropped
    /// ones counted. An unknown class or base type, a level outside 1 to
    /// 100, or a craft in progress refuses it whole. The item is in memory
    /// only, and neither its text nor its base is logged.
    pub fn plan_base(&self, class: &str, base: Option<&str>, item_level: Option<u32>) -> View {
        self.craft_command("Base not planned", |craft, engine, _| {
            craft.plan_base(engine, class, base, item_level)
        })
    }

    /// `set_targets`: the whole target list of the planning item. A
    /// modifier the item cannot roll, or a floor outside the tiers its item
    /// level reaches, refuses the list whole; repeats are dropped.
    pub fn set_targets(&self, targets: &[Target]) -> View {
        self.craft_command("Targets not changed", |craft, engine, settings| {
            craft.set_targets(engine, targets, settings)
        })
    }

    /// `set_craft_blocked`: the effective blocked list for this craft
    /// (catalogue ids only). Never changes `settings.json`.
    pub fn set_craft_blocked(&self, blocked: &[String]) -> View {
        let checked = blocked_list(&Value::from(blocked.to_vec()));
        self.craft_command("Blocked list not changed", |craft, _, settings| {
            craft.set_blocked(checked?, settings)
        })
    }

    /// `set_base_price`: what the planning item's base cost, in Exalted
    /// Orbs, or `None` to clear it: a finite number from 0 up to
    /// `ch_engine::cost::MAX_BASE_PRICE`, else refused. Kept for this craft
    /// in memory until the next grab, never saved; counted in the cost per
    /// finished item. Refused with *Show average cost* off.
    pub fn set_base_price(&self, price: Option<f64>) -> View {
        // With the switch off no cost is shown, so there is nothing to type
        // a base price for.
        let on = self.lock().show_cost;
        self.craft_command("Base price not changed", |craft, _, _| {
            if !on {
                return Err("Show average cost is off in Settings".to_string());
            }
            craft.set_base_price(price)
        })
    }

    /// `choose_route`: previews another applicable route.
    pub fn choose_route(&self, blueprint: &str) -> View {
        self.craft_command("Route not changed", |craft, engine, settings| {
            craft.choose_route(engine, blueprint, settings)
        })
    }

    /// `accept_craft`: starts the guide on the previewed route; refused on
    /// an item nobody holds.
    pub fn accept_craft(&self) -> View {
        let costing = self.costing();
        self.craft_command("Craft not started", |craft, engine, settings| {
            craft.accept(engine, settings, costing.as_ref())
        })
    }

    /// `end_craft`: from guiding, in any status, back to planning on the
    /// latest item; targets and this craft's blocked changes are kept, the
    /// history is cleared.
    pub fn end_craft(&self) -> View {
        self.craft_command("Craft not ended", |craft, _, _| craft.end())
    }

    /// `switch_route`: while guiding with a better route proposed, starts
    /// `blueprint`, one of its alternatives, on the item now; the history is
    /// cleared. With the offer to mark a missed modifier shown, the guide's
    /// own blueprint takes it: the craft's marks switch goes on and the
    /// route is planned again. Refused, the craft unchanged, for anything
    /// else.
    pub fn switch_route(&self, blueprint: &str) -> View {
        let costing = self.costing();
        self.craft_command("Can't switch route", |craft, engine, _| {
            craft.switch_route(engine, blueprint, costing.as_ref())
        })
    }

    /// `keep_route`: dismisses the better route proposed, until the next
    /// windfall, and the offer to mark a missed modifier, until the next
    /// outcome that raises one; the guide is unchanged.
    pub fn keep_route(&self) -> View {
        let costing = self.costing();
        self.craft_command("Can't keep route", |craft, engine, _| {
            craft.keep_route(engine, costing.as_ref())
        })
    }

    /// What the costs read now, with *Show average cost* on.
    fn costing(&self) -> Option<Costing> {
        let st = self.lock();
        st.show_cost.then(|| Costing::new(st.prices.read()))
    }

    /// `open_craft_of_exile`: asks the shell to open the one fixed address,
    /// [`CRAFT_OF_EXILE_URL`], in the default browser. Takes no address.
    pub fn open_craft_of_exile(&self) -> View {
        let line = match self.shell.open_in_browser(CRAFT_OF_EXILE_URL) {
            Ok(()) => {
                self.diag("opened Craft of Exile");
                StatusLine::info("Opened Craft of Exile in your web browser.")
            }
            Err(e) => {
                self.diag(&format!("error: opening Craft of Exile: {e}"));
                StatusLine::error(format!("Craft of Exile could not be opened: {e}."))
            }
        };
        self.lock().status = Some(Status {
            line,
            about_hotkey: false,
        });
        self.emit();
        self.get_view()
    }

    // -- the trade panel (see `crate::trade`) ---------------------------------

    /// `set_trade_search`: the panel's whole selection (open or closed, the
    /// class, base types or any, minimum item level, picks with their floors
    /// and what to search for). A refusal changes nothing, says why in the status line
    /// and logs `trade: refused: <reason>`; something dropped says how many.
    /// Opening the closed panel while the craft plans or guides with a
    /// target fills it from the craft (`crate::trade::Trade::set_with_craft`)
    /// unless the craft is the one the last fill read. Never touches the
    /// craft, opens nothing and sends nothing.
    pub fn set_trade_search(&self, selection: &TradeSelection) -> View {
        let refused = {
            let mut st = self.lock();
            let craft = st.craft.trade_targets(&st.blocked_currencies);
            let line = match st.trade.set_with_craft(selection, craft.as_ref()) {
                Ok(note) => Ok(note.map(StatusLine::info)),
                Err(r) => Err(r),
            };
            match line {
                Ok(Some(line)) => {
                    self.set_trade_status(&mut st, line);
                    None
                }
                Ok(None) => {
                    // Nothing to say: an earlier trade line goes.
                    if st.trade_line.is_some()
                        && st.status.as_ref().map(|s| &s.line) == st.trade_line.as_ref()
                    {
                        st.status = None;
                    }
                    st.trade_line = None;
                    None
                }
                Err(r) => {
                    let line = StatusLine::error(format!("Trade search not changed: {}.", r.text));
                    self.set_trade_status(&mut st, line);
                    Some(r.log)
                }
            }
        };
        if let Some(reason) = refused {
            self.diag(&format!("trade: refused: {reason}"));
        }
        self.emit();
        self.get_view()
    }

    /// `open_trade_search`: asks the shell to open the trade search link the
    /// app builds from its own state (the selection, the league and the
    /// query) in the default browser. Takes no address. Without a link (no
    /// class, base type or pick, or a link over the cap), or with one for
    /// each of several base types, nothing is opened and the status line
    /// says why.
    pub fn open_trade_search(&self) -> View {
        self.open_trade(|trade, league, craft| trade.link(league, craft))
    }

    /// `open_trade_base`: opens the link of one of several base types. `base`
    /// is only compared with the names of the searches the app built itself:
    /// a value that is none of them, or one whose base type cannot take every
    /// pick, opens nothing.
    pub fn open_trade_base(&self, base: &str) -> View {
        self.open_trade(|trade, league, craft| trade.base_link(league, base, craft))
    }

    /// Opens the link `choose` finds in the app's own state, or says why it
    /// finds none.
    fn open_trade(
        &self,
        choose: impl FnOnce(&Trade, &str, Option<&CraftTargets>) -> Result<TradeLink, TradeRefusal>,
    ) -> View {
        let built = {
            let mut st = self.lock();
            st.ask_starts(self.engine.as_ref());
            let craft = st.craft.trade_targets(&st.blocked_currencies);
            choose(&st.trade, &st.trade_league, craft.as_ref())
        };
        let line = match built {
            Err(r) => {
                self.diag(&format!("trade: refused: {}", r.log));
                StatusLine::error(format!("Trade search not opened: {}.", r.text))
            }
            Ok(search) => match self.shell.open_in_browser(&search.link) {
                Ok(()) => {
                    self.diag(&search.log_line());
                    StatusLine::info("Opened the trade search in your browser.")
                }
                Err(e) => {
                    // The error may quote the link; neither the log nor the
                    // status line repeats it.
                    let e = e.replace(&search.link, "the trade search");
                    self.diag(&format!("trade: open failed: {e}"));
                    StatusLine::error(format!("Couldn't open the browser: {e}."))
                }
            },
        };
        {
            let mut st = self.lock();
            self.set_trade_status(&mut st, line);
        }
        self.emit();
        self.get_view()
    }

    /// Sets the status line to a trade panel's line, remembered as one.
    fn set_trade_status(&self, st: &mut State, line: StatusLine) {
        st.trade_line = Some(line.clone());
        st.status = Some(Status {
            line,
            about_hotkey: false,
        });
    }

    /// Runs one craft command on the state: a refusal changes nothing and
    /// says why (`<what>: <reason>.`); either way one `diag.log` line, the
    /// status line and both views.
    fn craft_command(
        &self,
        what: &str,
        command: impl FnOnce(&mut Craft, Option<&Engine>, &[String]) -> CommandResult,
    ) -> View {
        let result = {
            let mut guard = self.lock();
            let st = &mut *guard;
            let result = command(&mut st.craft, self.engine.as_ref(), &st.blocked_currencies);
            let line = match &result {
                Ok(done) => StatusLine::info(done.status.clone()),
                Err(why) => StatusLine::error(format!("{what}: {why}.")),
            };
            st.status = Some(Status {
                line,
                about_hotkey: false,
            });
            result
        };
        match result {
            Ok(done) => self.diag(&done.diag),
            Err(why) => self.diag(&format!("craft: refused: {why}")),
        }
        self.screen_moved();
        self.emit();
        self.get_view()
    }

    /// A finished install asked to quit and start the new exe: the glue's
    /// exit, after [`App::shutdown`], starts it.
    pub fn restart_requested(&self) -> bool {
        self.restart_requested.load(Ordering::Acquire)
    }

    /// Carries out what [`Updater::begin_manual`] or [`Updater::begin_auto`]
    /// decided: a started check is logged and announced, and its request
    /// runs on a thread of its own ([`Updater::spawn`]). Without a transport
    /// it ends failed at once, with no request. Called with no lock held.
    fn run_check(&self, manual: bool, begin: Begin) {
        let Begin::Run(transport) = begin else {
            return;
        };
        self.diag(started_line(manual));
        self.emit_app_settings();
        let Some(transport) = transport else {
            self.finish_check(manual, Err(TransportError::Unsupported));
            return;
        };
        let app = self.me.clone();
        let spawned = Updater::spawn(transport, move |answer| {
            if let Some(app) = app.upgrade() {
                app.finish_check(manual, answer);
            }
        });
        if let Err(e) = spawned {
            self.diag(&format!(
                "error: the update check thread did not start: {e}"
            ));
            let code = e.raw_os_error().map_or(0, |c| c as u32);
            self.finish_check(manual, Err(TransportError::Other(code)));
        }
    }

    /// A check's request ended: its outcome is kept, logged and announced,
    /// unless the app began shutting down first. The main window hears it
    /// when the newer version it names changed.
    fn finish_check(&self, manual: bool, answer: Result<Answer, TransportError>) {
        let before = self.updater.newer();
        let Some(outcome) = self.updater.finish(self.clock.now_ms(), manual, answer) else {
            return;
        };
        self.diag(&outcome_line(&outcome, self.updater.running()));
        self.emit_app_settings();
        if self.updater.newer() != before {
            self.emit();
        }
    }

    /// Sends the Settings window's view, with no lock held while it is sent.
    /// When something changed the view meanwhile (another thread may have
    /// sent the newer one first), the newest is sent again, so the last view
    /// sent is always the current one. The number is read first: a change
    /// raises it after it is made, so one that raised it later was not seen.
    fn emit_app_settings(&self) {
        loop {
            if self.updater.is_stopped() {
                return;
            }
            let seq = (
                self.updater.seq(),
                self.settings_seq.load(Ordering::Acquire),
            );
            let view = self.get_app_settings();
            self.shell.emit_app_settings(&view);
            if (
                self.updater.seq(),
                self.settings_seq.load(Ordering::Acquire),
            ) == seq
            {
                return;
            }
        }
    }

    /// A Settings command changed (or refused to change) something: sends
    /// both views and returns the Settings window's.
    fn settings_changed(&self) -> SettingsView {
        self.emit_app_settings();
        self.emit();
        self.get_app_settings()
    }

    /// The ticker thread: [`App::tick_updates`] every `tick_every` until the
    /// app shuts down or is dropped. None when `tick_every` is `None`.
    fn start_ticker(&self) {
        let Some(every) = self.tick_every else {
            return;
        };
        let (tx, rx) = mpsc::channel::<()>();
        let me = self.me.clone();
        let spawned = std::thread::Builder::new()
            .name("ch-update-ticker".to_string())
            .spawn(move || loop {
                match rx.recv_timeout(every) {
                    Err(RecvTimeoutError::Timeout) => {
                        let Some(app) = me.upgrade() else {
                            return;
                        };
                        app.tick_updates(app.clock.now_ms());
                    }
                    // Closed by the shutdown (nothing is ever sent).
                    _ => return,
                }
            });
        match spawned {
            Ok(_) => *self.ticker.lock().unwrap_or_else(|p| p.into_inner()) = Some(tx),
            Err(e) => self.diag(&format!("error: the update ticker did not start: {e}")),
        }
    }

    /// Writes any pending settings now.
    pub fn flush(&self) {
        let guard = self.saver.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(saver) = guard.as_ref() {
            let (tx, rx) = mpsc::channel();
            if saver.tx.send(SaveMsg::Flush(tx)).is_ok() {
                let _ = rx.recv();
            }
        }
    }

    /// Stops the updater (a running check or install ends without changing
    /// anything; neither is waited for), the ticker and the watch thread
    /// (waited for up to [`WATCH_STOP_DEADLINE`]; a call in flight is not
    /// interrupted, and a thread still in one is logged as not ended),
    /// writes any pending settings and stops the saver. Safe to call twice.
    pub fn shutdown(&self) {
        self.updater.stop();
        self.stopped.store(true, Ordering::Release);
        // The ticker ends when its channel closes; it is not waited for.
        drop(self.ticker.lock().unwrap_or_else(|p| p.into_inner()).take());
        let watch = self.watch.lock().unwrap_or_else(|p| p.into_inner()).take();
        if let Some(Watch { tx, handle, .. }) = watch {
            drop(tx);
            // The last handle on the app may drop on the watch thread
            // itself, which cannot wait for its own end.
            let on_it = handle.thread().id() == std::thread::current().id();
            if !on_it && !screen::join_by(handle, Instant::now() + WATCH_STOP_DEADLINE) {
                self.diag(&format!(
                    "error: watch: did not end within {} ms",
                    WATCH_STOP_DEADLINE.as_millis()
                ));
            }
        }
        let saver = self.saver.lock().unwrap_or_else(|p| p.into_inner()).take();
        if let Some(Saver { tx, thread }) = saver {
            drop(tx);
            let _ = thread.join();
            self.diag("stop");
        }
    }

    /// Writes one line to `diag.log` (nothing without a store).
    pub fn diag(&self, message: &str) {
        if let Some(store) = &self.store {
            let _ = store.diag().write(message);
        }
    }

    // -----------------------------------------------------------------------

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|p| p.into_inner())
    }

    fn emit(&self) {
        let view = self.get_view();
        self.shell.emit_view(&view);
    }

    /// Keeps a grab that passed, or reports one refused (see the module
    /// doc), then sends the view.
    fn take_grab(&self, checked: Result<GrabView, Refusal>, source: GrabSource) {
        let route = match source {
            GrabSource::Shortcut => "the shortcut",
            GrabSource::Paste => "a paste",
        };
        match checked {
            Ok(g) => {
                let n = g.line_count;
                let lines = format!("{n} line{}", if n == 1 { "" } else { "s" });
                self.diag(&format!("grab from {route}: {lines}"));
                let grabbed = if g.looks_like_item {
                    StatusLine::info(format!("Grabbed an item: {lines}."))
                } else {
                    StatusLine::error(format!(
                        "Grabbed {lines}, but they do not look like an item copied with Ctrl+Alt+C in the game."
                    ))
                };
                let mut st = self.lock();
                let effect = st
                    .craft
                    .grab(self.engine.as_ref(), &g.text, g.looks_like_item);
                let line = match &effect {
                    GrabEffect::Planning { dropped: 0 } | GrabEffect::Refused => grabbed,
                    GrabEffect::Planning { dropped } => {
                        StatusLine::info(format!("{}{}", grabbed.text, dropped_words(*dropped)))
                    }
                    GrabEffect::Unchanged => StatusLine::info(
                        "This is the item the step was shown on: take the step in the game, copy the item with Ctrl+Alt+C, then grab it again.",
                    ),
                    GrabEffect::Ignored(why) => StatusLine::error(format!(
                        "Not a step result: {why}. The craft is unchanged."
                    )),
                    GrabEffect::MatchesScreen => StatusLine::info(
                        "This is the item the screen read: the grab replaces it, and the craft is unchanged.",
                    ),
                    GrabEffect::Observed {
                        result, summary, ..
                    } => {
                        // The summary carries no word; the status line,
                        // which shows it alone, says it. After a windfall
                        // that raised a proposal, or a missed modifier that
                        // could be marked, it points at the window.
                        let pointer = window_pointer(&st, self.engine.as_ref());
                        let line = format!("{}: {summary}.{pointer}", outcome_title(*result));
                        if *result == OutcomeWord::Unexpected {
                            StatusLine::error(line)
                        } else {
                            StatusLine::info(line)
                        }
                    }
                };
                let after_outcome = match &effect {
                    GrabEffect::Observed { .. } => outcome_lines(&st, self.engine.as_ref()),
                    _ => Vec::new(),
                };
                st.grab = Some(g);
                st.status = Some(Status {
                    line,
                    about_hotkey: false,
                });
                drop(st);
                match &effect {
                    GrabEffect::Observed { result, step, .. } => {
                        self.diag(&format!("craft: {} at {step}", outcome_name(*result)));
                        for line in &after_outcome {
                            self.diag(line);
                        }
                    }
                    GrabEffect::MatchesScreen => self.diag("craft: grab matches the screen"),
                    _ => {}
                }
            }
            Err(refusal) => {
                let reason = refusal.reason(source);
                self.diag(&format!("grab refused: {reason}"));
                if source == GrabSource::Shortcut {
                    self.refusal_beep();
                }
                self.lock().status = Some(Status {
                    line: StatusLine::error(format!("Not grabbed: {reason}.")),
                    about_hotkey: false,
                });
            }
        }
        // Every grab moves the generation on: a read in flight is dropped.
        self.screen_moved();
        self.emit();
    }

    /// A refusal beeps once, and the log says which sound ran.
    fn refusal_beep(&self) {
        let tried = self.shell.beep();
        if tried.is_empty() {
            self.diag("refusal beep: none on this platform");
        }
        for attempt in &tried {
            self.diag(&attempt.diag_line());
        }
    }

    /// Logs a hotkey the shell refused and returns the sentence that says
    /// why, for the status lines.
    fn hotkey_refused(&self, hotkey: &str, e: &HotkeyError) -> String {
        self.diag(&format!(
            "hotkey {hotkey} could not be registered: {}",
            e.detail()
        ));
        match e {
            HotkeyError::Taken(_) => format!("Hotkey {hotkey} is taken by another program."),
            HotkeyError::Invalid(d) => format!("{hotkey:?} is not a hotkey ({d})."),
            HotkeyError::Other(d) => format!("Hotkey {hotkey} could not be registered ({d})."),
        }
    }

    /// This open's one price request, with `show_cost` on: the hour from the
    /// shell's UTC clock (none before the feed's floor, which is said and
    /// logged), the Settings league of now, and the request on a thread of
    /// its own that holds the app weakly and calls the shell with no lock
    /// held. Called from [`App::start`] alone.
    fn start_prices(&self) {
        if !self.lock().show_cost {
            return;
        }
        let hour = hour_to_ask(self.shell.utc_now());
        let league = {
            let mut st = self.lock();
            match hour {
                None => {
                    st.prices = PriceState::Failed {
                        reason: CLOCK_REASON.to_string(),
                        hour: None,
                    };
                    None
                }
                Some(hour) => {
                    st.prices = PriceState::Asking {
                        league: st.trade_league.clone(),
                        hour,
                    };
                    Some(st.trade_league.clone())
                }
            }
        };
        let (Some(hour), Some(league)) = (hour, league) else {
            self.diag(&format!("prices: not asked: {CLOCK_REASON}"));
            return;
        };
        self.diag("prices: asking for one hour");
        let shell = Arc::clone(&self.shell);
        let app = self.me.clone();
        let asked = league.clone();
        let spawned = std::thread::Builder::new()
            .name("ch-prices".to_string())
            .spawn(move || {
                let answer = shell.fetch_exchange_hour(hour);
                drop(shell);
                // A closed app is not kept alive for its answer.
                if let Some(app) = app.upgrade() {
                    app.finish_prices(&asked, hour, answer);
                }
            });
        if let Err(e) = spawned {
            self.finish_prices(
                &league,
                hour,
                Err(format!("the request's thread did not start ({e})")),
            );
        }
    }

    /// The price request ended: the answer read into prices for the league
    /// and hour it was asked for, or the reason there are none; logged with
    /// counts only, then the main view is sent. Never touches the league
    /// list. Dropped once shutdown began.
    fn finish_prices(&self, league: &str, hour: u64, answer: Result<Answer, String>) {
        if self.stopped.load(Ordering::Acquire) {
            return;
        }
        let result = answer.and_then(|a| read_prices(a.status, &a.body, league, hour));
        let line = {
            let mut st = self.lock();
            match result {
                Ok(prices) => {
                    let line = if prices.traded() {
                        format!(
                            "prices: read, {} items priced, {} of {} markets traded",
                            prices.priced(),
                            prices.traded_markets,
                            prices.markets
                        )
                    } else {
                        "prices: none: the league had no trades in that hour".to_string()
                    };
                    st.prices = PriceState::Read(prices);
                    line
                }
                Err(reason) => {
                    let line = format!("prices: none: {reason}");
                    st.prices = PriceState::Failed {
                        reason,
                        hour: Some(hour),
                    };
                    line
                }
            }
        };
        self.diag(&line);
        self.rank_reveal();
        self.sync_screen();
        self.emit();
    }

    /// Hands the settings to the saver (written [`SAVE_DELAY`] later).
    fn save(&self, st: &State) {
        let value = json!({
            "schema": SETTINGS_SCHEMA,
            "hotkey": st.hotkey,
            "check_updates": st.check_updates,
            "blocked_currencies": st.blocked_currencies,
            "overlay_position": st.overlay_position.name(),
            "screen_watch": st.screen_watch,
            "reveal_overlay": st.reveal_overlay,
            "reveal_without_craft": st.reveal_without_craft,
            "trade_league": st.trade_league,
            "theme": st.theme.name(),
            "show_cost": st.show_cost,
        });
        let guard = self.saver.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(saver) = guard.as_ref() {
            let _ = saver.tx.send(SaveMsg::Save(value));
        }
    }
}

impl Drop for App {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// After an outcome: ` ` and [`PROPOSAL_POINTER`] when the craft now
/// proposes a better route (with *Show average cost* on, by the prices
/// read), then ` ` and the offer's sentence when it now offers to mark a
/// modifier (`Craft::offer_pointer`); nothing with neither.
fn window_pointer(st: &State, engine: Option<&Engine>) -> String {
    let costing = st.show_cost.then(|| Costing::new(st.prices.read()));
    let mut pointer = String::new();
    if st.craft.proposal_shown(engine, costing.as_ref()) {
        pointer.push_str(&format!(" {PROPOSAL_POINTER}"));
    }
    if let Some(offer) = st.craft.offer_pointer() {
        pointer.push_str(&format!(" {offer}"));
    }
    pointer
}

/// Right after an outcome was kept, from a grab or the screen alike: the
/// `diag.log` line of its windfall reading, with the costs the view reads
/// (`Craft::windfall_line`), when it found one, then the line of the offer
/// to mark a modifier it raised (`Craft::offer_line`), if any.
fn outcome_lines(st: &State, engine: Option<&Engine>) -> Vec<String> {
    let costing = st.show_cost.then(|| Costing::new(st.prices.read()));
    st.craft
        .windfall_line(engine, costing.as_ref())
        .into_iter()
        .chain(st.craft.offer_line())
        .collect()
}

/// The view of `st`, with the newer version a check found; the craft's
/// `diag.log` lines for its fractured-base refusals go to `diag`.
fn view_of(
    st: &State,
    engine: Option<&Engine>,
    update_available: Option<String>,
    diag: &mut Vec<String>,
) -> View {
    // With *Show average cost* on, the costs read this open's prices (the
    // old league's after a league change, which the stamp says).
    let costing = st.show_cost.then(|| Costing::new(st.prices.read()));
    let mut craft = st
        .craft
        .view_logged(engine, &st.blocked_currencies, costing.as_ref(), diag);
    if let Some(g) = craft.guiding.as_mut() {
        g.watch = watch_line_view(st);
    }
    let guide = craft.guiding.as_ref().map(overlay_guide);
    View {
        theme: st.theme,
        craft,
        hotkey: st.hotkey.clone(),
        grab: st.grab.clone(),
        status: st.status.as_ref().map(|s| s.line.clone()),
        overlay: OverlayView {
            visible: st.screen.shown,
            position: st.overlay_position,
            guide,
        },
        update_available,
        trade: st.trade.view(
            &st.trade_league,
            league_ended(st).then(|| ENDED_LEAGUE_NOTE.to_string()),
            st.craft.trade_targets(&st.blocked_currencies).as_ref(),
        ),
        prices: st.prices.view(st.show_cost, &st.trade_league),
        reveal: st.screen.reveal.badges.as_ref().map(|b| b.view.clone()),
    }
}

/// What the Settings window's Cost row says when the switch was turned on in
/// this run: nothing is asked until the next open.
pub const SHOW_COST_NOTE: &str = "Prices are asked for the next time the helper opens.";

/// The Trade note of a refresh that read `n` leagues, `added` of them new
/// to the list.
fn refreshed_note(n: usize, added: usize) -> String {
    let leagues = if n == 1 { "league" } else { "leagues" };
    match added {
        0 => format!("Refreshed: {n} {leagues} from GGG's exchange data, none of them new."),
        a if n == 1 && a == 1 => {
            "Refreshed: 1 league, added from GGG's exchange data.".to_string()
        }
        a => format!("Refreshed: {n} {leagues}, {a} of them added from GGG's exchange data."),
    }
}

/// The saved league is in neither the shipped list nor this run's refreshed
/// one.
fn league_ended(st: &State) -> bool {
    league::saved_league_ended(st.trade_leagues.as_deref(), &st.trade_league)
}

/// The Settings window's Trade note: what the last refresh or refusal said,
/// then [`ENDED_LEAGUE_NOTE`] while the saved league may have ended.
fn settings_league_note(st: &State) -> Option<StatusLine> {
    if !league_ended(st) {
        return st.league_note.clone();
    }
    Some(match &st.league_note {
        None => StatusLine::info(ENDED_LEAGUE_NOTE),
        Some(said) => StatusLine {
            kind: said.kind,
            text: format!("{} {ENDED_LEAGUE_NOTE}", said.text),
        },
    })
}

/// Why the reveal window's options get no tiers while no craft is guided,
/// though the switches ask for them: the line under *Show tiers without a
/// craft* in the Settings window. `None` while they are not asked for, and
/// while nothing is known to be wrong.
fn alone_note(st: &State) -> Option<StatusLine> {
    if !st.alone_wanted() {
        return None;
    }
    let screen = &st.screen;
    let failed = screen.window_failed.as_ref();
    let cannot = if screen.no_thread {
        "read the screen (the watch did not start)".to_string()
    } else if screen.ocr == Some(false) {
        "read the screen (no English OCR)".to_string()
    } else if let Some(call) = failed.or(screen.read_failed.as_ref()) {
        format!("read the screen ({call} failed)")
    } else if screen.black {
        "copy the game's window".to_string()
    } else {
        return None;
    };
    Some(StatusLine::error(format!(
        "Can't {cannot}, so no tiers are shown."
    )))
}

/// The watch's state line for `st`, or `None` when it has nothing new to
/// say (watching, with no look at the game's window yet, or a failed one).
fn watch_line(st: &State) -> Option<String> {
    if !st.watching().any() {
        return Some(idle_line(NOT_GUIDING));
    }
    match st.screen.game {
        Game::Unknown | Game::Failed => None,
        Game::NotInFront => Some(idle_line(NOT_IN_FRONT)),
        Game::Minimized => Some(idle_line("minimized")),
        Game::InFront(client) => Some(format!(
            "watch: game window {}x{}",
            client.width(),
            client.height()
        )),
    }
}

/// What a sync tells the shell of the reveal badges' window.
#[derive(Debug, Default)]
struct RevealSync {
    /// Its place and size on the screen, when they are to be set.
    place: Option<(i32, i32, u32, u32)>,
    show: Option<bool>,
    /// The view's part changed.
    changed: bool,
}

/// Decides the badges ([`State::badges`]) and keeps what the shell is told
/// of them; the lines for `diag.log` go to `lines`. `size`: the overlay's, as
/// the sync read it; `scale`: the display's, when there is a set to label.
fn sync_reveal(
    st: &mut State,
    size: &Option<Result<(u32, u32), String>>,
    scale: Option<Result<u32, String>>,
    lines: &mut Vec<String>,
) -> RevealSync {
    let mut out = RevealSync::default();
    let overlay = match (size, st.screen.game) {
        (Some(Ok(size)), Game::InFront(client)) => {
            let (x, y) = overlay_origin(st.overlay_position, client, *size);
            OverlayAt::Here(overlay_in_client((x, y), *size, client))
        }
        (Some(Err(_)), _) => OverlayAt::Unknown,
        _ => OverlayAt::Undecided,
    };
    if let Some(Err(e)) = &scale {
        if !std::mem::replace(&mut st.screen.reveal.scale_failed, true) {
            lines.push(format!("error: reveal window: {e}"));
        }
    } else if scale.is_some() {
        st.screen.reveal.scale_failed = false;
    }
    let decided = st.badges(overlay, scale.map(Result::ok));
    let alone = st.looks_alone();
    let reveal = &mut st.screen.reveal;
    match decided {
        Badges::AsTheyAre => {}
        Badges::Show(badges, client) => {
            let at = (
                client.left.saturating_add(badges.window.left),
                client.top.saturating_add(badges.window.top),
                badges.view.width,
                badges.view.height,
            );
            let hidden = reveal.badges.is_none();
            if hidden || reveal.placed != Some(at) {
                reveal.placed = Some(at);
                out.place = Some(at);
            }
            if hidden {
                out.show = Some(true);
                lines.push("reveal: badges shown".to_string());
            }
            out.changed = reveal.badges.as_ref().map(|b| &b.view) != Some(&badges.view);
            reveal.badges = Some(badges);
            reveal.badges_alone = alone;
            reveal.no_room = false;
            reveal.hidden_line = None;
        }
        Badges::Hide(why) => {
            let shown = reveal.badges.take().is_some();
            reveal.badges_alone = false;
            if shown {
                out.show = Some(false);
                out.changed = true;
            }
            // These are said of a set that never had its badges, too.
            let of_the_set = matches!(why, COVERED | NO_ROOM | NOT_RANKED | NO_TIERS);
            let line = format!("reveal: badges hidden ({why})");
            if shown || (of_the_set && reveal.hidden_line.as_ref() != Some(&line)) {
                lines.push(line.clone());
            }
            reveal.hidden_line = of_the_set.then_some(line);
            reveal.no_room = why == NO_ROOM;
        }
    }
    out
}

/// The overlay's window in the game's client, its corner at `origin` on the
/// screen.
fn overlay_in_client(origin: (i32, i32), size: (u32, u32), client: ClientRect) -> RevealRect {
    let left = origin.0.saturating_sub(client.left);
    let top = origin.1.saturating_sub(client.top);
    let far = |from: i32, by: u32| from.saturating_add(i32::try_from(by).unwrap_or(i32::MAX));
    RevealRect::new(left, top, far(left, size.0), far(top, size.1))
}

/// The display's scale in percent, as the shell gave it (1.25: 125).
fn scale_percent(scale: f64) -> Result<u32, String> {
    // Windows offers 100 to 500 percent.
    if (0.5..=10.0).contains(&scale) {
        Ok((scale * 100.0).round() as u32)
    } else {
        Err(format!("{scale} is no display scale"))
    }
}

/// The screen watch's line for the views (`ui-design.md` § "The screen
/// watch's line"): while guiding, what the watch sees and what to do, the
/// ones that ask the player to act marked for the warning colour; `None`
/// when not guiding and with replan and done.
fn watch_line_view(st: &State) -> Option<WatchLineView> {
    let line = |text: &str, warning: bool| {
        Some(WatchLineView {
            text: text.to_string(),
            warning,
        })
    };
    match st.craft.guide_status()? {
        GuideStatusView::Replan | GuideStatusView::Done => return None,
        GuideStatusView::Stuck => return line(STUCK_LINE, false),
        GuideStatusView::Active => {}
    }
    if !st.screen.has_screen {
        return line(NO_BACKEND_LINE, false);
    }
    if !st.screen_watch {
        return line(WATCH_OFF_LINE, false);
    }
    if st.screen.ocr == Some(false) {
        return line(NO_OCR_LINE, true);
    }
    match st.screen.game {
        Game::Failed => {
            let call = st.screen.window_failed.as_deref().unwrap_or("game window");
            return line(&failed_line(call), true);
        }
        Game::NotInFront => return line(NOT_IN_FRONT_LINE, false),
        Game::Minimized => return line(MINIMIZED_LINE, false),
        Game::Unknown | Game::InFront(_) => {}
    }
    if let Some(call) = &st.screen.read_failed {
        return line(&failed_line(call), true);
    }
    // The reveal window speaks while it is there.
    if st.reveal_wanted() {
        let reveal = &st.screen.reveal;
        match &reveal.seen {
            RevealSeen::Nothing => {}
            RevealSeen::Reading => return line(REVEAL_READING_LINE, false),
            RevealSeen::Covered => return line(REVEAL_COVERED_LINE, true),
            RevealSeen::NotRanked => return line(REVEAL_NOT_RANKED_LINE, true),
            // Of no craft's, so of none that has a watch line.
            RevealSeen::Tiers(_) | RevealSeen::NoTiers => {}
            RevealSeen::Ranked(words) if reveal.no_room => {
                return line(&format!("{}{REVEAL_NO_ROOM}", words.line), words.warning)
            }
            RevealSeen::Ranked(words) => return line(&words.line, words.warning),
        }
    }
    match &st.screen.seen {
        // No hover can give this step's result: said before one is tried.
        None | Some(Seen::NoTooltip | Seen::Unreadable { .. }) if st.craft.grab_only() => {
            line(MARK_LINE, true)
        }
        None | Some(Seen::NoTooltip | Seen::Unreadable { .. }) if st.craft.bone_unclear() => {
            line(BONE_LINE, true)
        }
        Some(Seen::BoneUnclear) => line(BONE_LINE, true),
        // The options' labels are wanted, and none will come.
        None | Some(Seen::NoTooltip)
            if st.reveal_wanted()
                && matches!(
                    st.screen.reveal.looks,
                    Some(Looks::NotSaid | Looks::NoReader)
                ) =>
        {
            line(NO_LABELS_LINE, false)
        }
        None | Some(Seen::NoTooltip) => line(WATCHING_LINE, false),
        Some(Seen::Unchanged) => line(UNCHANGED_LINE, false),
        Some(Seen::AnotherItem) => line(ANOTHER_ITEM_LINE, false),
        Some(Seen::Changed(key)) if st.screen.unexpected.as_ref() == Some(key) => {
            line(UNEXPECTED_LINE, true)
        }
        Some(Seen::Changed(_)) => line(CHECKING_LINE, false),
        Some(Seen::Unreadable {
            why,
            from_item: false,
        }) => line(&unreadable_line(*why), true),
        Some(Seen::Unreadable {
            why,
            from_item: true,
        }) => line(&item_unreadable_line(*why), true),
        Some(Seen::Covered) => line(COVERED_LINE, true),
        Some(Seen::Black) => line(BLACK_LINE, true),
    }
}

/// The watch line while a backend call fails (the game's window, a copy of
/// it or the OCR): `Can't read the screen (<call> failed): grab the item
/// after each step.`, in the form of [`NO_OCR_LINE`]. Shown until a call
/// succeeds, so a watch that cannot read never says it is watching.
fn failed_line(call: &str) -> String {
    format!("Can't read the screen ({call} failed): grab the item after each step.")
}

/// An outcome as the `craft:` lines name it.
fn outcome_name(result: OutcomeWord) -> &'static str {
    match result {
        OutcomeWord::Hit => "hit",
        OutcomeWord::Miss => "miss",
        OutcomeWord::Unexpected => "unexpected",
    }
}

/// What a running install tells the app, on the install's thread. It holds
/// the app weakly: an install never keeps a closed app alive.
struct AppEvents(Weak<App>);

impl InstallEvents for AppEvents {
    fn changed(&self) {
        if let Some(app) = self.0.upgrade() {
            app.emit_app_settings();
        }
    }

    fn diag(&self, line: &str) {
        if let Some(app) = self.0.upgrade() {
            app.diag(line);
        }
    }

    fn restart(&self) {
        if let Some(app) = self.0.upgrade() {
            app.restart_requested.store(true, Ordering::Release);
            app.shell.restart();
        }
    }
}

/// The saver thread: keeps the last settings it was given and writes them
/// once no newer ones came for [`SAVE_DELAY`], on a flush, or when the app
/// shuts down.
fn start_saver(store: Arc<Store>) -> Saver {
    let (tx, rx) = mpsc::channel::<SaveMsg>();
    let thread = std::thread::Builder::new()
        .name("ch-saver".to_string())
        .spawn(move || {
            let write = |v: &Value| {
                if let Err(e) = store.save_settings(v) {
                    let _ = store
                        .diag()
                        .write(&format!("error: settings could not be saved: {e}"));
                }
            };
            let mut pending: Option<Value> = None;
            loop {
                let msg = if pending.is_some() {
                    rx.recv_timeout(SAVE_DELAY)
                } else {
                    rx.recv().map_err(|_| RecvTimeoutError::Disconnected)
                };
                match msg {
                    Ok(SaveMsg::Save(v)) => pending = Some(v),
                    Ok(SaveMsg::Flush(ack)) => {
                        if let Some(v) = pending.take() {
                            write(&v);
                        }
                        let _ = ack.send(());
                    }
                    Err(RecvTimeoutError::Timeout) => {
                        if let Some(v) = pending.take() {
                            write(&v);
                        }
                    }
                    Err(RecvTimeoutError::Disconnected) => {
                        if let Some(v) = pending.take() {
                            write(&v);
                        }
                        return;
                    }
                }
            }
        })
        .expect("ch-app: the saver thread could not start");
    Saver { tx, thread }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::ScreenBackend;
    use ch_watch::{ReadCounts, TooltipRead};

    struct NoShell;

    impl Shell for NoShell {
        fn register_hotkey(&self, _hotkey: &str) -> Result<(), HotkeyError> {
            Ok(())
        }
        fn read_clipboard(&self) -> Result<Option<String>, String> {
            Ok(None)
        }
        fn beep(&self) -> Vec<BeepAttempt> {
            Vec::new()
        }
        fn emit_view(&self, _view: &View) {}
        fn set_overlay_visible(&self, _visible: bool) {}
    }

    /// A backend no thread ever asks.
    struct NeverAsked;

    impl ScreenBackend for NeverAsked {
        fn game_window(&mut self) -> Result<GameWindow, WatchFailure> {
            unreachable!()
        }
        fn ocr_readiness(&mut self) -> Result<OcrReadiness, WatchFailure> {
            unreachable!()
        }
        fn read_tooltips(
            &mut self,
            _handle: isize,
            _client: ClientRect,
        ) -> Result<TooltipRead, WatchFailure> {
            unreachable!()
        }
        fn take_counts(&mut self) -> ReadCounts {
            unreachable!()
        }
    }

    /// A test cannot make Windows refuse a thread, so the refusal is handed to
    /// [`App::watch_started`] directly.
    #[test]
    fn without_a_thread_the_settings_window_says_so_and_no_watch_is_logged() {
        let tmp = tempfile::tempdir().unwrap();
        let app = App::new(AppConfig {
            store: Store::open(tmp.path()),
            shell: Box::new(NoShell),
            screen: Some(ScreenSetup::manual(Box::new(NeverAsked))),
        });
        let turn = |on: bool| {
            app.update_settings(&json!({ REVEAL_WITHOUT_CRAFT_KEY: on }))
                .unwrap()
                .reveal_without_craft_note
        };
        // The control: with nothing known to be wrong the switch says nothing.
        assert_eq!(turn(true), None);
        assert_eq!(app.lock().watching(), Watching::RevealAlone);
        app.lock().screen.demand = None;
        let before = std::fs::read_to_string(tmp.path().join("diag.log")).unwrap();
        assert_eq!(before.matches(REVEAL_ALONE).count(), 1);

        app.watch_started(Err(std::io::Error::other("no thread left")));
        let note = Some(StatusLine::error(
            "Can't read the screen (the watch did not start), so no tiers are shown.",
        ));
        assert_eq!(app.get_app_settings().reveal_without_craft_note, note);
        assert_eq!(turn(false), None);
        assert_eq!(turn(true), note);
        assert_eq!(app.lock().watching(), Watching::Nothing);
        let log = std::fs::read_to_string(tmp.path().join("diag.log")).unwrap();
        assert!(log.contains("error: the watch thread did not start: no thread left"));
        assert_eq!(log.matches(REVEAL_ALONE).count(), 1, "{log}");
    }
}
