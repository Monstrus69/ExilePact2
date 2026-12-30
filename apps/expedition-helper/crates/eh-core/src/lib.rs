//! The expedition helper's rules, with no screen, clock, network or Tauri:
//! what a Runeshape combination may give ([`rewards`]), how a row's text
//! becomes a quantity and a reward ([`row`]), what the row is worth and which
//! row may be called the best ([`worth`]), what is remembered of a list that
//! scrolls ([`memory`]), and which rune a row passes on ([`runes`]).
//!
//! What a price is stays `ep-prices`' rule; this crate only knows by which id
//! the exchange data names a reward.

#![forbid(unsafe_code)]

pub mod memory;
pub mod rewards;
pub mod row;
pub mod runes;
pub mod worth;

pub use memory::{End, Memory, Stretch, Unnamed};
pub use rewards::{Kind, Reward, Rewards};
pub use row::{read_or_why, read_row, RowRead, WhyUnread};
pub use runes::{Carried, Contradicts, PassedOn, Rune, Runes, Verdict, WhyUnnamed};
pub use worth::{amount_words, Mark, Ranking, Worth};
