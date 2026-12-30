//! What the two windows draw ([`View`], `src/ipc.ts` on the page's side) and
//! every word of it, each beside the state it is said of
//! (`docs/expedition-helper/ui-design.md`, "the design" below). The pages hold
//! no word but their own headings, labels and help.
//!
//! One view goes to both windows: the main window draws all of it but
//! [`View::labels`], the label window only that and the theme. The fixtures
//! under `fixtures/views/` are whole views, one per state of the design's two
//! state lists.
//!
//! Three groups:
//!
//! - the view's own types;
//! - the main window's lines: the status ([`Status`]), the prices
//!   ([`PricesState`]) and the last list's result ([`Outcome`]);
//! - a row's words, on its label and in the last list ([`RowAnswer`],
//!   [`Tag`]), what it passes on ([`RuneAnswer`], [`ListRunes`]), and the
//!   note's ([`Missing`], [`note_out_of_view`], [`note_without_prices`]).

use eh_core::worth::UNDER_A_TENTH;
use eh_core::{Rune, Verdict};
use eh_watch::Unseen;
use serde::{Deserialize, Serialize};

/// The look both windows draw.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    Exile,
    Claude,
}

impl Theme {
    pub fn name(self) -> &'static str {
        match self {
            Theme::Exile => "exile",
            Theme::Claude => "claude",
        }
    }

    pub fn from_name(name: &str) -> Option<Theme> {
        [Theme::Exile, Theme::Claude]
            .into_iter()
            .find(|t| t.name() == name)
    }
}

/// Everything both windows show.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct View {
    pub theme: Theme,
    /// The app's version, `1.0.0`.
    pub version: String,
    /// *Label the combinations*.
    pub enabled: bool,
    /// *Get prices*.
    pub prices_on: bool,
    /// The league chosen, always one of [`View::leagues`].
    pub league: String,
    /// The leagues offered; with prices off the one chosen alone.
    pub leagues: Vec<String>,
    /// Where the prices are from, why there are none, or that they are off.
    pub prices: Line,
    /// What the app is doing, or what keeps it from working.
    pub status: Line,
    /// The last list read, in words.
    pub last: LastList,
    /// The labels over the game; `null` while none is shown: no list, a list
    /// they have no room beside, or the pointer on it.
    pub labels: Option<Labels>,
}

/// One line of the main window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    pub text: String,
    /// In the warning colour. Its text then says so too, with a leading `!`
    /// or, in the last list, `can't`.
    pub warning: bool,
}

impl Line {
    fn plain(text: impl Into<String>) -> Line {
        Line {
            text: text.into(),
            warning: false,
        }
    }

    /// `! ` before the text.
    fn warning(text: impl Into<String>) -> Line {
        Line {
            text: format!("! {}", text.into()),
            warning: true,
        }
    }
}

/// The last list read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LastList {
    /// Which row is worth the most, or that nothing was read yet.
    pub result: Line,
    /// What kept a row from being marked best.
    pub because: Option<String>,
    /// In the list's order, rows scrolled past included.
    pub rows: Vec<ListRow>,
    /// What is said of the runes beside the rows' own lines ([`ListRow::runes`]);
    /// `null` when nothing is said of any: no list yet, one whose runes are still
    /// waited for, or one that is known to pass on none.
    pub runes: Option<ListRunes>,
}

/// What the last list says of the runes, but for the rows' own lines.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListRunes {
    /// The rune that every row passes on, above the table.
    pub every_row: Option<String>,
    /// Below the table: why, of each rune named above that has a verdict, in
    /// the order in which they come up.
    pub reasons: Vec<String>,
}

/// One row of the last list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListRow {
    /// As on its label.
    pub tag: Option<TagView>,
    /// `10x Divine Orb`, from the app's own data; of a row that did not read,
    /// that it did not.
    pub reward: Line,
    /// Its value, or that it has none; `null` for a row that did not read.
    pub value: Option<String>,
    /// `few trades`, or why it has no value.
    pub detail: Option<String>,
    /// What it passes on, a line each: `Power: take it`. Empty when that is not
    /// said: of a row that did not read, and in a list whose rows have no rune
    /// label, for now or at all.
    pub runes: Vec<String>,
}

/// The label window: its place and what stands in it. Rust placed and sized
/// it; the page only draws. Every length is in physical pixels, and the page's
/// is that over the display's scale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Labels {
    /// The scale of the display the game is on: 100, 125, 150.
    pub scale_percent: u32,
    pub type_size: TypeSize,
    /// The window on the screen: the box around its labels with their notches,
    /// the note and the rune labels, and no larger.
    pub window: ScreenBox,
    /// The value labels top to bottom, one per whole row in view, and the note
    /// above or below them. They are the same with rune labels and without.
    pub items: Vec<LabelView>,
    /// The rune labels right of them, top to bottom: one per whole row in view,
    /// and the box for a rune that every row passes on above or below them, or
    /// that box alone. Empty: there is no rune column.
    pub runes: Vec<RuneLabelView>,
}

/// The two sizes a set of labels is drawn at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypeSize {
    /// 14 px type on 18 px lines.
    Full,
    /// Every length at 6/7 of that, so 12 px type: rows that stand too close
    /// together for the full size.
    Small,
}

/// A box on the screen; left and top of the main display's corner is negative.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScreenBox {
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
}

/// One label, or the note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LabelView {
    /// Its box in the window, the notch not counted.
    pub left: u32,
    pub top: u32,
    pub width: u32,
    pub height: u32,
    /// `null` for the note, which belongs to no row.
    pub notch: Option<Notch>,
    pub tag: Option<TagView>,
    /// Under the tag, one or more.
    pub lines: Vec<LabelLine>,
}

/// One rune label, or the box above them. It has no notch, no tag and no edge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuneLabelView {
    /// Its box in the window.
    pub left: u32,
    pub top: u32,
    pub width: u32,
    pub height: u32,
    /// One or more.
    pub lines: Vec<LabelLine>,
}

/// The point a label's box has towards its row, out of its left side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Notch {
    /// How far it stands out.
    pub depth: u32,
    /// Its tip's height from the box's top: the middle of the row.
    pub at: u32,
}

/// One line of a label, in parts drawn one after the other.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LabelLine {
    pub parts: Vec<LabelPart>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LabelPart {
    pub text: String,
    pub tone: Tone,
}

/// How a part of a line is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tone {
    /// The row's answer: the primary colour, 500 weight.
    Value,
    /// What qualifies it, or a reason, and what of a rune label asks for
    /// nothing: the secondary colour, 400 weight.
    Aside,
    /// A row that did not read: the warning colour, 500 weight.
    Unread,
    /// The note, a rune's name, and a verdict to act on: the primary colour,
    /// 400 weight.
    Note,
}

