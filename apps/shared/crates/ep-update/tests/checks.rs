//! A check begun and not sent: what [`Updater::spawn_if`] leaves out and what
//! [`Updater::withdraw`] puts back.

mod common;

use std::sync::atomic::Ordering;
use std::sync::mpsc::channel;
use std::sync::Arc;

use common::{FakeTransport, Setup};
use ep_update::{
    AppSettingsView, Begin, InstallState, TransportError, UpdateState, Updater, CHECK_INTERVAL_MS,
    RETRY_AFTER_FAILURE_MS,
};

fn view(s: &Setup) -> AppSettingsView {
    s.updater.view(true)
}

/// Whether the tick at `now` begins an automatic check.
fn begins(s: &Setup, now: u64) -> bool {
    matches!(s.updater.begin_auto(now, true), Begin::Run(Some(_)))
}

/// An updater that never checked, and when its first check is due.
fn new() -> (Setup, u64) {
    (Setup::new(), 0)
}

/// One that found a newer version, whose install then failed.
fn after_a_failed_install() -> (Setup, u64) {
    let s = Setup::new();
    s.check();
    *s.fake.exe_error.lock().unwrap() = Some(ep_update::DownloadError::Incomplete);
    s.install().unwrap();
    s.wait_installed();
    assert_eq!(view(&s).install.state, InstallState::Failed);
    (s, CHECK_INTERVAL_MS)
}

/// One whose automatic check failed.
fn after_a_failed_check() -> (Setup, u64) {
    let s = Setup::new();
    assert!(begins(&s, 0));
    let failed = Err(TransportError::Unreachable);
    s.updater.finish(0, false, failed).unwrap();
    assert_eq!(view(&s).update.state, UpdateState::Failed);
    (s, RETRY_AFTER_FAILURE_MS)
}

#[test]
fn a_check_taken_back_is_as_if_it_had_not_begun() {
    for made in [new, after_a_failed_install, after_a_failed_check] {
        let (s, due) = made();
        let before = view(&s);
        // Twice, so that taking one back leaves nothing for the next.
        for _ in 0..2 {
            assert!(begins(&s, due));
            assert_eq!(view(&s).update.state, UpdateState::Checking);
            assert!(!begins(&s, due), "one is running");
            let seq = s.updater.seq();
            s.updater.withdraw();
            assert_eq!(view(&s), before);
            assert_eq!(s.updater.seq(), seq + 1, "there is news to show");
            // The next is due when this one was, neither before it nor later.
            if due > 0 {
                assert!(!begins(&s, due - 1));
            }
        }
        // An install may start again, where there is one to start.
        let newer = before.update.newer.is_some();
        assert_eq!(s.install().is_ok(), newer);
        s.wait_installed();
        assert!(begins(&s, due));
    }
}

#[test]
fn nothing_is_taken_back_while_no_check_runs() {
    let (s, due) = after_a_failed_check();
    assert!(begins(&s, due));
    let failed = Err(TransportError::Timeout);
    s.updater.finish(due, false, failed).unwrap();
    let (before, seq) = (view(&s), s.updater.seq());
    s.updater.withdraw();
    assert_eq!((view(&s), s.updater.seq()), (before, seq));
    assert!(!begins(&s, due + RETRY_AFTER_FAILURE_MS - 1));
    assert!(begins(&s, due + RETRY_AFTER_FAILURE_MS));
}

#[test]
fn a_check_that_may_not_go_out_sends_nothing() {
    // `None`: not asked, as for the apps that send every check they begin.
    for (may, sends) in [(Some(false), false), (Some(true), true), (None, true)] {
        let s = Setup::new();
        let transport = Arc::new(FakeTransport(Arc::clone(&s.fake)));
        let (tell, told) = channel();
        let asked = tell.clone();
        let done = move |answer: Result<_, _>| {
            tell.send(("done", answer.is_ok())).unwrap();
        };
        match may {
            Some(may) => Updater::spawn_if(
                transport,
                move || {
                    let name = std::thread::current().name() == Some("ep-update-check");
                    asked.send(("asked", name)).unwrap();
                    may
                },
                done,
            ),
            None => {
                drop(asked);
                Updater::spawn(transport, done)
            }
        }
        .unwrap();
        // Until the thread has ended, which hangs up.
        let heard: Vec<_> = told.iter().collect();
        let want = [("asked", true)].into_iter().filter(|_| may.is_some());
        let want: Vec<_> = want.chain(sends.then_some(("done", true))).collect();
        assert_eq!(heard, want, "{may:?}");
        let lists = s.fake.list_calls.load(Ordering::SeqCst);
        assert_eq!(lists, usize::from(sends), "{may:?}");
    }
}
