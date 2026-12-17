//! Builds this crate's own texts from the shared language files (`locales/*.json`).

#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "a failing build script should panic"
)]

include!("build_texts.rs");

fn main() {
    build_texts(&["archive.", "io.", "name.", "query.", "type."]);
}