fn line(parts: &[(&str, Tone)]) -> LabelLine {
    LabelLine {
        parts: parts
            .iter()
            .map(|(text, tone)| LabelPart {
                text: text.to_string(),
                tone: *tone,
            })
            .collect(),
    }
}

// ---------------------------------------------------------------------------
// The status line.

/// How many black copies in a row it takes to say that the game cannot be
/// seen (chosen, not measured; Crafting Helper's).
pub const BLACK_COPIES: u32 = 10;
/// How long a list may be read without two reads alike in their rewards before
/// the status line says so, in seconds (chosen, not measured). Runes that no two
/// looks agree on are waited for as long; then the rune labels say that they did
/// not read, and the status line says nothing.
pub const UNSETTLED_SECONDS: u64 = 5;

/// What a failed call kept the app from doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Task {
    FindTheWindow,
    SeeTheGame,
    ReadTheList,
    ShowTheLabels,
}

impl Task {
    fn words(self) -> &'static str {
        match self {
            Task::FindTheWindow => "find the game's window",
            Task::SeeTheGame => "see the game",
            Task::ReadTheList => "read the list",
            Task::ShowTheLabels => "show the labels",
        }
    }
}

/// What the app is doing, or what keeps it from working, in the design's order
/// of which is said first (§ "When the app cannot look or read").
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    /// The switch is off.
    Off,
    /// Windows' OCR does not read English; the app does not look at all.
    NoEnglishOcr,
    /// `call` is the system call's own name (`BitBlt`).
    CallFailed { task: Task, call: String },
    /// The game's client has this size, and the reader has no place for the
    /// list in it, so that nothing is copied.
    UnplacedSize { width: u32, height: u32 },
    /// [`BLACK_COPIES`] in a row.
    BlackCopies,
    /// The small area says a list is open, and two looks in a row found no row
    /// in it.
    NoRowsFound,
    /// This many rows, and none gave any text.
    NoTextRead { rows: usize },
    /// [`UNSETTLED_SECONDS`] without two reads alike, whatever their runes.
    Unsettled,
    /// Another window is in front, or the game is not running.
    NotInFront,
    /// The game is in front, and no look has worked yet.
    FirstLook,
    /// The last look that worked saw no list.
    Ready,
    /// A list's first read is under way.
    Reading,
    /// This many labels are up, or away while the pointer is on the list.
    Labels { count: usize },
    /// The list is read, and its labels have no room.
    NoRoom,
}

impl Status {
    pub fn line(&self) -> Line {
        match self {
            Status::Off => Line::plain("Off: the app is not looking at the screen."),
            Status::NoEnglishOcr => Line::warning(
                "Can't read any list: Windows has no English OCR. Add it in Windows, then start \
                 the app again.",
            ),
            Status::CallFailed { task, call } => {
                Line::warning(format!("Can't {}: {call} failed.", task.words()))
            }
            Status::UnplacedSize { width, height } => Line::warning(format!(
                "Can't look for the list: its place is not known for a game window of \
                 {width}x{height}. Try another size.",
            )),
            Status::BlackCopies => Line::warning(format!(
                "Can't see the game: {BLACK_COPIES} black copies in a row. It has to run windowed \
                 or borderless.",
            )),
            Status::NoRowsFound => Line::warning(
                "Can't read the list: something like it is open, but no rows were found in it.",
            ),
            Status::NoTextRead { rows } => Line::warning(format!(
                "Can't read the list: its {} gave no text. Open it again for another try.",
                if *rows == 1 {
                    "one row".to_string()
                } else {
                    format!("{rows} rows")
                },
            )),
            Status::Unsettled => Line::warning(format!(
                "Can't read the list: {UNSETTLED_SECONDS} seconds of reads, no two alike. Open it \
                 again for another try.",
            )),
            Status::NotInFront => Line::plain("Waiting for Path of Exile 2 to be in front."),
            Status::FirstLook => Line::plain("Looking at the game."),
            Status::Ready => Line::plain("Ready: no list seen. Open one at an Expedition Remnant."),
            Status::Reading => Line::plain("Reading the list."),
            Status::Labels { count: 1 } => {
                Line::plain("1 label beside the list; it steps aside for the mouse.")
            }
            Status::Labels { count } => Line::plain(format!(
                "{count} labels beside the list; they step aside for the mouse."
            )),
            Status::NoRoom => Line::plain("No room for the labels: the last list is below."),
        }
    }
}

// ---------------------------------------------------------------------------
// The prices line.

/// Why no row of the league has a price, one reason for all of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoPrices {
    /// *Get prices* is off, whatever the app holds.
    Off,
    /// No connection, or an answer with a status not named below.
    NoAnswer,
    /// Status 429.
    AskedToWait,
    /// Status 200, and the body is not the feed's answer.
    NotUnderstood,
    /// The answer holds no trades for the league.
    NoneForLeague,
    /// The clock reads a time before the first hour the app asks for, so
    /// nothing was sent.
    ClockBehind,
}

impl NoPrices {
    /// The short reason: the note's second line, but for the switch's
    /// ([`note_without_prices`]), and the log's.
    pub fn short(self) -> &'static str {
        match self {
            NoPrices::Off => "prices are off",
            NoPrices::NoAnswer => "no answer from GGG",
            NoPrices::AskedToWait => "GGG asked to wait",
            NoPrices::NotUnderstood => "answer not understood",
            NoPrices::NoneForLeague => "none for this league",
            NoPrices::ClockBehind => "PC clock is behind",
        }
    }
}

/// Where the prices stand. `hour_end` is the end of the hour asked for in
/// `ep_prices::hour_end_words`' form, `15:00 UTC, 2026-12-28`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PricesState<'a> {
    Asking {
        hour_end: &'a str,
    },
    /// `age` counts from the hour's end; `None` when the clock reads a time
    /// before it, so that no age is known.
    In {
        hour_end: &'a str,
        age: Option<u64>,
    },
    None {
        why: NoPrices,
        hour_end: &'a str,
        league: &'a str,
    },
}

