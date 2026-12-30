//! A list in words: the rows remembered of it, judged by the prices there are
//! now, as the main window's last list, as the labels beside it and as the
//! log's line. What the words are is [`crate::view`]'s.
//!
//! **What speaks for every row waits for every row** ([`RunesSaid`]): that all
//! pass on one rune, or none, is said of a list seen whole whose every row's
//! runes were named, and of no other. Until then each row says what its own
//! tiles show.
//!
//! **The rewards do not wait for the runes.** Of a list whose rewards settled
//! what is shown of its runes is a state of its own ([`ShownRunes`]): nothing
//! while they are waited for, that none was read once that took too long, or the
//! names as they settled. The log's line alone goes by the memory, so it can
//! name a rune before a label does.

use eh_core::memory::Entry;
use eh_core::{Carried, End, Mark, Memory, Ranking, Rune, Runes, WhyUnnamed, WhyUnread, Worth};
use eh_watch::Unseen;
use ep_prices::PriceTable;

use crate::place::{place, Place, RuneSet, Set, Words};
use crate::view::{
    every_row_lines, note_lines, note_out_of_view, note_without_prices, Labels, LastList, ListRow,
    ListRunes, Missing, NoPrices, NoValue, Outcome, Plate, RowAnswer, RuneAnswer, Side, Tag,
    NOTE_ASKING,
};

/// The prices of the league chosen as the app may use them now, `Ok(None)`
/// while they are asked for, or why there are none.
pub(crate) type PricesNow<'a> = Result<Option<&'a PriceTable>, NoPrices>;

/// What the labels and the last list say of the runes: one state for both.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) enum ShownRunes {
    /// No two looks agreed on them yet. Nothing is said, not even that they did
    /// not read, since nothing failed.
    #[default]
    Waiting,
    /// They were waited for too long: every row says that its rune did not read.
    /// Silence would say that no row passes one on.
    NotRead,
    /// What the memory held of each row, top to bottom, when two looks agreed,
    /// less the names that a later look took away.
    Settled(Vec<Option<Vec<Carried<'static>>>>),
}

/// The last list that settled, as it is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LastSettled {
    /// Its rewards. The runes in it are not for showing.
    pub(crate) memory: Memory<'static>,
    pub(crate) runes: ShownRunes,
}

/// The rows of a list that are on the screen, for their labels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Beside {
    /// Which remembered row the first of them is.
    pub(crate) first: usize,
    pub(crate) place: Place,
}

/// Why the last read did not read a row or did not name its runes; `None` for
/// what it did. For the log alone.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Whys {
    pub(crate) unread: Option<WhyUnread>,
    pub(crate) unnamed: Option<WhyUnnamed>,
}

/// What is said of a list's runes, when anything is.
struct RunesSaid {
    /// The runes that every row passes on.
    every_row: Vec<&'static Rune>,
    /// What each row says besides; none at all when no row passes on more.
    rows: Vec<RuneAnswer<'static>>,
}

impl RunesSaid {
    /// Of a list with so many `rows`. `None`: its runes are waited for, or it is
    /// known to pass on none.
    fn of(shown: &ShownRunes, rows: usize, rest: End) -> Option<RunesSaid> {
        let named = |k: usize| -> Option<Vec<&'static Rune>> {
            let ShownRunes::Settled(shown) = shown else {
                return None;
            };
            let runes = shown.get(k)?.as_ref()?;
            Some(runes.iter().map(|c: &Carried<'static>| c.rune).collect())
        };
        if *shown == ShownRunes::Waiting {
            return None;
        }
        let named: Vec<Option<Vec<&'static Rune>>> = (0..rows).map(named).collect();
        let all: Option<Vec<_>> = named.iter().cloned().collect();
        let whole = all.filter(|_| rest == End::Reached);
        let Some(mut whole) = whole else {
            let own = |runes: Option<Vec<&'static Rune>>| match runes {
                None => RuneAnswer::Unread,
                Some(none) if none.is_empty() => RuneAnswer::None,
                Some(runes) => RuneAnswer::Runes(runes),
            };
            return Some(RunesSaid {
                every_row: Vec::new(),
                rows: named.into_iter().map(own).collect(),
            });
        };
        if whole.iter().all(Vec::is_empty) {
            return None;
        }
        let mut every_row = Vec::new();
        for rune in whole.first().cloned().unwrap_or_default() {
            if whole.iter().all(|row| row.contains(&rune)) {
                every_row.push(rune);
                // Once from each: a row may pass on the same one twice.
                for row in &mut whole {
                    let at = row.iter().position(|r| *r == rune);
                    at.map(|at| row.remove(at));
                }
            }
        }
        if whole.iter().all(Vec::is_empty) {
            whole.clear();
        }
        let besides = |runes: Vec<&'static Rune>| match runes.is_empty() {
            false => RuneAnswer::Runes(runes),
            true if every_row.is_empty() => RuneAnswer::None,
            true => RuneAnswer::NoOther,
        };
        Some(RunesSaid {
            rows: whole.into_iter().map(besides).collect(),
            every_row,
        })
    }
}

