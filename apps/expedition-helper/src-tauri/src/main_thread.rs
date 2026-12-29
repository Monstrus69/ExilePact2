//! Calls that only the main thread may make, which owns the windows, with
//! their outcome: `eh-app` names a call that failed, so it waits for each.
//!
//! One that is reported as failed for want of an answer never runs later: the
//! caller and the main thread take its turn, whoever comes first, so a label
//! window that was given up on cannot come up afterwards.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{sync_channel, RecvTimeoutError};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eh_app::{App, CallFailed};
use tauri::{AppHandle, Manager as _};

/// How long a call waits for the main thread, which only runs the windows.
const PATIENCE: Duration = Duration::from_secs(2);
/// How often the wait looks whether the app is closing: the main thread then
/// waits for the thread that waits for it.
const GLANCE: Duration = Duration::from_millis(50);

#[derive(Clone)]
pub struct MainThread(AppHandle);

impl MainThread {
    pub fn new(app: &AppHandle) -> MainThread {
        MainThread(app.clone())
    }

    /// Runs `call` on the main thread, at once when it is the calling one, and
    /// gives its outcome.
    pub fn call<T: Send + 'static>(
        &self,
        call: impl FnOnce(&AppHandle) -> Result<T, CallFailed> + Send + 'static,
    ) -> Result<T, CallFailed> {
        let app = self.0.clone();
        let closing = || {
            let running = self.0.try_state::<Arc<App>>();
            running.is_some_and(|app| app.stopped())
        };
        let post = |task| {
            let posted = self.0.run_on_main_thread(task);
            posted.map_err(|e| e.to_string())
        };
        wait_for(post, closing, PATIENCE, move || call(&app))
    }
}

type Task = Box<dyn FnOnce() + Send>;

fn wait_for<T: Send + 'static>(
    post: impl FnOnce(Task) -> Result<(), String>,
    closing: impl Fn() -> bool,
    patience: Duration,
    call: impl FnOnce() -> Result<T, CallFailed> + Send + 'static,
) -> Result<T, CallFailed> {
    let failed = |error: &str| CallFailed::new("run_on_main_thread", error);
    let taken = Arc::new(AtomicBool::new(false));
    let turn = Arc::clone(&taken);
    let (outcome, wait) = sync_channel(1);
    post(Box::new(move || {
        if !turn.swap(true, Ordering::SeqCst) {
            let _ = outcome.send(call());
        }
    }))
    .map_err(|e| failed(&e))?;

    let since = Instant::now();
    let why = loop {
        match wait.recv_timeout(GLANCE.min(patience)) {
            Ok(outcome) => return outcome,
            Err(RecvTimeoutError::Disconnected) => return Err(failed("it did not end")),
            Err(RecvTimeoutError::Timeout) => {}
        }
        if closing() {
            break "the app is closing".to_string();
        }
        if since.elapsed() >= patience {
            break format!("no outcome in {} s", patience.as_secs_f32());
        }
    };
    if taken.swap(true, Ordering::SeqCst) {
        // It has begun, so its outcome is what counts.
        return wait
            .recv()
            .unwrap_or_else(|_| Err(failed("it did not end")));
    }
    Err(failed(&why))
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::thread;

    use super::*;

    const SHORT: Duration = Duration::from_millis(120);

    /// A call that counts how often it ran.
    fn counted() -> (
        Arc<Mutex<u32>>,
        impl FnOnce() -> Result<u32, CallFailed> + Send,
    ) {
        let ran = Arc::new(Mutex::new(0));
        let count = Arc::clone(&ran);
        let call = move || {
            *count.lock().unwrap() += 1;
            Ok(7)
        };
        (ran, call)
    }

    #[test]
    fn a_call_gives_its_outcome() {
        // At once, as from the main thread itself, even while the app closes.
        let at_once = |task: Task| {
            task();
            Ok(())
        };
        assert_eq!(wait_for(at_once, || true, SHORT, counted().1), Ok(7));
        // From another thread, some time later.
        let later = |task: Task| {
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(80));
                task();
            });
            Ok(())
        };
        let patience = Duration::from_secs(20);
        assert_eq!(wait_for(later, || false, patience, counted().1), Ok(7));
        let own = CallFailed::new("ShowWindow", "a test");
        let failing = own.clone();
        let outcome = wait_for::<()>(at_once, || false, SHORT, move || Err(failing));
        assert_eq!(outcome, Err(own));
    }

    #[test]
    fn a_call_given_up_on_never_runs() {
        for (closing, why) in [
            (false, "no outcome in 0.12 s"),
            (true, "the app is closing"),
        ] {
            let queue: Mutex<Option<Task>> = Mutex::new(None);
            let keep = |task: Task| {
                *queue.lock().unwrap() = Some(task);
                Ok(())
            };
            let (ran, call) = counted();
            let outcome = wait_for(keep, || closing, SHORT, call);
            assert_eq!(outcome, Err(CallFailed::new("run_on_main_thread", why)));
            // The main thread comes to it after all.
            queue.lock().unwrap().take().unwrap()();
            assert_eq!(*ran.lock().unwrap(), 0, "{why}");
        }
    }

    #[test]
    fn a_call_that_has_begun_is_waited_for() {
        let slow = |task: Task| {
            thread::spawn(task);
            Ok(())
        };
        let outcome = wait_for(
            slow,
            || true,
            SHORT,
            || {
                thread::sleep(3 * SHORT);
                Ok("done")
            },
        );
        assert_eq!(outcome, Ok("done"));
    }

    #[test]
    fn a_call_that_cannot_run_is_a_failure() {
        let refuse = |_: Task| Err("closed".to_string());
        let failed = |why| Err(CallFailed::new("run_on_main_thread", why));
        assert_eq!(
            wait_for(refuse, || false, SHORT, counted().1),
            failed("closed")
        );
        let lose = |task: Task| {
            drop(task);
            Ok(())
        };
        assert_eq!(
            wait_for(lose, || false, SHORT, counted().1),
            failed("it did not end")
        );
    }
}
