use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

use super::*;

/// `.ftl` を「キー → （本文と属性の中の変数, 属性の名前）」にする（テスト用の簡単な読み取り）。
fn messages(ftl: &str) -> BTreeMap<String, (BTreeSet<String>, BTreeSet<String>)> {
    let mut map: BTreeMap<String, (BTreeSet<String>, BTreeSet<String>)> = BTreeMap::new();
    let mut current = None;
    for line in ftl.lines() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        if !line.starts_with(' ') {
            let key = line.split('=').next().unwrap().trim().to_owned();
            map.entry(key.clone()).or_default();
            current = Some(key);
        } else if let Some(attr) = line.trim().strip_prefix('.') {
            let name = attr.split('=').next().unwrap().trim().to_owned();
            map.get_mut(current.as_ref().unwrap())
                .unwrap()
                .1
                .insert(name);
        }
        let entry = map.get_mut(current.as_ref().unwrap()).unwrap();
        let mut rest = line;
        while let Some(i) = rest.find('$') {
            rest = &rest[i + 1..];
            let name: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
                .collect();
            entry.0.insert(name);
        }
    }
    map
}

fn english() -> BTreeMap<String, (BTreeSet<String>, BTreeSet<String>)> {
    messages(source("en"))
}

#[test]
fn every_language_parses() {
    for (tag, _) in languages() {
        bundle(tag);
    }
}

/// 日本語は開発者が書くので、英語と同じだけそろえる。ほかの言語は足りなくてもよい（英語で出す）が、
/// 英語にない文言や、英語と違う変数を使ってはいけない。
#[test]
fn translations_match_english() {
    let en = english();
    for (tag, _, ftl) in LANGUAGES.iter().skip(1) {
        let messages = messages(ftl);
        for (key, (vars, _)) in &messages {
            let (en_vars, _) = en
                .get(key)
                .unwrap_or_else(|| panic!("{tag}.ftl の {key} が en.ftl にありません"));
            assert_eq!(vars, en_vars, "{tag}.ftl の {key} の変数");
        }
        if *tag == "ja" {
            let missing: Vec<_> = en.keys().filter(|k| !messages.contains_key(*k)).collect();
            assert!(missing.is_empty(), "ja.ftl に訳がありません: {missing:?}");
        }
    }
}

/// エラーコードは `.code` 属性として en.ftl にだけ書き、重ならないようにする。
#[test]
fn error_codes_are_unique() {
    let en = english();
    let mut seen = BTreeMap::new();
    for key in en.keys() {
        let Some(code) = code(key) else { continue };
        assert!(
            code.len() == 5
                && code.starts_with('E')
                && code[1..].bytes().all(|b| b.is_ascii_digit()),
            "{key} のエラーコード {code} は E と 4 桁の数字にしてください"
        );
        if let Some(other) = seen.insert(code.clone(), key.clone()) {
            panic!("{code} が {other} と {key} で重なっています");
        }
    }
    for (tag, _, ftl) in LANGUAGES.iter().skip(1) {
        for (key, (_, attrs)) in messages(ftl) {
            assert!(
                !attrs.contains("code"),
                "{tag}.ftl の {key}: エラーコードは en.ftl にだけ書きます"
            );
        }
    }
}

/// ソース中の `t!("…")` / `err!("…")` / `tr("…")` を集める。
fn used_keys() -> (BTreeSet<String>, BTreeSet<String>, String) {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut sources = String::new();
    let mut stack = vec![crates.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                sources.push_str(&fs::read_to_string(&path).unwrap());
                sources.push('\n');
            }
        }
    }
    let collect = |prefixes: &[&str]| {
        let mut keys = BTreeSet::new();
        for prefix in prefixes {
            for (start, _) in sources.match_indices(prefix) {
                // `push_str("` などの名前の一部は除く。
                let before = sources[..start].chars().next_back();
                if before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                    continue;
                }
                let part = &sources[start + prefix.len()..];
                if let Some(end) = part.find('"') {
                    keys.insert(part[..end].to_owned());
                }
            }
        }
        keys
    };
    let all = collect(&["t!(\"", "err!(\"", "tr(\"", "tr_all(\""]);
    let errors = collect(&["err!(\""]);
    (all, errors, sources)
}