impl PricesState<'_> {
    pub fn line(&self) -> Line {
        // What really brings the next request (§ "The prices switch").
        const ASKS_AGAIN: &str =
            "The app asks again at its next start, or when you turn prices off and on";
        match self {
            PricesState::Asking { hour_end } => Line::plain(format!(
                "Asking GGG's exchange data for the hour to {hour_end}."
            )),
            PricesState::In { hour_end, age } => {
                let age = age
                    .map(|s| format!(", {}", age_words(s)))
                    .unwrap_or_default();
                Line::plain(format!("Prices from the hour to {hour_end}{age}."))
            }
            // Nothing went wrong, so it is no warning.
            PricesState::None {
                why: NoPrices::Off, ..
            } => {
                Line::plain("Prices are off. Turn on \"Get prices\" for values and other leagues.")
            }
            PricesState::None {
                why: NoPrices::NoneForLeague,
                hour_end,
                league,
            } => Line::warning(format!(
                "No prices for {league}: GGG's data for the hour to {hour_end} holds no trades \
                 for it. If you play in another league, pick it above. {ASKS_AGAIN} in an hour.",
            )),
            PricesState::None {
                why: NoPrices::ClockBehind,
                ..
            } => Line::warning(
                "No prices: this PC's clock is behind the first hour the app asks for. Set the \
                 clock, then turn prices off and on.",
            ),
            PricesState::None {
                why: NoPrices::NoAnswer,
                ..
            } => Line::warning(format!(
                "No prices: {}. {ASKS_AGAIN}.",
                NoPrices::NoAnswer.short(),
            )),
            // In its own hour such an answer is not asked for again.
            PricesState::None {
                why: why @ (NoPrices::AskedToWait | NoPrices::NotUnderstood),
                ..
            } => Line::warning(format!(
                "No prices: {}. {ASKS_AGAIN} in an hour.",
                why.short(),
            )),
        }
    }
}

/// `2 hours old`: whole hours, then whole days.
fn age_words(seconds: u64) -> String {
    let count = |n: u64, unit: &str| format!("{n} {unit}{} old", if n == 1 { "" } else { "s" });
    match seconds / 3600 {
        0 => "less than an hour old".to_string(),
        h @ 1..=23 => count(h, "hour"),
        h => count(h / 24, "day"),
    }
}

// ---------------------------------------------------------------------------
// A row's words.

/// The mark on the most valuable row (§ "Which tag").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tag {
    /// Every row is priced and the list is known to be whole.
    Best,
    EqualBest,
    /// The highest of the values the app has; some row or value is missing.
    HighestKnown,
    EqualHighestKnown,
}

/// What a tag stands on: a different shape for each certainty.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Plate {
    Filled,
    Outlined,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TagView {
    pub text: String,
    pub plate: Plate,
}

impl Tag {
    pub fn words(self) -> &'static str {
        match self {
            Tag::Best => "Best",
            Tag::EqualBest => "Equal best",
            Tag::HighestKnown => "Highest known",
            Tag::EqualHighestKnown => "Equal highest known",
        }
    }

    pub fn plate(self) -> Plate {
        match self {
            Tag::Best | Tag::EqualBest => Plate::Filled,
            Tag::HighestKnown | Tag::EqualHighestKnown => Plate::Outlined,
        }
    }

    pub fn view(self) -> TagView {
        TagView {
            text: self.words().to_string(),
            plate: self.plate(),
        }
    }

    /// The tag without its tie: what the note says is out of view.
    fn alone(self) -> Tag {
        match self {
            Tag::Best | Tag::EqualBest => Tag::Best,
            Tag::HighestKnown | Tag::EqualHighestKnown => Tag::HighestKnown,
        }
    }
}

/// Why one row has no price of its own (§ "Why a row has no price"). Each says
/// what the app has, never what is sold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoValue {
    /// The reward names no one item.
    DependsOnTheItem,
    /// It has an id, and the hour's answer gives no price for it.
    NotInTheHour,
    /// It has no id in the app's data.
    NotInTheData,
}

impl NoValue {
    pub fn words(self) -> &'static str {
        match self {
            NoValue::DependsOnTheItem => "depends on the item",
            NoValue::NotInTheHour => "none in the hour's data",
            NoValue::NotInTheData => "not in the app's data",
        }
    }
}

/// What a row is worth, as its label and the last list say it. Amounts are
/// already written (`1.25 Divine`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowAnswer<'a> {
    Value {
        amount: &'a str,
        few_trades: bool,
    },
    NoValue(NoValue),
    /// The prices were asked for and are not in yet.
    NotYet,
    /// No row has a price, for the one reason the note gives.
    NoPrices,
    /// The row, or its quantity, did not read.
    Unread,
}

const FEW_TRADES: &str = "few trades";
const NO_PRICE: &str = "No price";
const NO_PRICE_YET: &str = "No price yet";

impl RowAnswer<'_> {
    /// The label's lines, under its tag.
    pub fn label_lines(&self) -> Vec<LabelLine> {
        match self {
            RowAnswer::Value {
                amount,
                few_trades: true,
            } => vec![line(&[
                (amount, Tone::Value),
                (&format!(", {FEW_TRADES}"), Tone::Aside),
            ])],
            RowAnswer::Value { amount, .. } => vec![line(&[(amount, Tone::Value)])],
            RowAnswer::NoValue(why) => vec![
                line(&[(NO_PRICE, Tone::Value)]),
                line(&[(why.words(), Tone::Aside)]),
            ],
            RowAnswer::NotYet => vec![line(&[(NO_PRICE_YET, Tone::Value)])],
            RowAnswer::NoPrices => vec![line(&[(NO_PRICE, Tone::Value)])],
            RowAnswer::Unread => vec![line(&[("Can't read this one", Tone::Unread)])],
        }
    }

    /// Whether its label needs the wide box (§ "Sizes").
    pub(crate) fn wide(&self) -> bool {
        match self {
            RowAnswer::Value { amount, few_trades } => *few_trades || *amount == UNDER_A_TENTH,
            RowAnswer::NoValue(_) | RowAnswer::Unread => true,
            RowAnswer::NotYet | RowAnswer::NoPrices => false,
        }
    }

    /// The last list's row: `number` counts from the first row seen, `reward`
    /// is the quantity and the name from the app's data. An unread row has
    /// neither a reward nor a value.
    pub fn list_row(&self, number: usize, reward: &str, tag: Option<Tag>) -> ListRow {
        let (value, detail) = match self {
            RowAnswer::Value { amount, few_trades } => {
                (Some(*amount), few_trades.then_some(FEW_TRADES))
            }
            RowAnswer::NoValue(why) => (Some(NO_PRICE), Some(why.words())),
            RowAnswer::NotYet => (Some(NO_PRICE_YET), None),
            RowAnswer::NoPrices => (Some(NO_PRICE), None),
            RowAnswer::Unread => (None, None),
        };
        ListRow {
            tag: tag.map(Tag::view),
            reward: match self {
                RowAnswer::Unread => Line {
                    text: format!("Row {number}: can't read this one"),
                    warning: true,
                },
                _ => Line::plain(reward),
            },
            value: value.map(str::to_string),
            detail: detail.map(str::to_string),
            runes: Vec::new(),
        }
    }
}

