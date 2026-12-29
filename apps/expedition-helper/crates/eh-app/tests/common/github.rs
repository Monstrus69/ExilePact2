//! A GitHub that serves a release list and the two files of a release, and
//! counts every request. Each waits while the test holds it.
//!
//! The signed release is the shared signature fixture
//! (`apps/shared/fixtures/signing/`): its exe is `payload.bin`, signed for
//! 1.3.0 with the test key. So the product here is the expedition helper with
//! that exe name, and the newer version is always 1.3.0.

use std::collections::VecDeque;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use eh_app::ep_update::{
    Answer, AssetKind, DownloadError, Product, TransportError, UpdateTransport, Version,
    EXPEDITION_HELPER,
};
use serde_json::{json, Value};

use super::lock;

/// The running version, whatever the app's own is by now.
pub const RUNNING: Version = Version::new(1, 0, 0);
pub const NEWER: Version = Version::new(1, 3, 0);
pub const PRODUCT: Product = Product {
    exe_name: "payload.bin",
    ..EXPEDITION_HELPER
};

pub type Listed = Result<Answer, TransportError>;

/// How much of a file is served at a time.
const CHUNK: usize = 8 * 1024;

pub fn signing(name: &str) -> Vec<u8> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../shared/fixtures/signing");
    std::fs::read(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

pub fn payload() -> Vec<u8> {
    signing(PRODUCT.exe_name)
}

pub fn test_key() -> String {
    let file = String::from_utf8(signing("test-key.pub")).unwrap();
    file.lines().nth(1).unwrap().to_string()
}

/// A release list of `versions`, each with its exe and, when `signed`, the
/// signature.
pub fn releases(versions: &[Version], signed: bool) -> Listed {
    let asset =
        |name: String, size: usize| json!({ "name": name, "size": size, "state": "uploaded" });
    let release = |version: &Version| {
        let mut assets = vec![asset(PRODUCT.exe_name.to_string(), payload().len())];
        if signed {
            let size = signing("payload.bin.minisig").len();
            assets.push(asset(PRODUCT.signature_name(), size));
        }
        json!({
            "tag_name": PRODUCT.tag(*version), "draft": false, "prerelease": false,
            "assets": assets,
        })
    };
    let list: Vec<Value> = versions.iter().map(release).collect();
    Ok(Answer {
        status: 200,
        body: serde_json::to_vec(&list).unwrap(),
    })
}

pub fn a_newer_one() -> Listed {
    releases(&[NEWER, RUNNING], true)
}

pub fn status(status: u16) -> Listed {
    Ok(Answer {
        status,
        body: b"a body that is never shown".to_vec(),
    })
}

#[derive(Default)]
struct Held {
    lists: bool,
    /// Downloads of the exe go on up to this many bytes.
    exe_at: Option<usize>,
}

/// See the module.
pub struct GitHub {
    /// The answers to the next lists; then `usual`, over and over.
    pub next: Mutex<VecDeque<Listed>>,
    pub usual: Mutex<Listed>,
    /// The signature served, by its fixture's name.
    pub signature: Mutex<&'static str>,
    /// Every request sent, in order: `None` a release list, else a download.
    requests: Mutex<Vec<Option<AssetKind>>>,
    held: Mutex<Held>,
    let_go: Condvar,
    /// A download waits where it is held.
    pub waiting: AtomicBool,
}

impl GitHub {
    pub fn new() -> Arc<GitHub> {
        Arc::new(GitHub {
            next: Mutex::default(),
            usual: Mutex::new(releases(&[RUNNING], true)),
            signature: Mutex::new("payload.bin.minisig"),
            requests: Mutex::default(),
            held: Mutex::default(),
            let_go: Condvar::new(),
            waiting: AtomicBool::new(false),
        })
    }

    pub fn lists(&self) -> usize {
        lock(&self.requests).iter().filter(|r| r.is_none()).count()
    }

    pub fn downloads(&self) -> Vec<AssetKind> {
        lock(&self.requests).iter().copied().flatten().collect()
    }

    pub fn hold_lists(&self, held: bool) {
        lock(&self.held).lists = held;
        self.let_go.notify_all();
    }

    /// Holds a download of the exe once this much of it has come; `None` lets
    /// it go.
    pub fn hold_the_exe_at(&self, bytes: Option<usize>) {
        lock(&self.held).exe_at = bytes;
        self.let_go.notify_all();
    }

    /// Waits while the exe is held at or before `sent`; `false` when cancelled.
    fn may_send(&self, sent: usize, cancel: &AtomicBool) -> bool {
        let mut held = lock(&self.held);
        while held.exe_at.is_some_and(|at| sent >= at) && !cancel.load(Ordering::SeqCst) {
            self.waiting.store(true, Ordering::SeqCst);
            let turn = self.let_go.wait_timeout(held, Duration::from_millis(5));
            held = turn.unwrap().0;
        }
        self.waiting.store(false, Ordering::SeqCst);
        !cancel.load(Ordering::SeqCst)
    }
}

/// The app's way to a [`GitHub`].
pub struct WayTo(pub Arc<GitHub>);

impl UpdateTransport for WayTo {
    fn fetch_releases(&self) -> Listed {
        lock(&self.0.requests).push(None);
        let mut held = lock(&self.0.held);
        while held.lists {
            held = self.0.let_go.wait(held).unwrap();
        }
        drop(held);
        let next = lock(&self.0.next).pop_front();
        next.unwrap_or_else(|| lock(&self.0.usual).clone())
    }

    fn download(
        &self,
        version: Version,
        asset: AssetKind,
        limit: u64,
        sink: &mut dyn Write,
        progress: &mut dyn FnMut(u64, Option<u64>),
        cancel: &AtomicBool,
    ) -> Result<u64, DownloadError> {
        assert_eq!(version, NEWER);
        lock(&self.0.requests).push(Some(asset));
        let file = match asset {
            AssetKind::Signature => signing(*lock(&self.0.signature)),
            AssetKind::Exe => payload(),
        };
        assert!(file.len() as u64 <= limit);
        let mut sent = 0;
        for chunk in file.chunks(CHUNK) {
            if asset == AssetKind::Exe && !self.0.may_send(sent, cancel) {
                return Err(DownloadError::Cancelled);
            }
            sink.write_all(chunk)
                .map_err(|e| DownloadError::Write(e.kind()))?;
            sent += chunk.len();
            progress(sent as u64, Some(file.len() as u64));
        }
        Ok(sent as u64)
    }
}
