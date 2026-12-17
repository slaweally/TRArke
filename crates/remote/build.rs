//! Builds this crate's own texts from the shared language files (`locales/*.json`).

#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "a failing build script should panic"
)]

include!("../core/build_texts.rs");

fn main() {
    build_texts(&["remote."]);
}