// ---------------------------------------------------------------------------
// What a row passes on.

/// What a row passes on, as its rune label and the last list say it (§ "Rune
/// labels"). Never how far it is passed on: the game's own text says it, but the
/// effect was not watched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuneAnswer<'a> {
    /// These, in the order of their tiles; one or more.
    Runes(Vec<&'a Rune>),
    None,
    /// Nothing but what every row passes on, while another row has more.
    NoOther,
    /// A mark, a name or the row did not read, a check failed, or no two looks
    /// agreed on the list's runes in time.
    Unread,
}

const PASSES_ON_NONE: &str = "Passes on none";
const NO_OTHER_RUNE: &str = "No other rune";
const RUNE_NOT_READ: &str = "Rune not read";
const EVERY_ROW_PASSES_ON: &str = "Every row passes on";

/// How many ways a rune label has to say the same ([`RuneAnswer::label_forms`]).
pub(crate) const RUNE_FORMS: usize = 3;

/// The app's verdict on a rune, in words.
struct VerdictWords {
    full: String,
    short: String,
    tone: Tone,
}

/// `None` for a rune without a verdict.
fn verdict_words(rune: &Rune) -> Option<VerdictWords> {
    let of = |full: &str, short: &str, tone| VerdictWords {
        full: full.to_string(),
        short: short.to_string(),
        tone,
    };
    Some(match rune.verdict {
        Verdict::Take => of("take it", "take it", Tone::Note),
        Verdict::Good => of("good to pass on", "good", Tone::Aside),
        Verdict::AvoidIf => {
            // The table has both with every such verdict (`Runes::parse`).
            let who = rune.condition.as_deref().unwrap_or_default();
            let short = rune.short_condition.as_deref().unwrap_or_default();
            of(
                &format!("avoid if {who}"),
                &format!("not if {short}"),
                Tone::Note,
            )
        }
        Verdict::Risky => of("risky", "risky", Tone::Aside),
        Verdict::NoVerdict => return None,
    })
}

/// `Power: take it`, on one line of a label.
fn short_line(rune: &Rune) -> LabelLine {
    match verdict_words(rune) {
        Some(v) => line(&[
            (&format!("{}: ", rune.name), Tone::Note),
            (&v.short, v.tone),
        ]),
        None => line(&[(&rune.name, Tone::Note)]),
    }
}

/// `Protective: avoid if ranged`, on one line of the last list.
fn full_words(rune: &Rune) -> String {
    match verdict_words(rune) {
        Some(v) => format!("{}: {}", rune.name, v.full),
        None => rune.name.clone(),
    }
}

/// The box above the rune labels, for the runes that every row passes on;
/// nothing without one.
pub(crate) fn every_row_lines(runes: &[&Rune]) -> Vec<LabelLine> {
    if runes.is_empty() {
        return Vec::new();
    }
    let title = line(&[(EVERY_ROW_PASSES_ON, Tone::Aside)]);
    let runes = runes.iter().map(|rune| short_line(rune));
    std::iter::once(title).chain(runes).collect()
}

impl RuneAnswer<'_> {
    /// What is said without a name.
    fn no_name(&self) -> Option<&'static str> {
        match self {
            RuneAnswer::Runes(_) => None,
            RuneAnswer::None => Some(PASSES_ON_NONE),
            RuneAnswer::NoOther => Some(NO_OTHER_RUNE),
            RuneAnswer::Unread => Some(RUNE_NOT_READ),
        }
    }

    /// The label's lines: the full words, the short words, and one line in
    /// every case.
    pub(crate) fn label_forms(&self) -> [Vec<LabelLine>; RUNE_FORMS] {
        let runes = match self {
            RuneAnswer::Runes(runes) => runes.as_slice(),
            _ => &[],
        };
        let one = |words: &str, tone| vec![line(&[(words, tone)])];
        let look_there = || one(&format!("{} runes: see the app", runes.len()), Tone::Note);
        let short = || runes.iter().map(|rune| short_line(rune)).collect();
        match runes {
            [] => [(); RUNE_FORMS].map(|()| one(self.no_name().unwrap_or_default(), Tone::Aside)),
            [rune] => {
                let mut full = one(&rune.name, Tone::Note);
                full.extend(verdict_words(rune).map(|v| line(&[(&v.full, v.tone)])));
                [full, short(), short()]
            }
            [_, _] => [short(), short(), look_there()],
            _ => [(); RUNE_FORMS].map(|()| look_there()),
        }
    }

    /// The last list's lines under the reward.
    pub(crate) fn list_lines(&self) -> Vec<String> {
        match self {
            RuneAnswer::Runes(runes) => runes.iter().map(|rune| full_words(rune)).collect(),
            _ => self.no_name().map(str::to_string).into_iter().collect(),
        }
    }
}

impl ListRunes {
    /// `every_row`: the runes that every row passes on; `rows`: what each says
    /// besides, none when no row says anything.
    pub(crate) fn of(every_row: &[&Rune], rows: &[RuneAnswer<'_>]) -> ListRunes {
        let of_rows = rows.iter().flat_map(|row| match row {
            RuneAnswer::Runes(runes) => runes.as_slice(),
            _ => &[],
        });
        let mut named: Vec<&Rune> = Vec::new();
        for rune in every_row.iter().chain(of_rows) {
            if !named.contains(rune) {
                named.push(rune);
            }
        }
        let reason = |rune: &&Rune| {
            let why = rune.reason.as_deref().unwrap_or_default();
            verdict_words(rune).map(|v| format!("{}, {}. {why}", rune.name, v.full))
        };
        let sentences: Vec<String> = every_row
            .iter()
            .map(|rune| format!("{EVERY_ROW_PASSES_ON} {}.", full_words(rune)))
            .collect();
        ListRunes {
            every_row: (!sentences.is_empty()).then(|| sentences.join(" ")),
            reasons: named.iter().filter_map(reason).collect(),
        }
    }
}

// ---------------------------------------------------------------------------
// What is unknown, in the note and under the result.

fn rows(n: usize) -> String {
    format!("{n} row{}", if n == 1 { "" } else { "s" })
}

/// The note's lines, each drawn as the note's.
pub fn note_lines<S: AsRef<str>>(texts: &[S]) -> Vec<LabelLine> {
    texts
        .iter()
        .map(|t| line(&[(t.as_ref(), Tone::Note)]))
        .collect()
}

/// What keeps the dearest row from being the best for certain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Missing {
    /// Rows that read and have no price.
    pub unpriced: usize,
    /// Rows that did not read.
    pub unread: usize,
    /// Rows the app never saw.
    pub unseen: Unseen,
}

