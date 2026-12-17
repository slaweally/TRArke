//! Helper for translators: `cargo xtask i18n <status|check|new|missing>`.
//!
//! The interface texts are in `locales/<language>.json`, one file per language, a flat object of
//! `key: text`. `en.json` is the reference; a language may lack texts (they show in English).
//!
//! ```text
//! cargo xtask i18n status            how much of each language is translated
//! cargo xtask i18n check             no unknown keys, same %{placeholders} as English, a name
//! cargo xtask i18n new <code>        start a language: copies en.json to <code>.json
//! cargo xtask i18n missing <code>    the English texts <code> doesn't have yet, as JSON
//! ```

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result, anyhow, bail, ensure};

type Texts = BTreeMap<String, String>;

fn file(root: &Path, code: &str) -> Result<PathBuf> {
    ensure!(
        !code.is_empty() && code.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'),
        "`{code}` is not a language code (like tr, de, pt-BR)"
    );
    Ok(root.join("locales").join(format!("{code}.json")))
}

fn read(path: &Path) -> Result<Texts> {
    let json = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    serde_json::from_str(&json).with_context(|| path.display().to_string())
}

/// Every language file, by code.
fn languages(root: &Path) -> Result<BTreeMap<String, Texts>> {
    let mut found = BTreeMap::new();
    for entry in std::fs::read_dir(root.join("locales")).context("locales/")? {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "json")
            && let Some(code) = path.file_stem().and_then(|s| s.to_str())
        {
            found.insert(code.to_owned(), read(&path)?);
        }
    }
    Ok(found)
}

/// The `%{name}` placeholders of a text.
fn placeholders(text: &str) -> BTreeSet<&str> {
    text.split("%{")
        .skip(1)
        .filter_map(|rest| rest.split_once('}').map(|(name, _)| name))
        .collect()
}

/// Whether `text` keeps the placeholders of the English `en`. A singular (`_one`) may also show
/// the count: English writes "1 item", other languages need not.
fn same_placeholders(key: &str, en: &str, text: &str) -> bool {
    let wanted = placeholders(en);
    let mut found = placeholders(text);
    if key.trim_end_matches("_trash").ends_with("_one") && !wanted.contains("count") {
        found.remove("count");
    }
    found == wanted
}

/// What is wrong with the language files; empty when nothing is.
fn problems(all: &BTreeMap<String, Texts>) -> Result<Vec<String>> {
    let english = all
        .get("en")
        .ok_or_else(|| anyhow!("locales/en.json is missing"))?;
    let mut problems = Vec::new();
    for (code, texts) in all {
        if !texts.contains_key("language.name") {
            problems.push(format!("{code}: no \"language.name\""));
        }
        for (key, text) in texts {
            match english.get(key) {
                None => problems.push(format!("{code}: {key} is not in en.json")),
                Some(en) if !same_placeholders(key, en, text) => {
                    problems.push(format!("{code}: {key} should keep the %{{...}} of: {en}"));
                }
                Some(_) => {}
            }
        }
    }
    Ok(problems)
}

fn status(root: &Path) -> Result<()> {
    let all = languages(root)?;
    let english = all
        .get("en")
        .ok_or_else(|| anyhow!("locales/en.json is missing"))?;
    for (code, texts) in &all {
        let done = english.keys().filter(|k| texts.contains_key(*k)).count();
        println!(
            "{code}: {done}/{} ({}%)",
            english.len(),
            done * 100 / english.len().max(1)
        );
    }
    Ok(())
}

fn missing(root: &Path, code: &str) -> Result<Texts> {
    let english = read(&file(root, "en")?)?;
    let texts = read(&file(root, code)?)?;
    Ok(english
        .into_iter()
        .filter(|(k, _)| !texts.contains_key(k))
        .collect())
}

fn start(root: &Path, code: &str) -> Result<PathBuf> {
    let new = file(root, code)?;
    ensure!(!new.exists(), "{} already exists", new.display());
    std::fs::copy(file(root, "en")?, &new).with_context(|| new.display().to_string())?;
    Ok(new)
}

/// `cargo xtask i18n ...`
pub(crate) fn run(root: &Path, args: &[String]) -> Result<()> {
    const USAGE: &str = "usage: cargo xtask i18n status | check | new <code> | missing <code>";
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["status"] => status(root),
        ["check"] => {
            let problems = problems(&languages(root)?)?;
            ensure!(problems.is_empty(), "{}", problems.join("\n"));
            println!("all language files are fine");
            Ok(())
        }
        ["new", code] => {
            let path = start(root, code)?;
            println!(
                "{}: translate the texts and set \"language.name\"",
                path.display()
            );
            Ok(())
        }
        ["missing", code] => {
            println!("{}", serde_json::to_string_pretty(&missing(root, code)?)?);
            Ok(())
        }
        _ => bail!(USAGE),
    }
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "a failing test should stop right there")]
mod tests {
    use super::*;

    /// The repository's own language files pass the check.
    #[test]
    fn the_language_files_are_fine() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert_eq!(
            problems(&languages(&root).unwrap()).unwrap(),
            Vec::<String>::new()
        );
    }

    #[test]
    fn finds_unknown_keys_and_changed_placeholders() {
        let texts = |pairs: &[(&str, &str)]| -> Texts {
            pairs
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect()
        };
        let all = BTreeMap::from([
            (
                "en".to_owned(),
                texts(&[("language.name", "English"), ("a", "Hi %{n}")]),
            ),
            (
                "xx".to_owned(),
                texts(&[("language.name", "X"), ("a", "Hi"), ("b", "?")]),
            ),
        ]);
        assert_eq!(problems(&all).unwrap().len(), 2);
    }
}
