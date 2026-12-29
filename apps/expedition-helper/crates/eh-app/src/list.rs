//! A list in words: the rows remembered of it, judged by the prices there are
//! now, as the main window's last list, as the labels beside it and as the
//! log's line. What the words are is [`crate::view`]'s.

use eh_core::{End, Mark, Memory, Ranking, RowRead, WhyUnread, Worth};
use eh_watch::Unseen;
use ep_prices::PriceTable;

use crate::place::{place, Place, Set, Words};
use crate::view::{
    note_lines, note_out_of_view, note_without_prices, Labels, LastList, Missing, NoPrices,
    NoValue, Outcome, Plate, RowAnswer, Side, Tag, NOTE_ASKING,
};

/// The prices of the league chosen as the app may use them now, `Ok(None)`
/// while they are asked for, or why there are none.
pub(crate) type PricesNow<'a> = Result<Option<&'a PriceTable>, NoPrices>;

/// The rows of a list that are on the screen, for their labels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Beside {
    /// Which remembered row the first of them is.
    pub(crate) first: usize,
    pub(crate) place: Place,
}

/// See the module.
pub(crate) struct Judged<'a> {
    rows: &'a [Option<RowRead<'static>>],
    worths: Vec<Worth>,
    ranking: Ranking,
    prices: PricesNow<'a>,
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
    pub(crate) fn of(memory: &'a Memory<'static>, prices: PricesNow<'a>) -> Judged<'a> {
        let rows = memory.rows();
        let table = prices.ok().flatten();
        let worth = |row: &Option<RowRead<'_>>| Worth::of(row.as_ref(), table);
        let worths: Vec<Worth> = rows.iter().map(worth).collect();
        Judged {
            rows,
            ranking: Ranking::of(&worths, memory.rest()),
            worths,
            prices,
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
        self.rows[k].map(|r| r.words()).unwrap_or_default()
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
        LastList {
            result: result.line(),
            because: self.ranking.mark.and_then(|_| self.missing().because()),
            rows: (0..self.rows.len())
                .map(|k| self.answer(k).list_row(k + 1, &self.reward(k), self.tag(k)))
                .collect(),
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
        let set = Set {
            wide: labels.iter().any(outlined) || on_screen.clone().any(|k| self.answer(k).wide()),
            labels,
            note: note_lines(&self.note(on_screen)),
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

    /// The log's line about the rows on the screen: each one's reward,
    /// quantity, price and value, from the app's data and the prices alone, or
    /// why it did not read. `unread` has that of each row the last read shows,
    /// `None` for one it read; `first` is the first of them.
    pub(crate) fn log_line(&self, first: usize, unread: &[Option<WhyUnread>]) -> String {
        let row = |k: usize| {
            let said = match &self.worths[k] {
                Worth::Unread => {
                    // One that read and has no worth all the same lacks its
                    // quantity (`Worth::of`).
                    let why = unread[k - first].unwrap_or(WhyUnread::NoQuantity);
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
            format!("{} ({said})", self.reward(k))
        };
        let rows: Vec<String> = (first..first + unread.len())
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
