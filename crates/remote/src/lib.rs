//! arke-remote: remote locations (SFTP, WebDAV, and phones over Windows Portable Devices) behind
//! Arke's [`arke_core::Fs`] trait.
//!
//! A remote folder is a path holding its URL (see [`arke_core::remote`]). [`RoutingFs`] sends
//! those to [`Remotes`], which keeps the connections; file operations (copy in and out,
//! rename, delete) are methods on [`Remotes`]. Everything blocks and must run on background
//! threads; every network step has a timeout.

// Tests may unwrap / panic.
#![cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        clippy::panic,
        reason = "a failing test should stop right there"
    )
)]

/// This crate's own texts, built from `locales/*.json` by `build.rs`.
mod texts {
    use std::borrow::Cow;

    include!(concat!(env!("OUT_DIR"), "/texts.rs"));

    pub(crate) struct Texts;

    fn language(locale: &str) -> Option<&'static [(&'static str, &'static str)]> {
        TEXTS
            .iter()
            .find(|(name, _)| *name == locale)
            .map(|(_, t)| *t)
    }

    impl rust_i18n::Backend for Texts {
        fn available_locales(&self) -> Vec<Cow<'_, str>> {
            TEXTS.iter().map(|(name, _)| Cow::Borrowed(*name)).collect()
        }

        fn translate(&self, locale: &str, key: &str) -> Option<Cow<'_, str>> {
            let texts = language(locale)?;
            let at = texts.binary_search_by_key(&key, |(k, _)| *k).ok()?;
            texts.get(at).map(|(_, text)| Cow::Borrowed(*text))
        }

        fn messages_for_locale(&self, locale: &str) -> Option<Vec<(Cow<'_, str>, Cow<'_, str>)>> {
            let texts = language(locale)?;
            Some(
                texts
                    .iter()
                    .map(|(k, v)| (Cow::Borrowed(*k), Cow::Borrowed(*v)))
                    .collect(),
            )
        }
    }
}

// The folder named here doesn't exist, so the macro builds in no tables of its own.
rust_i18n::i18n!("no-locales-here", fallback = "en", backend = texts::Texts);

pub mod creds;
pub mod dav;
pub mod error;
#[cfg(windows)]
pub mod http;
pub mod hub;
pub mod known_hosts;
#[cfg(test)]
mod live_tests;
pub mod mtp;
pub mod redirect;
pub mod routing;
mod rsa_key;
mod sftp;
#[cfg(any(test, feature = "test-support"))]
pub mod testing;
#[cfg(any(test, feature = "test-support"))]
pub mod testing_dav;
#[cfg(any(test, feature = "test-support"))]
pub mod testing_mtp;
#[cfg(windows)]
pub mod wpd;

pub use error::{HostKey, RemoteError, RemoteResult};
pub use hub::{NoProgress, Remotes, RemotesConfig, TransferSink};
pub use routing::RoutingFs;