impl Missing {
    /// Whether nothing is: the one case for a plain `Best`.
    pub fn nothing(&self) -> bool {
        self.unpriced == 0 && self.unread == 0 && !self.unseen.possible()
    }

    /// The note's lines about it, two at most.
    pub fn note(&self) -> Vec<String> {
        let mut out = Vec::new();
        match (self.unpriced, self.unread) {
            (0, 0) => {}
            (n, 0) => out.push(format!(
                "{} {} no price",
                rows(n),
                if n == 1 { "has" } else { "have" }
            )),
            (0, n) => out.push(format!("{} did not read", rows(n))),
            (p, r) => out.push(format!("{p} no price, {r} not read")),
        }
        match self.unseen {
            Unseen::No => {}
            Unseen::Yes => out.push("More rows: scroll the list".to_string()),
            Unseen::Unknown => out.push("There may be more rows".to_string()),
        }
        out
    }

    /// The main window's sentence: `2 rows have no price and 1 row did not
    /// read, so none is marked best.` `None` when nothing is missing.
    pub fn because(&self) -> Option<String> {
        let mut causes = Vec::new();
        if self.unpriced > 0 {
            let verb = if self.unpriced == 1 { "has" } else { "have" };
            causes.push(format!("{} {verb} no price", rows(self.unpriced)));
        }
        if self.unread > 0 {
            causes.push(format!("{} did not read", rows(self.unread)));
        }
        match self.unseen {
            Unseen::No => {}
            Unseen::Yes => causes.push("more rows were not seen".to_string()),
            Unseen::Unknown => causes.push("there may be more rows".to_string()),
        }
        let text = and_list(&causes)?;
        let mut letters = text.chars();
        let first = letters.next()?.to_uppercase();
        Some(format!(
            "{first}{}, so none is marked best.",
            letters.as_str()
        ))
    }
}

/// `a`, `a and b`, `a, b and c`; `None` for nothing.
fn and_list<S: AsRef<str>>(items: &[S]) -> Option<String> {
    let (last, rest) = items.split_last()?;
    let rest: Vec<&str> = rest.iter().map(AsRef::as_ref).collect();
    Some(if rest.is_empty() {
        last.as_ref().to_string()
    } else {
        format!("{} and {}", rest.join(", "), last.as_ref())
    })
}

/// On which side of the rows in view the dearest one is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Above,
    Below,
}

/// The note's first two lines when no row in view is the dearest one:
/// `Best is above:`, `10 Divine, scroll up`. Of a tie, the nearest.
pub fn note_out_of_view(tag: Tag, side: Side, amount: &str) -> [String; 2] {
    let (side, way) = match side {
        Side::Above => ("above", "up"),
        Side::Below => ("below", "down"),
    };
    [
        format!("{} is {side}:", tag.alone().words()),
        format!("{amount}, scroll {way}"),
    ]
}

/// The note while the prices are not in.
pub const NOTE_ASKING: &str = "Asking for prices";

/// The note when no row can have a price, the one reason for all of them; with
/// prices off, where they are turned on.
pub fn note_without_prices(why: NoPrices) -> [String; 2] {
    let (what, then) = match why {
        NoPrices::Off => ("Prices are off:", "turn on in Expedition Helper"),
        _ => ("No prices this time:", why.short()),
    };
    [what.to_string(), then.to_string()]
}

// ---------------------------------------------------------------------------
// The last list's result.

/// Which row of the last list is worth the most.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome<'a> {
    /// No list was read since the app started; `prices_on` says whether the
    /// next one can have values.
    NothingRead {
        prices_on: bool,
    },
    /// `rewards`, with their quantities, share `amount` under `tag`.
    Dearest {
        tag: Tag,
        rewards: &'a [&'a str],
        amount: &'a str,
    },
    /// One row in all.
    OneRow {
        reward: &'a str,
        amount: &'a str,
    },
    NonePriced,
    /// The same because prices are off: a row has an exchange id.
    PricesOff,
}

impl Outcome<'_> {
    pub fn line(&self) -> Line {
        Line::plain(match self {
            Outcome::NothingRead { prices_on } => format!(
                "None read yet. The next list you open is written here, {}.",
                if *prices_on {
                    "with every value the labels show"
                } else {
                    "without values while prices are off"
                }
            ),
            Outcome::Dearest {
                tag,
                rewards,
                amount,
            } => format!(
                "{}: {}, {amount}{}.",
                tag.words(),
                and_list(rewards).unwrap_or_default(),
                if rewards.len() > 1 { " each" } else { "" },
            ),
            Outcome::OneRow { reward, amount } => format!("One row: {reward}, {amount}."),
            Outcome::NonePriced => "No row has a price.".to_string(),
            Outcome::PricesOff => "No row has a price: prices are off.".to_string(),
        })
    }
}

