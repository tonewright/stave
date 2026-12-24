// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;

use stave_locale::Locale;

fn spliced(text: &str, after: &str, before: &str, with: &str) -> String {
    let start = text.find(after).unwrap_or_else(|| panic!("{after:?} is there")) + after.len();
    let end = start + text[start..].find(before).unwrap_or_else(|| panic!("{before:?} follows {after:?}"));
    format!("{}{with}{}", &text[..start], &text[end..])
}

fn pinned(path: &Path, text: &str) {
    if std::env::var_os("STAVE_BLESS").is_some() {
        std::fs::write(path, text).unwrap();
    }
    assert_eq!(read(path), text, "{} does not list the languages of stave-locale: STAVE_BLESS=1 writes them", path.display());
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap().replace("\r\n", "\n")
}

#[test]
fn a_wording_offers_a_key_for_every_listed_language_named_in_english() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("overtone.mod.schema.json");
    let text = read(&path);
    let key = |locale: Locale| format!(r#"            {}: {{ "description": {}, "type": "string" }}"#, serde_json::json!(locale.language()), serde_json::json!(locale.english()));
    let keys: Vec<String> = Locale::all().map(key).collect();
    pinned(&path, &spliced(&text, "\"minProperties\": 1,\n          \"properties\": {\n", "\n          },", &keys.join(",\n")));
}
