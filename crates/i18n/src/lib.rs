//! 画面に出す文言の翻訳。
//!
//! 文言は `locales/<言語>.ftl`（[Fluent](https://projectfluent.org/) の形式）に書き、exe に埋め込む。
//! 表示する言語は [`init`] で決める（Windows の表示言語の優先順から、対応している最初の言語）。
//! 表示する言語に訳がない文言は英語で出すので、文言を足すときは `en.ftl` と `ja.ftl` に書けばよく、
//! ほかの言語の訳は後から埋めればよい。
//!
//! エラーの文言（[`err!`] で作るもの）には、`en.ftl` の `.code` 属性でエラーコードを付ける。
//! エラーを画面に出すときは [`describe`] を使うと、言語によらず同じコードが添えられ、
//! 問い合わせのスクリーンショットから原因の箇所を探せる。

use std::{
    fmt,
    sync::{Arc, OnceLock, RwLock},
};

use fluent_bundle::{FluentArgs, FluentResource, concurrent::FluentBundle};
use unic_langid::LanguageIdentifier;

pub use fluent_bundle::FluentValue;

/// 対応している言語（BCP 47 のタグ、その言語での名前、文言）。最初の英語は、訳がないときの
/// 代わりにも使う。
const LANGUAGES: &[(&str, &str, &str)] = &[
    ("en", "English", include_str!("../locales/en.ftl")),
    ("ja", "日本語", include_str!("../locales/ja.ftl")),
    ("de", "Deutsch", include_str!("../locales/de.ftl")),
    ("es", "Español", include_str!("../locales/es.ftl")),
    ("fr", "Français", include_str!("../locales/fr.ftl")),
    (
        "pt-BR",
        "Português (Brasil)",
        include_str!("../locales/pt-BR.ftl"),
    ),
    ("ko", "한국어", include_str!("../locales/ko.ftl")),
    ("zh-TW", "繁體中文", include_str!("../locales/zh-TW.ftl")),
];

/// 表示する言語を、環境変数で決め打ちする（動作確認用。例: `CLOUDEDIT_LANG=en`）。
/// 設定欄で選んだ言語よりも優先する。
pub const LANG_ENV: &str = "CLOUDEDIT_LANG";

type Bundle = FluentBundle<FluentResource>;

struct Catalog {
    tag: &'static str,
    /// 表示する言語の文言。英語なら `None`（`fallback` だけを使う）。
    primary: Option<Bundle>,
    fallback: Bundle,
}

/// 表示している言語の文言。設定欄で言語を変えると差し替える。
static CATALOG: RwLock<Option<Arc<Catalog>>> = RwLock::new(None);
/// Windows の表示言語の優先順（[`init`] で受け取る）。
static PREFERRED: OnceLock<Vec<String>> = OnceLock::new();

/// 対応している言語の（タグ, その言語での名前）。設定欄の選択肢に使う。
pub fn languages() -> impl Iterator<Item = (&'static str, &'static str)> {
    LANGUAGES.iter().map(|(tag, name, _)| (*tag, *name))
}

/// 言語の、その言語での名前（`日本語` など）。
pub fn language_name(tag: &str) -> Option<&'static str> {
    languages().find(|(t, _)| *t == tag).map(|(_, name)| name)
}

/// 表示する言語を決める。`preferred` はユーザーの表示言語の優先順（`ja-JP` など）、
/// `chosen` は設定欄で選んだ言語（`None` なら Windows の設定に合わせる）。
/// 文言を出す前に呼ぶ（呼ばなければ英語）。
pub fn init(preferred: Vec<String>, chosen: Option<&str>) {
    let _ = PREFERRED.set(preferred);
    set_language(chosen);
}

/// 表示する言語を変える（設定欄で選んだとき）。`None` なら Windows の設定に合わせる。
pub fn set_language(chosen: Option<&str>) {
    let tag = std::env::var(LANG_ENV)
        .ok()
        .and_then(|lang| negotiate(&[lang]))
        .or_else(|| chosen.and_then(|c| negotiate(&[c.to_owned()])))
        .unwrap_or_else(system_language);
    if catalog().tag != tag {
        *CATALOG.write().unwrap() = Some(Arc::new(Catalog::new(tag)));
    }
}

/// Windows の設定に合わせたときの言語のタグ。
pub fn system_language() -> &'static str {
    PREFERRED
        .get()
        .and_then(|preferred| negotiate(preferred))
        .unwrap_or(LANGUAGES[0].0)
}

/// 表示している言語のタグ（`en`、`ja` など）。
pub fn language() -> &'static str {
    catalog().tag
}

fn catalog() -> Arc<Catalog> {
    if let Some(catalog) = CATALOG.read().unwrap().as_ref() {
        return catalog.clone();
    }
    CATALOG
        .write()
        .unwrap()
        .get_or_insert_with(|| Arc::new(Catalog::new(LANGUAGES[0].0)))
        .clone()
}

/// 表示言語の優先順から、対応している最初の言語を選ぶ。地域（`ja-JP` の `JP`）は見ないが、
/// 中国語は簡体字と繁体字を区別する。
pub fn negotiate(preferred: &[String]) -> Option<&'static str> {
    preferred.iter().find_map(|wanted| {
        let wanted = wanted.replace('_', "-").to_ascii_lowercase();
        let base = |tag: &str| {
            if tag.starts_with("zh") {
                // 香港などでも、`zh-Hans-HK` のように簡体字を選べる。
                let traditional = !tag.contains("-hans")
                    && ["-hant", "-tw", "-hk", "-mo"]
                        .iter()
                        .any(|s| tag.contains(s));
                if traditional { "zh-hant" } else { "zh-hans" }.to_owned()
            } else {
                tag.split('-').next().unwrap_or_default().to_owned()
            }
        };
        languages()
            .map(|(tag, _)| tag)
            .find(|tag| base(&tag.to_ascii_lowercase()) == base(&wanted))
    })
}