impl LastList {
    /// Before the first list.
    pub fn nothing_read(prices_on: bool) -> LastList {
        LastList {
            result: Outcome::NothingRead { prices_on }.line(),
            because: None,
            rows: Vec::new(),
            runes: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eh_core::Runes;

    /// Each sentence as the design writes it, so a change to either shows.
    #[test]
    fn the_status_line_speaks_the_designs_words() {
        let failed = |task, call: &str| Status::CallFailed {
            task,
            call: call.to_string(),
        };
        let cases = [
            (Status::Off, "Off: the app is not looking at the screen."),
            (
                Status::NotInFront,
                "Waiting for Path of Exile 2 to be in front.",
            ),
            (Status::FirstLook, "Looking at the game."),
            (
                Status::Ready,
                "Ready: no list seen. Open one at an Expedition Remnant.",
            ),
            (Status::Reading, "Reading the list."),
            (
                Status::Labels { count: 5 },
                "5 labels beside the list; they step aside for the mouse.",
            ),
            (
                Status::Labels { count: 1 },
                "1 label beside the list; it steps aside for the mouse.",
            ),
            (
                Status::NoRoom,
                "No room for the labels: the last list is below.",
            ),
            (
                Status::NoEnglishOcr,
                "! Can't read any list: Windows has no English OCR. Add it in Windows, then start the app again.",
            ),
            (
                failed(Task::FindTheWindow, "GetClientRect"),
                "! Can't find the game's window: GetClientRect failed.",
            ),
            (
                failed(Task::SeeTheGame, "BitBlt"),
                "! Can't see the game: BitBlt failed.",
            ),
            (
                failed(Task::ReadTheList, "RecognizeAsync"),
                "! Can't read the list: RecognizeAsync failed.",
            ),
            (
                failed(Task::ShowTheLabels, "ShowWindow"),
                "! Can't show the labels: ShowWindow failed.",
            ),
            (
                Status::UnplacedSize {
                    width: 1280,
                    height: 720,
                },
                "! Can't look for the list: its place is not known for a game window of 1280x720. Try another size.",
            ),
            (
                Status::BlackCopies,
                "! Can't see the game: 10 black copies in a row. It has to run windowed or borderless.",
            ),
            (
                Status::NoRowsFound,
                "! Can't read the list: something like it is open, but no rows were found in it.",
            ),
            (
                Status::NoTextRead { rows: 5 },
                "! Can't read the list: its 5 rows gave no text. Open it again for another try.",
            ),
            (
                Status::NoTextRead { rows: 1 },
                "! Can't read the list: its one row gave no text. Open it again for another try.",
            ),
            (
                Status::Unsettled,
                "! Can't read the list: 5 seconds of reads, no two alike. Open it again for another try.",
            ),
        ];
        for (status, want) in cases {
            let line = status.line();
            assert_eq!(line.text, want);
            assert_eq!(line.warning, want.starts_with('!'), "{want}");
        }
    }

    #[test]
    fn the_prices_line_speaks_the_designs_words() {
        let hour_end = "15:00 UTC, 2026-12-28";
        let league = "Standard";
        let none = |why| PricesState::None {
            why,
            hour_end,
            league,
        };
        let cases = [
            (
                PricesState::Asking { hour_end },
                "Asking GGG's exchange data for the hour to 15:00 UTC, 2026-12-28.",
            ),
            (
                PricesState::In {
                    hour_end,
                    age: Some(2 * 3600 + 3599),
                },
                "Prices from the hour to 15:00 UTC, 2026-12-28, 2 hours old.",
            ),
            (
                PricesState::In {
                    hour_end,
                    age: None,
                },
                "Prices from the hour to 15:00 UTC, 2026-12-28.",
            ),
            (
                none(NoPrices::Off),
                "Prices are off. Turn on \"Get prices\" for values and other leagues.",
            ),
            (
                none(NoPrices::NoAnswer),
                "! No prices: no answer from GGG. The app asks again at its next start, or when you turn prices off and on.",
            ),
            (
                none(NoPrices::AskedToWait),
                "! No prices: GGG asked to wait. The app asks again at its next start, or when you turn prices off and on in an hour.",
            ),
            (
                none(NoPrices::NotUnderstood),
                "! No prices: answer not understood. The app asks again at its next start, or when you turn prices off and on in an hour.",
            ),
            (
                none(NoPrices::ClockBehind),
                "! No prices: this PC's clock is behind the first hour the app asks for. Set the clock, then turn prices off and on.",
            ),
            (
                none(NoPrices::NoneForLeague),
                "! No prices for Standard: GGG's data for the hour to 15:00 UTC, 2026-12-28 holds no trades for it. If you play in another league, pick it above. The app asks again at its next start, or when you turn prices off and on in an hour.",
            ),
        ];
        for (state, want) in cases {
            let line = state.line();
            assert_eq!(line.text, want);
            assert_eq!(line.warning, want.starts_with('!'), "{want}");
        }
        assert_eq!(
            note_without_prices(NoPrices::ClockBehind),
            ["No prices this time:", "PC clock is behind"]
        );
        assert_eq!(
            note_without_prices(NoPrices::Off),
            ["Prices are off:", "turn on in Expedition Helper"]
        );
    }

    #[test]
    fn an_age_is_whole_hours_then_days() {
        let hour = 3600;
        for (seconds, want) in [
            (0, "less than an hour old"),
            (hour, "1 hour old"),
            (2 * hour - 1, "1 hour old"),
            (23 * hour, "23 hours old"),
            (24 * hour, "1 day old"),
            (47 * hour, "1 day old"),
            (72 * hour, "3 days old"),
        ] {
            assert_eq!(age_words(seconds), want);
        }
    }

    #[test]
    fn a_row_says_the_same_on_its_label_and_in_the_last_list() {
        let text = |lines: Vec<LabelLine>| -> Vec<String> {
            lines
                .iter()
                .map(|l| l.parts.iter().map(|p| p.text.as_str()).collect())
                .collect()
        };
        let value = RowAnswer::Value {
            amount: "45 Exalted",
            few_trades: true,
        };
        assert_eq!(text(value.label_lines()), ["45 Exalted, few trades"]);
        // The value and what weakens it are told apart by their tone.
        let tones: Vec<Tone> = value.label_lines()[0]
            .parts
            .iter()
            .map(|p| p.tone)
            .collect();
        assert_eq!(tones, [Tone::Value, Tone::Aside]);
        let row = value.list_row(1, "2x Runic Alloy", Some(Tag::HighestKnown));
        assert_eq!(row.reward.text, "2x Runic Alloy");
        assert_eq!(row.value.as_deref(), Some("45 Exalted"));
        assert_eq!(row.detail.as_deref(), Some("few trades"));
        assert_eq!(row.tag.unwrap().plate, Plate::Outlined);

        for (why, want) in [
            (NoValue::DependsOnTheItem, "depends on the item"),
            (NoValue::NotInTheHour, "none in the hour's data"),
            (NoValue::NotInTheData, "not in the app's data"),
        ] {
            let answer = RowAnswer::NoValue(why);
            assert_eq!(text(answer.label_lines()), ["No price", want]);
            let row = answer.list_row(1, "Unique Ring", None);
            assert_eq!(row.value.as_deref(), Some("No price"));
            assert_eq!(row.detail.as_deref(), Some(want));
        }
        assert_eq!(text(RowAnswer::NotYet.label_lines()), ["No price yet"]);
        assert_eq!(text(RowAnswer::NoPrices.label_lines()), ["No price"]);

        assert_eq!(
            text(RowAnswer::Unread.label_lines()),
            ["Can't read this one"]
        );
        let row = RowAnswer::Unread.list_row(4, "", None);
        assert_eq!(row.reward.text, "Row 4: can't read this one");
        assert!(row.reward.warning);
        assert_eq!((row.value, row.detail), (None, None));
    }

    fn texts(lines: &[LabelLine]) -> Vec<String> {
        let text = |l: &LabelLine| l.parts.iter().map(|p| p.text.as_str()).collect();
        lines.iter().map(text).collect()
    }

    fn rune(name: &str) -> &'static Rune {
        Runes::shipped().rune(name).expect("a rune")
    }

    /// The design's two tables, and the last list's line for each.
    #[test]
    fn a_rune_says_the_same_on_its_label_and_in_the_last_list() {
        for (name, full, short) in [
            ("Power", "take it", "take it"),
            ("Death", "good to pass on", "good"),
            ("Protective", "avoid if ranged", "not if ranged"),
            ("Bloodletting", "avoid if leeching", "not if leech"),
            ("Toxic", "risky", "risky"),
        ] {
            let answer = RuneAnswer::Runes(vec![rune(name)]);
            let [first, second, third] = answer.label_forms();
            assert_eq!(texts(&first), [name, full]);
            assert_eq!(texts(&second), [format!("{name}: {short}")]);
            assert_eq!(third, second);
            assert_eq!(answer.list_lines(), [format!("{name}: {full}")]);
        }
        let named = |names: &[&str]| RuneAnswer::Runes(names.iter().map(|n| rune(n)).collect());
        for form in named(&["Tidal"]).label_forms() {
            assert_eq!(texts(&form), ["Tidal"], "no verdict");
        }
        assert_eq!(named(&["Tidal"]).list_lines(), ["Tidal"]);

        let two = named(&["Power", "Tidal"]);
        let [first, second, third] = two.label_forms();
        assert_eq!(texts(&first), ["Power: take it", "Tidal"]);
        assert_eq!(second, first);
        assert_eq!(texts(&third), ["2 runes: see the app"]);
        assert_eq!(two.list_lines(), ["Power: take it", "Tidal"]);
        let three = named(&["Power", "Tidal", "Moon"]);
        for form in three.label_forms() {
            assert_eq!(texts(&form), ["3 runes: see the app"]);
        }
        assert_eq!(
            three.list_lines(),
            ["Power: take it", "Tidal", "Moon: risky"]
        );

        for (answer, words) in [
            (RuneAnswer::None, "Passes on none"),
            (RuneAnswer::NoOther, "No other rune"),
            (RuneAnswer::Unread, "Rune not read"),
        ] {
            for form in answer.label_forms() {
                assert_eq!(form, [line(&[(words, Tone::Aside)])]);
            }
            assert_eq!(answer.list_lines(), [words]);
        }
    }

    /// Where there is little room, too, a label says who should avoid the rune.
    #[test]
    fn the_short_words_carry_the_condition() {
        for (name, full, short) in [
            ("Bloodletting", "leeching", "leech"),
            ("Protective", "ranged", "ranged"),
            ("Adaptive", "one element", "one ele"),
            ("Stone", "physical", "physical"),
            ("Vision", "cursing", "cursing"),
            ("Prismatic", "elemental", "ele"),
            ("Ward", "culling", "culling"),
        ] {
            let answer = RuneAnswer::Runes(vec![rune(name)]);
            let [first, second, third] = answer.label_forms();
            assert_eq!(
                texts(&first),
                [name.to_string(), format!("avoid if {full}")]
            );
            assert_eq!(texts(&second), [format!("{name}: not if {short}")]);
            assert_eq!(third, second);
            assert_eq!(second[0].parts[1].tone, Tone::Note);
            assert_eq!(answer.list_lines(), [format!("{name}: avoid if {full}")]);
        }
        let conditional = all_runes()
            .into_iter()
            .filter(|r| r.verdict == Verdict::AvoidIf);
        assert_eq!(conditional.count(), 7, "all of them");
    }

    /// Bond, Life and Rebirth say what Tidal does, but for the name.
    #[test]
    fn a_rune_the_app_is_not_sure_of_is_its_name_alone() {
        let everything = |name: &str| {
            let runes = [rune(name)];
            let answer = RuneAnswer::Runes(runes.to_vec());
            let mut boxes = answer.label_forms().to_vec();
            boxes.push(every_row_lines(&runes));
            let said = ListRunes::of(&runes, std::slice::from_ref(&answer));
            assert_eq!(said.reasons, Vec::<String>::new(), "{name}");
            let every_row = said.every_row.expect("a sentence");
            (boxes, answer.list_lines(), every_row)
        };
        let (boxes, listed, every_row) = everything("Tidal");
        assert_eq!(boxes[0], [line(&[("Tidal", Tone::Note)])]);
        assert_eq!(listed, ["Tidal"]);
        assert_eq!(every_row, "Every row passes on Tidal.");
        for name in ["Bond", "Life", "Rebirth"] {
            let named = |text: &str| text.replace("Tidal", name);
            let mut boxes = boxes.clone();
            let lines = boxes.iter_mut().flatten();
            for part in lines.flat_map(|l| &mut l.parts) {
                part.text = named(&part.text);
            }
            let want = (boxes, vec![named(&listed[0])], named(&every_row));
            assert_eq!(everything(name), want, "{name}");
        }
    }

    /// Of every rune, in every form: the verdict is the app's own.
    #[test]
    fn no_text_a_player_sees_names_a_guide() {
        let names_one = |text: &str| text.to_lowercase().contains("guide");
        let runes = all_runes();
        let mut said = Vec::new();
        for two in runes.windows(2) {
            let answers = [
                RuneAnswer::Runes(vec![two[0]]),
                RuneAnswer::Runes(vec![two[1]]),
                RuneAnswer::Runes(two.to_vec()),
            ];
            for answer in &answers {
                said.extend(answer.label_forms().iter().flat_map(|form| texts(form)));
                said.extend(answer.list_lines());
            }
            said.extend(texts(&every_row_lines(two)));
            let list = ListRunes::of(two, &answers);
            said.extend(list.every_row);
            said.extend(list.reasons);
        }
        for rune in &runes {
            assert!(said.iter().any(|s| s == &full_words(rune)), "{}", rune.name);
        }
        let named: Vec<_> = said.iter().filter(|text| names_one(text)).collect();
        assert!(named.is_empty(), "{named:?}");
        assert!(names_one("Bond: Guides disagree"), "the control");
    }

    fn all_runes() -> Vec<&'static Rune> {
        let names = "Adaptive Arcane Bait Bloodletting Bond Celestial Cold \
            Cyclonic Death Earth Electrocuting Fire Life Lightning Momentum Moon Oath Opulent \
            Power Prismatic Protective Rage Rebirth Sky Soul Stone Tempest Tidal Time Toxic \
            Vision Volcanic Ward Wisdom";
        let runes: Vec<_> = names.split(' ').map(rune).collect();
        assert_eq!(runes.len(), 34);
        runes
    }