#[test]
fn used_keys_exist_and_errors_have_codes() {
    let en = english();
    let (used, errors, sources) = used_keys();
    for key in &used {
        // マクロの定義と、このテストの中の例。
        if key.is_empty() || key == "…" || key == "key" {
            continue;
        }
        assert!(en.contains_key(key), "en.ftl に {key} がありません");
    }
    for key in &errors {
        if key == "…" {
            continue;
        }
        assert!(
            code(key).is_some(),
            "{key} は err! で使うので、en.ftl に .code を付けてください"
        );
    }
    // Store 版の manifest（と、それを埋める build-msix.ps1）が `ms-resource:キー` で使う文言。
    // build-msix.ps1 は 1 行の文言しか読まない。
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let packaging = ["packaging/AppxManifest.xml", "scripts/build-msix.ps1"]
        .map(|p| fs::read_to_string(root.join(p)).unwrap())
        .join("\n");
    for part in packaging.split("ms-resource:").skip(1) {
        let key: String = part
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
            .collect();
        // 説明の文中の「ms-resource:」。
        if key.is_empty() {
            continue;
        }
        let line = source("en")
            .lines()
            .find(|l| l.starts_with(&format!("{key} = ")))
            .unwrap_or_else(|| panic!("en.ftl に 1 行の文言 {key} がありません"));
        assert!(!line.contains('{'), "{key} に変数は使えません");
    }
    // 文言のキーを文字列として持つ箇所（形式の名前など）もあるので、ソース中に `"キー"` として
    // 現れるかで、使っていない文言を探す。
    let unused: Vec<_> = en
        .keys()
        .filter(|k| {
            !sources.contains(&format!("\"{k}\""))
                && !packaging.contains(&format!("ms-resource:{k}<"))
                && !packaging.contains(&format!("ms-resource:{k}\""))
        })
        .collect();
    assert!(unused.is_empty(), "使っていない文言: {unused:?}");
}

#[test]
fn negotiates_languages() {
    let tags = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(negotiate(&tags(&["ja-JP"])), Some("ja"));
    assert_eq!(negotiate(&tags(&["en-GB", "ja-JP"])), Some("en"));
    assert_eq!(
        negotiate(&tags(&["fr-FR", "ja-JP"])),
        negotiate(&tags(&["fr", "ja"]))
    );
    assert_eq!(negotiate(&tags(&["xx-YY"])), None);
    assert_eq!(negotiate(&tags(&["pt-BR"])), Some("pt-BR"));
    assert_eq!(negotiate(&tags(&["pt-PT"])), Some("pt-BR"));
    for traditional in ["zh-TW", "zh-Hant-TW", "zh-HK"] {
        assert_eq!(negotiate(&tags(&[traditional])), Some("zh-TW"));
    }
    for simplified in ["zh-CN", "zh-Hans-CN", "zh-Hans-HK"] {
        assert_eq!(negotiate(&tags(&[simplified])), None);
    }
}

#[test]
fn falls_back_to_english() {
    let ja = Catalog::new("ja");
    let en = Catalog::new("en");
    assert!(ja.primary.is_some() && en.primary.is_none());
    // まだ初期化していなければ英語。
    assert_eq!(
        tr("error-code", &[("code", FluentValue::from("E0000"))]),
        "Error code: E0000"
    );
}

#[test]
fn describes_errors_with_codes() {
    let error = anyhow::Error::new(Msg::new("test", "outer".into())).context("ignored for code");
    // 一番外側が Msg でなくても、内側の Msg のコードを探す。
    assert_eq!(error.downcast_ref::<Msg>().map(Msg::key), Some("test"));
}