impl Catalog {
    fn new(tag: &'static str) -> Self {
        Self {
            tag,
            primary: (tag != LANGUAGES[0].0).then(|| bundle(tag)),
            fallback: bundle(LANGUAGES[0].0),
        }
    }

    fn bundles(&self) -> impl Iterator<Item = &Bundle> {
        self.primary.iter().chain([&self.fallback])
    }
}

fn source(tag: &str) -> &'static str {
    LANGUAGES
        .iter()
        .find(|(t, _, _)| *t == tag)
        .map(|(_, _, ftl)| *ftl)
        .expect("対応している言語")
}

fn bundle(tag: &str) -> Bundle {
    let langid: LanguageIdentifier = tag.parse().expect("正しい言語タグ");
    let mut bundle = Bundle::new_concurrent(vec![langid]);
    // 引数の前後に方向の制御文字を入れない（右から左に書く言語に対応するまでは不要で、
    // フォントによっては四角い記号として見えてしまう）。
    bundle.set_use_isolating(false);
    let resource = FluentResource::try_new(source(tag).to_owned())
        .unwrap_or_else(|(_, errors)| panic!("{tag}.ftl を読めません: {errors:?}"));
    bundle
        .add_resource(resource)
        .unwrap_or_else(|errors| panic!("{tag}.ftl の文言が重複しています: {errors:?}"));
    bundle
}

/// 文言を引数で埋めて返す。普通は [`t!`] を使う。
///
/// 表示する言語に訳がなければ英語にする。英語にもなければ（書き忘れ）、テストやデバッグビルドでは
/// 止め、リリースビルドではキーをそのまま出す。
pub fn tr(key: &str, args: &[(&str, FluentValue)]) -> String {
    let mut fluent_args = FluentArgs::new();
    for (name, value) in args {
        fluent_args.set(*name, value.clone());
    }
    let catalog = catalog();
    for bundle in catalog.bundles() {
        let Some(pattern) = bundle.get_message(key).and_then(|m| m.value()) else {
            continue;
        };
        let mut errors = Vec::new();
        let text = bundle.format_pattern(pattern, Some(&fluent_args), &mut errors);
        debug_assert!(errors.is_empty(), "{key}: {errors:?}");
        return text.into_owned();
    }
    debug_assert!(false, "文言がありません: {key}");
    key.to_owned()
}

/// 対応しているすべての言語での文言（引数なし）。言語を変えても同じものを探せるように、
/// 言語ごとに名前が変わるもの（既定のフォルダ名など）に使う。
pub fn tr_all(key: &str) -> Vec<String> {
    let mut texts: Vec<String> = Vec::new();
    for (tag, _) in languages() {
        let bundle = bundle(tag);
        let Some(pattern) = bundle.get_message(key).and_then(|m| m.value()) else {
            continue;
        };
        let text = bundle
            .format_pattern(pattern, None, &mut Vec::new())
            .into_owned();
        if !texts.contains(&text) {
            texts.push(text);
        }
    }
    texts
}

/// 文言のエラーコード（`en.ftl` の `.code` 属性）。
pub fn code(key: &str) -> Option<String> {
    let catalog = catalog();
    let bundle = &catalog.fallback;
    let attribute = bundle.get_message(key)?.get_attribute("code")?;
    Some(
        bundle
            .format_pattern(attribute.value(), None, &mut Vec::new())
            .into_owned(),
    )
}

/// 文言を引数で埋めて返す: `t!("key")`、`t!("key", name = value, ...)`。
/// 値は文字列か数（パスは `.display().to_string()` にして渡す）。
#[macro_export]
macro_rules! t {
    ($key:literal $(, $name:ident = $value:expr)* $(,)?) => {
        $crate::tr($key, &[$((stringify!($name), $crate::FluentValue::from($value))),*])
    };
}

/// エラーコード付きの文言（[`Msg`]）を作る。`anyhow` の `bail!`、`.context()` などに渡す。
#[macro_export]
macro_rules! err {
    ($key:literal $(, $name:ident = $value:expr)* $(,)?) => {
        $crate::Msg::new($key, $crate::t!($key $(, $name = $value)*))
    };
}

/// エラーコード付きのエラーの文言。
#[derive(Debug, Clone)]
pub struct Msg {
    key: &'static str,
    text: String,
}

impl Msg {
    pub fn new(key: &'static str, text: String) -> Self {
        Self { key, text }
    }

    /// 文言のキー（テストで、どのエラーかを言語によらず確かめるのに使う）。
    pub fn key(&self) -> &'static str {
        self.key
    }

    pub fn code(&self) -> Option<String> {
        code(self.key)
    }
}

impl fmt::Display for Msg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl std::error::Error for Msg {}

/// エラーの一番外側の [`Msg`] のキー（テスト用）。
pub fn key_of(error: &anyhow::Error) -> Option<&'static str> {
    error.downcast_ref::<Msg>().map(Msg::key)
}

/// 画面に出すエラーの文。原因までつなげ、エラーコードがあれば最後に添える。
/// コードは一番外側の [`Msg`] のもの（何に失敗したか）。原因の詳細は文に含まれる。
pub fn describe(error: &anyhow::Error) -> String {
    let text = format!("{error:#}");
    match error.downcast_ref::<Msg>().and_then(Msg::code) {
        Some(code) => format!("{text}\n{}", t!("error-code", code = code)),
        None => text,
    }
}

#[cfg(test)]
mod tests;