    /// Of every rune there is and every other answer: the words, the weight and
    /// the colours of a price are a price's alone.
    #[test]
    fn no_rune_label_reads_as_a_price() {
        let runes = all_runes();
        let mut answers = vec![RuneAnswer::None, RuneAnswer::NoOther, RuneAnswer::Unread];
        answers.extend(runes.iter().map(|r| RuneAnswer::Runes(vec![r])));
        answers.extend(runes.windows(2).map(|two| RuneAnswer::Runes(two.to_vec())));
        answers.push(RuneAnswer::Runes(runes[..3].to_vec()));

        let forms = answers.iter().flat_map(RuneAnswer::label_forms);
        let boxes = runes.iter().map(|rune| every_row_lines(&[rune]));
        let mut lines = 0;
        for line in forms.chain(boxes).flatten() {
            let text: String = line.parts.iter().map(|p| p.text.as_str()).collect();
            let said = text.to_lowercase();
            for of_a_price in [
                "best", "highest", "known", "price", "divine", "exalted", "trades", "worth",
            ] {
                assert!(!said.contains(of_a_price), "{text}");
            }
            // The one number is how many runes there are.
            let number = text.chars().any(|c| c.is_ascii_digit());
            assert_eq!(number, text.ends_with(" runes: see the app"), "{text}");
            for part in &line.parts {
                assert!(matches!(part.tone, Tone::Note | Tone::Aside), "{text}");
            }
            lines += 1;
        }
        assert!(lines > 200, "{lines}");
    }

