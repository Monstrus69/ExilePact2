//! Every request the app can send, and the one file that names `ep-net`: an
//! hour of GGG's public exchange data ([`exchange_hour`]), and the list of the
//! app's releases with the two files of one of them ([`GitHub`]). No caller
//! names a host or an address.
//!
//! `eh-app` decides when each goes out, by its switch or its button, and calls
//! them on a thread of their own. The glue itself calls none
//! (tests/test_expedition_helper_guard.py).

use std::io::Write;
use std::sync::atomic::AtomicBool;

use eh_app::ep_update::{AssetKind, DownloadError, TransportError, UpdateTransport, Version};
use eh_app::{ep_update, Answer, AskError};
use ep_net::{
    download_asset, fetch_exchange_hour_for_expedition_helper, fetch_release_list, Asset,
    DownloadError as FileError, ExchangeError, FetchError, Product, ReleaseTag,
};

const PRODUCT: Product = Product::ExpeditionHelper;

/// GGG's exchange data for the hour starting at `hour`: one request, on the
/// calling thread, never retried.
pub fn exchange_hour(hour: u64) -> Result<Answer, AskError> {
    match fetch_exchange_hour_for_expedition_helper(hour) {
        Ok(r) => Ok(Answer {
            status: r.status,
            body: r.body,
        }),
        Err(ExchangeError::Fetch(FetchError::TooLarge)) => Err(AskError::TooLarge),
        Err(e) => Err(AskError::NoAnswer(e.to_string())),
    }
}

/// The app's releases on GitHub: one request a call, on the calling thread.
pub struct GitHub;

impl UpdateTransport for GitHub {
    fn fetch_releases(&self) -> Result<ep_update::Answer, TransportError> {
        match fetch_release_list(PRODUCT) {
            Ok(r) => Ok(ep_update::Answer {
                status: r.status,
                body: r.body,
            }),
            Err(e) => Err(transport_error(e)),
        }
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
        let part = |n: u64| u32::try_from(n).ok();
        // A version past u32 is no tag `ep-net` can name: refused unsent.
        let (Some(major), Some(minor), Some(patch)) = (
            part(version.major),
            part(version.minor),
            part(version.patch),
        ) else {
            return Err(DownloadError::Transport(TransportError::Unsupported));
        };
        let release = ReleaseTag::new(PRODUCT, major, minor, patch);
        let asset = match asset {
            AssetKind::Exe => Asset::Exe,
            AssetKind::Signature => Asset::Signature,
        };
        download_asset(release, asset, limit, sink, progress, cancel).map_err(|e| match e {
            FileError::Fetch(e) => DownloadError::Transport(transport_error(e)),
            FileError::Status(code) => DownloadError::Status(code),
            FileError::RedirectRefused => DownloadError::RedirectRefused,
            FileError::TooManyRedirects => DownloadError::TooManyRedirects,
            FileError::Incomplete => DownloadError::Incomplete,
            FileError::Cancelled => DownloadError::Cancelled,
            FileError::Write(kind) => DownloadError::Write(kind),
        })
    }
}

fn transport_error(e: FetchError) -> TransportError {
    match e {
        FetchError::Unsupported => TransportError::Unsupported,
        FetchError::Timeout => TransportError::Timeout,
        FetchError::Unreachable => TransportError::Unreachable,
        FetchError::NotSecure => TransportError::NotSecure,
        FetchError::TooLarge => TransportError::TooLarge,
        FetchError::Panicked => TransportError::Panicked,
        FetchError::Other(code) => TransportError::Other(code),
    }
}
