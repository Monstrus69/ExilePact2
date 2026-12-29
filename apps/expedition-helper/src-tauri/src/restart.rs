//! The app's own exe: where it is, what an install leaves beside it, and the
//! start of the new version once the app has shut down. This is the one process
//! the app ever starts (tests/test_expedition_helper_guard.py).

use std::env;
use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::Arc;

use eh_app::ep_update::spawn_cleanup;
use eh_app::App;

/// The exe's path and this run's arguments, taken once, at the start: an
/// install renames the file that runs, and Windows would then give the renamed
/// one.
pub struct OwnExe {
    path: Result<PathBuf, String>,
    args: Vec<OsString>,
}

impl OwnExe {
    pub fn taken_now() -> OwnExe {
        OwnExe {
            path: env::current_exe().map_err(|e| e.kind().to_string()),
            args: env::args_os().skip(1).collect(),
        }
    }

    pub fn path(&self) -> Option<PathBuf> {
        self.path.clone().ok()
    }

    /// Removes what an install left at the last run, on a thread of its own.
    pub fn clean_up(&self, app: &Arc<App>) {
        let path = match &self.path {
            Ok(path) => path.clone(),
            Err(e) => {
                return app.diag(&format!(
                    "updates: the exe's path is not known ({e}); updates cannot be installed"
                ))
            }
        };
        let later = Arc::downgrade(app);
        let spawned = spawn_cleanup(path, move |line| {
            if let Some(app) = later.upgrade() {
                app.diag(&line);
            }
        });
        if let Err(e) = spawned {
            app.diag(&format!("updates: cleanup did not start ({})", e.kind()));
        }
    }

    /// Starts the version just installed, with this run's arguments, if an
    /// install asked for it. Called at the very end: the app has shut down, and
    /// the single-instance plugin has let go of its name.
    pub fn start_the_new_version(&self, app: &App) {
        if !app.restart_requested() {
            return;
        }
        let started = match &self.path {
            Ok(path) => std::process::Command::new(path)
                .args(&self.args)
                .spawn()
                .map_err(|e| e.kind().to_string()),
            Err(e) => Err(e.clone()),
        };
        app.diag(&match started {
            Ok(_) => "updates: started the new version".to_string(),
            Err(e) => format!("updates: restart failed: the new version did not start ({e})"),
        });
    }
}
