//! When the app asks GitHub whether a newer version is out, and what installs
//! one. The logic is `ep-update`'s ([`Updater`]), the same in the sister apps;
//! here is who may start what:
//!
//! - **A check** goes out from the command *Check now* and, with
//!   *Automatically check for updates* on, when one is due: at the start, when
//!   the switch goes on, and on the app's slow tick. Due is what `ep-update`
//!   says: no check has started in this run yet, the last one started a day
//!   ago, or the last was an automatic one that failed an hour ago. So the
//!   switch sends nothing if a check already started in this run.
//! - **The permission** is read and the automatic check begun under one lock,
//!   the state's ([`App::begin_automatic`]): many moves of the switch at once
//!   are one check, and none begins once it is off.
//! - **An install** starts from its command alone, and so does a download.
//!   Finished, it asks the shell to quit; the glue starts the new version once
//!   the app has shut down ([`App::restart_requested`]).
//!
//! What the section *Updates* shows goes to the main window by itself and is no
//! part of the [`View`](crate::View): the label window has none of it.

use std::sync::atomic::Ordering;
use std::sync::{Arc, Weak};

use ep_update::{
    outcome_line, started_line, Answer, AppSettingsView, Begin, InstallEvents, Product,
    TransportError, UpdateConfig, Updater, EXPEDITION_HELPER,
};

use super::{lock, App, State};

/// What the updates are made of.
pub struct UpdateSetup {
    /// The way to GitHub and the running exe. Without the one no check sends
    /// anything, without the other nothing is installed.
    pub config: UpdateConfig,
    /// Whose releases are read. The tests' has the exe name that the shared
    /// signature fixture is signed for.
    pub product: Product,
}

impl Default for UpdateSetup {
    fn default() -> Self {
        UpdateSetup {
            config: UpdateConfig::default(),
            product: EXPEDITION_HELPER,
        }
    }
}

impl App {
    /// What the section *Updates* shows, as it stands now.
    pub fn app_settings(&self) -> AppSettingsView {
        let on = lock(&self.state).settings.check_updates;
        self.updater.view(on)
    }

    /// *Check now*: one request, whatever the switch says. Nothing while a
    /// check or an install runs.
    pub fn check_for_updates(self: &Arc<Self>) {
        let begin = self.updater.begin_manual(self.steady_ms());
        self.check(true, begin);
    }

    /// Installs the newer version found: downloads it, checks its signature,
    /// puts it in place and asks for the restart, on a thread of its own.
    /// Refused, with the reason, while a check or an install runs and without a
    /// signed newer version.
    pub fn install_update(self: &Arc<Self>) -> Result<(), String> {
        let events = Arc::new(Events(Arc::downgrade(self)));
        self.updater
            .install(events)
            .map_err(|refused| refused.reason)
    }

    /// Stops the download, if one runs.
    pub fn cancel_update(&self) {
        self.updater.cancel_install();
    }

    /// Whether the app quits for a version just installed, which then has to be
    /// started.
    pub fn restart_requested(&self) -> bool {
        self.restart_requested.load(Ordering::SeqCst)
    }

    /// Begins the automatic check if the switch is on and one is due. What it
    /// gives goes to [`App::check`], once the state's lock is let go.
    pub(super) fn begin_automatic(&self, state: &State) -> Begin {
        let on = state.settings.check_updates;
        self.updater.begin_auto(self.steady_ms(), on)
    }

    /// The slow tick's part.
    pub(super) fn check_if_due(self: &Arc<Self>) {
        let begin = self.begin_automatic(&lock(&self.state));
        self.check(false, begin);
    }

    /// Sends the request of a check that was begun, on a thread of its own.
    pub(super) fn check(self: &Arc<Self>, manual: bool, begin: Begin) {
        let Begin::Run(transport) = begin else {
            return;
        };
        self.diag(started_line(manual));
        self.send_app_settings();
        let Some(transport) = transport else {
            return self.checked(manual, Err(TransportError::Unsupported));
        };
        let app = Arc::downgrade(self);
        let spawned = Updater::spawn(transport, move |answer| {
            if let Some(app) = app.upgrade() {
                app.checked(manual, answer);
            }
        });
        if let Err(e) = spawned {
            self.diag(&format!("error: updates: no thread: {e}"));
            let code = e.raw_os_error().unwrap_or_default().unsigned_abs();
            self.checked(manual, Err(TransportError::Other(code)));
        }
    }

    /// What a check came to; dropped once the app has stopped.
    fn checked(&self, manual: bool, answer: Result<Answer, TransportError>) {
        let now = self.steady_ms();
        if let Some(outcome) = self.updater.finish(now, manual, answer) {
            self.diag(&outcome_line(&outcome, self.updater.running()));
            self.send_app_settings();
        }
    }

    /// Sends the main window what the section shows now, unless it was the last
    /// thing sent or the app has stopped. One at a time, the newest last, as
    /// [`App::send`] does it for the view.
    pub(super) fn send_app_settings(&self) {
        let mut sent = lock(&self.sent_app_settings);
        if self.stopped() {
            return;
        }
        let now = self.app_settings();
        if sent.as_ref() != Some(&now) {
            self.shell.send_app_settings(&now);
            *sent = Some(now);
        }
    }

    /// The clock `ep-update` counts by: one that nobody can set.
    fn steady_ms(&self) -> u64 {
        u64::try_from(self.shell.steady().as_millis()).unwrap_or(u64::MAX)
    }
}

/// What a running install tells the app, which it does not keep alive.
struct Events(Weak<App>);

impl InstallEvents for Events {
    fn changed(&self) {
        if let Some(app) = self.0.upgrade() {
            app.send_app_settings();
        }
    }

    fn diag(&self, line: &str) {
        if let Some(app) = self.0.upgrade() {
            app.diag(line);
        }
    }

    fn restart(&self) {
        if let Some(app) = self.0.upgrade() {
            app.restart_requested.store(true, Ordering::SeqCst);
            app.shell.quit_to_restart();
        }
    }
}