/// See the module.
pub(crate) struct Judged<'a> {
    memory: &'a Memory<'static>,
    rows: &'a [Entry<'static>],
    worths: Vec<Worth>,
    ranking: Ranking,
    prices: PricesNow<'a>,
    runes: Option<RunesSaid>,
}

fn tag_of(mark: Mark) -> Tag {
    match (mark.certain, mark.shared) {
        (true, false) => Tag::Best,
        (true, true) => Tag::EqualBest,
        (false, false) => Tag::HighestKnown,
        (false, true) => Tag::EqualHighestKnown,
    }
}

impl<'a> Judged<'a> {
    /// `runes`: what is shown of them. The log's line needs none.
    pub(crate) fn of(
        memory: &'a Memory<'static>,
        runes: &ShownRunes,
        prices: PricesNow<'a>,
    ) -> Judged<'a> {
        let rows = memory.rows();
        let table = prices.ok().flatten();
        let worth = |row: &Entry<'_>| Worth::of(row.read.as_ref(), table);
        let worths: Vec<Worth> = rows.iter().map(worth).collect();
        Judged {
            memory,
            rows,
            ranking: Ranking::of(&worths, memory.rest()),
            worths,
            prices,
            runes: RunesSaid::of(runes, rows.len(), memory.rest()),
        }
    }

    fn answer(&self, k: usize) -> RowAnswer<'_> {
        match &self.worths[k] {
            Worth::Value {
                amount, few_trades, ..
            } => RowAnswer::Value {
                amount,
                few_trades: *few_trades,
            },
            Worth::DependsOnTheItem => RowAnswer::NoValue(NoValue::DependsOnTheItem),
            Worth::NotInTheHour => RowAnswer::NoValue(NoValue::NotInTheHour),
            Worth::NotInTheData => RowAnswer::NoValue(NoValue::NotInTheData),
            Worth::NoPrices if self.prices.is_err() => RowAnswer::NoPrices,
            Worth::NoPrices => RowAnswer::NotYet,
            Worth::Unread => RowAnswer::Unread,
        }
    }

    fn tag(&self, k: usize) -> Option<Tag> {
        let mark = self.ranking.mark?;
        self.ranking.dearest.contains(&k).then(|| tag_of(mark))
    }

    /// What the highest amount is, when a row has one.
    fn highest(&self) -> Option<&str> {
        self.worths[*self.ranking.dearest.first()?].amount()
    }

    /// `2x Runic Alloy`; empty for a row that did not read.
    fn reward(&self, k: usize) -> String {
        self.rows[k].read.map(|r| r.words()).unwrap_or_default()
    }

    fn missing(&self) -> Missing {
        Missing {
            unpriced: self.ranking.unpriced,
            unread: self.ranking.unread,
            unseen: match self.ranking.rest {
                End::Reached => Unseen::No,
                End::MoreRows => Unseen::Yes,
                End::Unknown => Unseen::Unknown,
            },
        }
    }

    /// The main window's last list.
    pub(crate) fn last_list(&self) -> LastList {
        let rewards: Vec<String> = self
            .ranking
            .dearest
            .iter()
            .map(|k| self.reward(*k))
            .collect();
        let rewards: Vec<&str> = rewards.iter().map(String::as_str).collect();
        let result = match (self.highest(), self.ranking.mark) {
            (Some(amount), Some(mark)) => Outcome::Dearest {
                tag: tag_of(mark),
                rewards: &rewards,
                amount,
            },
            (Some(amount), None) => Outcome::OneRow {
                reward: rewards[0],
                amount,
            },
            // The switch is no reason for a list that no price could help.
            (None, _)
                if self.prices == Err(NoPrices::Off) && self.worths.contains(&Worth::NoPrices) =>
            {
                Outcome::PricesOff
            }
            (None, _) => Outcome::NonePriced,
        };
        let said = self.runes.as_ref();
        let runes = |k: usize| match said.and_then(|said| said.rows.get(k)) {
            // One that did not read says so, and no more.
            Some(runes) if self.answer(k) != RowAnswer::Unread => runes.list_lines(),
            _ => Vec::new(),
        };
        let row = |k: usize| ListRow {
            runes: runes(k),
            ..self.answer(k).list_row(k + 1, &self.reward(k), self.tag(k))
        };
        LastList {
            result: result.line(),
            because: self.ranking.mark.and_then(|_| self.missing().because()),
            rows: (0..self.rows.len()).map(row).collect(),
            runes: said.map(|said| {
                ListRunes::of(&said.every_row, &said.rows, Runes::shipped().guides_read())
            }),
        }
    }

    /// The labels beside the rows on the screen, or `None` without room.
    pub(crate) fn labels(&self, beside: &Beside) -> Option<Labels> {
        let on_screen = beside.first..beside.first + beside.place.rows.len();
        if on_screen.end > self.rows.len() {
            return None;
        }
        let labels: Vec<Words> = on_screen
            .clone()
            .map(|k| Words {
                tag: self.tag(k).map(Tag::view),
                lines: self.answer(k).label_lines(),
            })
            .collect();
        let outlined = |w: &Words| w.tag.as_ref().is_some_and(|t| t.plate == Plate::Outlined);
        let runes = self.runes.as_ref().map(|said| RuneSet {
            labels: match said.rows.get(on_screen.clone()) {
                Some(rows) => rows.iter().map(RuneAnswer::label_forms).collect(),
                None => Vec::new(),
            },
            every_row: every_row_lines(&said.every_row),
        });
        let set = Set {
            wide: labels.iter().any(outlined) || on_screen.clone().any(|k| self.answer(k).wide()),
            labels,
            note: note_lines(&self.note(on_screen)),
            runes,
        };
        place(&beside.place, &set)
    }

    /// The note's lines, with these rows on the screen.
    fn note(&self, on_screen: std::ops::Range<usize>) -> Vec<String> {
        let (Some(mark), Some(amount)) = (self.ranking.mark, self.highest()) else {
            // No row has a price, or there is only one row. A reason all rows
            // share is said here, once.
            let waits = |k: usize| self.worths[k] == Worth::NoPrices;
            return match self.prices {
                Err(why) if on_screen.clone().any(waits) => note_without_prices(why).to_vec(),
                Ok(None) if on_screen.clone().any(waits) => vec![NOTE_ASKING.to_string()],
                _ => Missing {
                    unpriced: 0,
                    unseen: Unseen::No,
                    ..self.missing()
                }
                .note(),
            };
        };
        let mut lines = Vec::new();
        let dearest = &self.ranking.dearest;
        if !dearest.iter().any(|k| on_screen.contains(k)) {
            // How many rows away each is; the nearest is said.
            let away = |k: &usize| match k.checked_sub(on_screen.end) {
                Some(below) => (below + 1, Side::Below),
                None => (on_screen.start - k, Side::Above),
            };
            if let Some((_, side)) = dearest.iter().map(away).min_by_key(|(rows, _)| *rows) {
                lines.extend(note_out_of_view(tag_of(mark), side, amount));
            }
        }
        lines.extend(self.missing().note());
        lines
    }

    /// The runes a row passes on, for the log: their names, or why there is
    /// none. All of them, also one that every row has. `unnamed` is the last
    /// read's reason; a refusal that is remembered goes before it, since that
    /// one keeps the names away.
    fn runes_logged(&self, k: usize, unnamed: Option<WhyUnnamed>) -> String {
        let name = |c: &Carried<'_>| match c.fixed {
            true => format!("{} (fixed)", c.rune.name),
            false => c.rune.name.clone(),
        };
        match &self.rows[k].runes {
            Some(runes) if runes.is_empty() => "passes on none".to_string(),
            Some(runes) => {
                let names: Vec<String> = runes.iter().map(name).collect();
                format!("passes on {}", names.join(" and "))
            }
            None => {
                // The last read has a reason for each one that is not refused.
                let why = self.memory.refused(k).or(unnamed);
                let why = why.unwrap_or(WhyUnnamed::RowUnread);
                format!("runes not named: {}", why.words())
            }
        }
    }

    /// The log's line about the rows on the screen: each one's reward,
    /// quantity, price and value and the runes it passes on, from the app's data
    /// and the prices alone, or why it did not read and why its runes have no
    /// name. `whys` has that of each row the last read shows; `first` is the
    /// first of them.
    pub(crate) fn log_line(&self, first: usize, whys: &[Whys]) -> String {
        let row = |k: usize| {
            let Whys { unread, unnamed } = whys[k - first];
            let said = match &self.worths[k] {
                Worth::Unread => {
                    // One that read and has no worth all the same lacks its
                    // quantity (`Worth::of`).
                    let why = unread.unwrap_or(WhyUnread::NoQuantity);
                    return format!("row {} did not read ({})", k + 1, why.words());
                }
                Worth::Value {
                    each,
                    exalted,
                    amount,
                    few_trades,
                } => format!(
                    "{each:.4} each, {exalted:.4} in all, shown as {amount}{}",
                    if *few_trades { ", few trades" } else { "" }
                ),
                Worth::DependsOnTheItem => NoValue::DependsOnTheItem.words().to_string(),
                Worth::NotInTheHour => NoValue::NotInTheHour.words().to_string(),
                Worth::NotInTheData => NoValue::NotInTheData.words().to_string(),
                Worth::NoPrices => match self.prices {
                    Err(why) => why.short().to_string(),
                    Ok(_) => "no prices yet".to_string(),
                },
            };
            let runes = self.runes_logged(k, unnamed);
            format!("{} ({said}), {runes}", self.reward(k))
        };
        let rows: Vec<String> = (first..first + whys.len())
            .filter(|k| *k < self.rows.len())
            .map(row)
            .collect();
        let rest = match self.ranking.rest {
            End::Reached => "all of the list",
            End::MoreRows => "more rows not seen",
            End::Unknown => "maybe more rows",
        };
        format!(
            "list: rows {} to {} of {} read, {rest}: {}",
            first + 1,
            first + rows.len(),
            self.rows.len(),
            rows.join("; ")
        )
    }
}
