//! The expedition helper's logic, with no Tauri dependency: the settings and
//! the store ([`settings`], [`store`]), the league and the price request
//! ([`league`], [`prices`]), when to look at the game ([`watch`]), what a list
//! says and where its labels go (`list`, `place`), the view both windows draw
//! and its words ([`view`]), the traits the Tauri glue implements ([`glue`])
//! and the app that ties them together ([`App`]), with the update checks and
//! the install (`app/updates.rs`).
//!
//! Rust decides, the pages render: every word on a page is written here, but
//! for the update lines, which are `ep-update`'s.

#![forbid(unsafe_code)]

mod app;
pub mod glue;
pub mod league;
mod list;
mod place;
pub mod prices;
pub mod settings;
pub mod store;
pub mod view;
pub mod watch;

pub use app::{App, AppConfig, Looking, UpdateSetup, TICK_EVERY, WATCH_STOP_DEADLINE};
pub use eh_core;
pub use eh_watch;
pub use ep_update;
pub use glue::{Answer, AskError, CallFailed, Client, Screen, Shell};
pub use settings::Settings;
pub use store::{Store, StoreError};
pub use view::{Theme, View};
pub use watch::Watch;
