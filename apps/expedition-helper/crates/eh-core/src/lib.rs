//! The expedition helper's rules, with no screen, clock, network or Tauri:
//! what a Runeshape combination may give ([`rewards`]) and, in time, how a
//! row's text becomes a quantity and a reward, what the row is worth and
//! which row is the best.
//!
//! What a price is stays `ep-prices`' rule; this crate only knows by which id
//! the exchange data names a reward.

#![forbid(unsafe_code)]

pub mod rewards;

pub use rewards::{Kind, Reward, Rewards};
