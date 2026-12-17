// Included by the build scripts of arke-core and arke-remote: writes `OUT_DIR/texts.rs`, a
// rust-i18n backend holding the crate's own texts from `locales/<language>.json`.

fn build_texts(prefixes: &[&str]) {
    use std::fmt::Write as _;

    let dir = std::path::Path::new("../../locales");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(dir)
        .expect("locales/")
        .map(|entry| entry.expect("locales/").path())
        .filter(|path| path.extension().is_some_and(|e| e == "json"))
        .collect();
    files.sort();

    let mut code = String::from("static TEXTS: &[(&str, &[(&str, &str)])] = &[\n");
    for path in files {
        let language = path.file_stem().and_then(|s| s.to_str()).expect("file name");
        let json = std::fs::read_to_string(&path).expect("a language file");
        let texts: std::collections::BTreeMap<String, String> = serde_json::from_str(&json)
            .unwrap_or_else(|err| panic!("{}: {err}", path.display()));
        let _ = writeln!(code, "    ({language:?}, &[");
        // Sorted by key (BTreeMap): `translate` searches them by halves.
        for (key, text) in &texts {
            if prefixes.iter().any(|prefix| key.starts_with(prefix)) {
                let _ = writeln!(code, "        ({key:?}, {text:?}),");
            }
        }
        code.push_str("    ]),\n");
    }
    code.push_str("];\n");
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    std::fs::write(out.join("texts.rs"), code).expect("writing texts.rs");
}