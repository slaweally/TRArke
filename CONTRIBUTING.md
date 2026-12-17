# Contributing

Pull requests are welcome: translations, fixes and features.

## Languages

Each language is one file, `locales/<code>.json`: a flat list of `"key": "text"`. `en.json` is the
reference. The file's name is the language code (`tr`, `de`, `pt-BR`), and it is all Arke needs to
list the language in Settings and to pick it on a system in that language.

- `language.name` is the language's name in that language ("Türkçe"). It is required.
- Keep every `%{placeholder}`. Its position may change, its name may not.
- A missing text shows in English, so a partial translation is fine.
- Keys ending in `_one` / `_other` are the singular and plural of a counted message.
- Keys ending in `_trash` are the Linux wording ("Trash") of the key without the ending.
- `access.*` are menu access keys: one letter of the item's label, unique within a menu.
- `query.*` are words accepted in search, several separated by commas.

```bash
cargo xtask i18n new it       # start a language from en.json
cargo xtask i18n missing tr   # what tr.json doesn't have yet
cargo xtask i18n status       # how complete each language is
cargo xtask i18n check        # what the pull request check runs
```

## Code

```bash
cargo arke                     # run
cargo nextest run --workspace  # tests
cargo lint                     # clippy, warnings are errors
cargo fmt --all
```

UI text never goes into the source: add it to `locales/en.json`.
See [docs/architecture.md](docs/architecture.md) and [docs/design.md](docs/design.md).

Commit messages follow [Conventional Commits](https://www.conventionalcommits.org).