    #[test]
    fn a_verdict_to_act_on_is_told_from_the_others() {
        let tones = |name: &str| {
            let [full, short, _] = RuneAnswer::Runes(vec![rune(name)]).label_forms();
            let tones = |l: &LabelLine| l.parts.iter().map(|p| p.tone).collect::<Vec<_>>();
            assert_eq!(tones(&full[0]), [Tone::Note]);
            assert_eq!(tones(&short[0])[..], [Tone::Note, tones(&full[1])[0]]);
            tones(&full[1])[0]
        };
        for (name, tone) in [
            ("Power", Tone::Note),
            ("Protective", Tone::Note),
            ("Death", Tone::Aside),
            ("Toxic", Tone::Aside),
        ] {
            assert_eq!(tones(name), tone, "{name}");
        }
    }

    #[test]
    fn the_last_list_says_why() {
        let of = |every_row: &[&str], rows: &[&[&str]]| {
            let all = |names: &[&str]| names.iter().map(|n| rune(n)).collect::<Vec<_>>();
            let rows: Vec<_> = rows.iter().map(|r| RuneAnswer::Runes(all(r))).collect();
            ListRunes::of(&all(every_row), &rows)
        };
        let said = of(
            &["Power"],
            &[&["Protective"], &["Tidal"], &["Protective", "Moon"]],
        );
        assert_eq!(
            said.every_row.as_deref(),
            Some("Every row passes on Power: take it.")
        );
        // In the order they come up, each once, and none for `Tidal`.
        assert_eq!(said.reasons.len(), 3, "{:?}", said.reasons);
        assert!(said.reasons[0].starts_with("Power, take it. Second only to Opulent"));
        assert_eq!(
            said.reasons[1],
            "Protective, avoid if ranged. Its monsters may raise shields that a ranged \
             character has to step inside of."
        );
        assert_eq!(
            said.reasons[2],
            "Moon, risky. A danger in the arena that you may have to walk around."
        );

        // A list without a verdict gives no reason.
        let said = of(&["Cyclonic"], &[&["Tidal"]]);
        assert_eq!(
            said,
            ListRunes {
                every_row: Some("Every row passes on Cyclonic.".to_string()),
                reasons: vec![]
            }
        );
        assert_eq!(of(&[], &[&["Tidal"]]).every_row, None);
    }

    #[test]
    fn what_is_missing_is_said_in_the_note_and_under_the_result() {
        let missing = |unpriced, unread, unseen| Missing {
            unpriced,
            unread,
            unseen,
        };
        let cases: [(Missing, &[&str], &str); 7] = [
            (
                missing(2, 0, Unseen::No),
                &["2 rows have no price"],
                "2 rows have no price, so none is marked best.",
            ),
            (
                missing(1, 0, Unseen::No),
                &["1 row has no price"],
                "1 row has no price, so none is marked best.",
            ),
            (
                missing(0, 1, Unseen::No),
                &["1 row did not read"],
                "1 row did not read, so none is marked best.",
            ),
            (
                missing(2, 1, Unseen::No),
                &["2 no price, 1 not read"],
                "2 rows have no price and 1 row did not read, so none is marked best.",
            ),
            (
                missing(0, 0, Unseen::Yes),
                &["More rows: scroll the list"],
                "More rows were not seen, so none is marked best.",
            ),
            (
                missing(0, 0, Unseen::Unknown),
                &["There may be more rows"],
                "There may be more rows, so none is marked best.",
            ),
            (
                missing(1, 2, Unseen::Yes),
                &["1 no price, 2 not read", "More rows: scroll the list"],
                "1 row has no price, 2 rows did not read and more rows were not seen, so none is marked best.",
            ),
        ];
        for (m, note, because) in cases {
            assert_eq!(m.note(), note);
            assert_eq!(m.because().as_deref(), Some(because));
            assert!(!m.nothing());
        }
        let whole = missing(0, 0, Unseen::No);
        assert!(whole.nothing());
        assert_eq!((whole.note(), whole.because()), (vec![], None));

        assert_eq!(
            note_out_of_view(Tag::EqualBest, Side::Above, "10 Divine"),
            ["Best is above:", "10 Divine, scroll up"]
        );
        assert_eq!(
            note_out_of_view(Tag::HighestKnown, Side::Below, "1.25 Divine"),
            ["Highest known is below:", "1.25 Divine, scroll down"]
        );
    }

    #[test]
    fn the_result_names_the_dearest_rewards() {
        let dearest = |tag, rewards: &[&str], amount: &str| {
            Outcome::Dearest {
                tag,
                rewards,
                amount,
            }
            .line()
            .text
        };
        assert_eq!(
            dearest(Tag::Best, &["10x Divine Orb"], "10 Divine"),
            "Best: 10x Divine Orb, 10 Divine."
        );
        assert_eq!(
            dearest(Tag::EqualBest, &["1x A", "2x B"], "1.25 Divine"),
            "Equal best: 1x A and 2x B, 1.25 Divine each."
        );
        assert_eq!(
            dearest(
                Tag::EqualHighestKnown,
                &["1x A", "2x B", "3x C"],
                "9 Exalted"
            ),
            "Equal highest known: 1x A, 2x B and 3x C, 9 Exalted each."
        );
        let one = Outcome::OneRow {
            reward: "2x Runic Alloy",
            amount: "45 Exalted",
        };
        assert_eq!(one.line().text, "One row: 2x Runic Alloy, 45 Exalted.");
        assert_eq!(Outcome::NonePriced.line().text, "No row has a price.");
        assert_eq!(
            Outcome::PricesOff.line().text,
            "No row has a price: prices are off."
        );
        assert_eq!(
            LastList::nothing_read(true).result.text,
            "None read yet. The next list you open is written here, with every value the labels show."
        );
        assert_eq!(
            LastList::nothing_read(false).result.text,
            "None read yet. The next list you open is written here, without values while prices are off."
        );
    }
}
