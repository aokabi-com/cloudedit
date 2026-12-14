//! CSV / TSV。Google ではスプレッドシートに変換して編集し、同じ形式でエクスポートして元に戻す。
//! Microsoft 365 では、こちらで xlsx に変換して送り、戻ってきた xlsx を CSV / TSV に戻す。
//!
//! Drive は UTF-8 として取り込むので、アップロード前に UTF-8 へ変換する。
//! どちらでも、元の文字コード・BOM・改行コード・末尾の改行を記録しておいて戻す。

use std::collections::BTreeMap;

use anyhow::{Context, Result, bail};
use chardetng::EncodingDetector;
use cloudedit_i18n::{err, t};
use encoding_rs::{Encoding, UTF_8, UTF_16BE, UTF_16LE};

use super::{Family, FormatMeta, FormatProfile, Kind, Prepared, workbook};
use crate::{file::LocalFile, provider::ProviderId};

const UTF8_BOM: &[u8] = b"\xEF\xBB\xBF";
const KEY_ENCODING: &str = "encoding";
const KEY_BOM: &str = "bom";
const KEY_NEWLINE: &str = "newline";
const KEY_TRAILING_NEWLINE: &str = "trailing_newline";
const KEY_ASCII_ONLY: &str = "ascii_only";
/// 行によってフィールドの数が違う（xlsx に変換したときだけ）。
const KEY_RAGGED: &str = "ragged";
/// 右端の列がすべて空のときの列数（xlsx に変換したときだけ）。
const KEY_COLUMNS: &str = "columns";
/// 元のファイルの区切り文字。
const KEY_DELIMITER: &str = "delimiter";
/// 小数点が `,`（xlsx に変換したときだけ）。
const KEY_DECIMAL_COMMA: &str = "decimal_comma";
/// .csv の区切り文字の候補。小数点に `,` を使う地域の Excel は `;` で区切る。
/// 決め手がなければ、先にあるものにする。
const CSV_DELIMITERS: [char; 3] = [',', ';', '\t'];
/// 区切り文字を判定するときに調べる行の数。
const DETECT_ROWS: usize = 1000;
/// xlsx（ZIP）の先頭。
const ZIP_MAGIC: &[u8] = b"PK\x03\x04";
/// 警告に例として挙げる値の数。
const MAX_EXAMPLES: usize = 3;

pub struct DelimitedText {
    name: &'static str,
    extensions: &'static [&'static str],
    /// サービスとやり取りするときの区切り文字。元のファイルの区切り文字は、.csv では違うことがある。
    delimiter: char,
    mime_type: &'static str,
}

pub const CSV: DelimitedText = DelimitedText {
    name: "CSV",
    extensions: &["csv"],
    delimiter: ',',
    mime_type: "text/csv",
};

pub const TSV: DelimitedText = DelimitedText {
    name: "TSV",
    extensions: &["tsv"],
    delimiter: '\t',
    mime_type: "text/tab-separated-values",
};

impl FormatProfile for DelimitedText {
    fn name(&self) -> String {
        self.name.to_owned()
    }
    fn extensions(&self) -> &[&str] {
        self.extensions
    }
    fn mime_type(&self) -> &'static str {
        self.mime_type
    }
    fn family(&self) -> Family {
        Family::DelimitedText
    }
    fn kind(&self) -> Kind {
        Kind::Spreadsheet
    }

    fn pre_upload(&self, file: &LocalFile, provider: ProviderId) -> Result<Prepared> {
        let (encoding, bom, text) = decode(&file.bytes)?;
        let newline = if text.contains("\r\n") || !text.contains('\n') {
            "crlf"
        } else {
            "lf"
        };
        let trailing_newline = text.ends_with('\n');

        let mut meta = FormatMeta::new();
        meta.insert(KEY_ENCODING.into(), encoding.name().into());
        meta.insert(KEY_BOM.into(), bom.to_string());
        meta.insert(KEY_NEWLINE.into(), newline.into());
        meta.insert(KEY_TRAILING_NEWLINE.into(), trailing_newline.to_string());
        meta.insert(KEY_ASCII_ONLY.into(), text.is_ascii().to_string());
        let delimiter = if self.delimiter == ',' {
            detect_delimiter(&text)
        } else {
            self.delimiter
        };
        meta.insert(KEY_DELIMITER.into(), delimiter.into());

        // xlsx への変換では表記が変わらないので、注意は要らない。
        let (bytes, warnings) = match provider {
            ProviderId::Google => {
                let warnings = conversion_warnings(&text, delimiter);
                // エクスポートはいつも `,` 区切りなので、送るときもそろえる。
                let text = change_delimiter(text, delimiter, self.delimiter);
                (text.into_bytes(), warnings)
            }
            ProviderId::Microsoft => (to_workbook(&text, delimiter, &mut meta)?, Vec::new()),
        };
        Ok(Prepared {
            bytes,
            meta,
            warnings,
        })
    }

    fn post_fetch(&self, bytes: Vec<u8>, meta: &FormatMeta) -> Result<Vec<u8>> {
        let get = |key: &str| {
            meta.get(key)
                .map(String::as_str)
                .with_context(|| err!("csv-meta-missing", key = key))
        };
        let encoding = Encoding::for_label(get(KEY_ENCODING)?.as_bytes())
            .context(err!("csv-meta-encoding"))?;
        let mut bom = get(KEY_BOM)? == "true";
        let newline = if get(KEY_NEWLINE)? == "lf" {
            "\n"
        } else {
            "\r\n"
        };
        let trailing_newline = get(KEY_TRAILING_NEWLINE)? == "true";

        // 以前の版で開いたファイルには、区切り文字の記録がない。
        let delimiter = meta
            .get(KEY_DELIMITER)
            .and_then(|v| v.chars().next())
            .unwrap_or(self.delimiter);

        let text = if bytes.starts_with(ZIP_MAGIC) {
            from_workbook(&bytes, delimiter, meta)?
        } else {
            let text = String::from_utf8(strip_utf8_bom(&bytes).to_vec())
                .with_context(|| err!("csv-export-not-utf8", format = self.name))?;
            change_delimiter(text, self.delimiter, delimiter)
        };
        let normalized = text.replace("\r\n", "\n");
        let body = normalized.trim_end_matches('\n');
        let mut out = body.replace('\n', newline);
        if trailing_newline && !body.is_empty() {
            out.push_str(newline);
        }
        // ASCII だけのファイルは文字コードを判定できず UTF-8 扱いになる。そこに日本語などが
        // 加わったら BOM を付け、Excel でも UTF-8 として正しく読めるようにする。
        if encoding == UTF_8
            && !out.is_ascii()
            && meta.get(KEY_ASCII_ONLY).is_some_and(|v| v == "true")
        {
            bom = true;
        }
        encode(&out, encoding, bom)
    }
}

/// 文字コードを判定してデコードする。戻り値は（文字コード, BOM の有無, 本文）。
fn decode(bytes: &[u8]) -> Result<(&'static Encoding, bool, String)> {
    // BOM は UTF-8 / UTF-16LE / UTF-16BE のどれか。
    if let Some((encoding, bom_len)) = Encoding::for_bom(bytes) {
        let text = encoding
            .decode_without_bom_handling_and_without_replacement(&bytes[bom_len..])
            .with_context(|| err!("csv-bom-mismatch", encoding = encoding.name()))?;
        // UTF-32LE の BOM は UTF-16LE の BOM で始まるので、ここで NUL として見つかる。
        if text.contains('\0') {
            bail!(err!("csv-contains-nul"));
        }
        return Ok((encoding, true, text.into_owned()));
    }
    // BOM のない UTF-16 は、英数字だけなら UTF-8 としても読めてしまう。推測で書き戻すと
    // 壊すおそれがあるので、NUL があれば止める。
    if bytes.contains(&0) {
        bail!(err!("csv-contains-nul"));
    }
    if let Ok(text) = std::str::from_utf8(bytes) {
        return Ok((UTF_8, false, text.to_owned()));
    }
    let mut detector = EncodingDetector::new();
    detector.feed(bytes, true);
    let encoding = detector.guess(None, true);
    let text = encoding
        .decode_without_bom_handling_and_without_replacement(bytes)
        .with_context(|| err!("csv-detect-failed", encoding = encoding.name()))?;
    Ok((encoding, false, text.into_owned()))
}

/// 元の文字コードに戻す。表せない文字があれば、その文字を挙げて失敗する。
fn encode(text: &str, encoding: &'static Encoding, bom: bool) -> Result<Vec<u8>> {
    if encoding == UTF_8 {
        let mut out = Vec::with_capacity(text.len() + 3);
        if bom {
            out.extend_from_slice(UTF8_BOM);
        }
        out.extend_from_slice(text.as_bytes());
        return Ok(out);
    }
    // encoding_rs は UTF-16 に書き出せない（UTF-8 になる）。
    if encoding == UTF_16LE || encoding == UTF_16BE {
        let to_bytes = if encoding == UTF_16LE {
            u16::to_le_bytes
        } else {
            u16::to_be_bytes
        };
        let bom = bom.then_some(0xFEFF);
        return Ok(bom
            .into_iter()
            .chain(text.encode_utf16())
            .flat_map(to_bytes)
            .collect());
    }
    let (bytes, _, had_errors) = encoding.encode(text);
    if had_errors {
        let mut chars: Vec<char> = text
            .chars()
            .filter(|c| encoding.encode(c.encode_utf8(&mut [0; 4])).2)
            .collect();
        chars.sort_unstable();
        chars.dedup();
        let mut list = chars
            .iter()
            .take(10)
            .map(|c| t!("quoted", text = c.to_string()))
            .collect::<Vec<_>>()
            .join(&t!("list-separator"));
        if chars.len() > 10 {
            list = t!("list-and-more", list = list);
        }
        bail!(err!(
            "csv-unencodable",
            chars = list,
            encoding = encoding.name()
        ));
    }
    Ok(bytes.into_owned())
}

fn strip_utf8_bom(bytes: &[u8]) -> &[u8] {
    bytes.strip_prefix(UTF8_BOM).unwrap_or(bytes)
}

/// .csv の区切り文字を判定する。2 列以上で、列の数がそろっている行が最も多いものを選ぶ。
fn detect_delimiter(text: &str) -> char {
    let scores = CSV_DELIMITERS.map(|d| (d, consistent_rows(text, d)));
    let best = scores.iter().map(|(_, score)| *score).max().unwrap_or(0);
    let mut tied = scores.iter().filter(|(_, score)| *score == best);
    let first = tied.next().map_or(',', |(d, _)| *d);
    match tied.next() {
        // `1,5;2,5` のような行だけなら、`,` は小数点とみなす。
        Some((other, _)) if best > 0 && first == ',' && commas_are_decimal(text) => *other,
        _ => first,
    }
}

/// 最も多い列数（2 以上）の行の数。
fn consistent_rows(text: &str, delimiter: char) -> usize {
    let mut counts: BTreeMap<usize, usize> = BTreeMap::new();
    let mut add = |columns: usize| {
        if columns > 1 {
            *counts.entry(columns).or_default() += 1;
        }
    };
    let (mut rows, mut columns) = (0, 1);
    let (mut in_quotes, mut at_start) = (false, true);
    for c in text.chars() {
        if in_quotes {
            // `""` は閉じてすぐ開くのと同じなので、区別しなくてよい。
            in_quotes = c != '"';
            at_start = !in_quotes;
        } else if c == '"' && at_start {
            in_quotes = true;
        } else if c == '\n' {
            add(columns);
            rows += 1;
            if rows == DETECT_ROWS {
                return counts.into_values().max().unwrap_or(0);
            }
            (columns, at_start) = (1, true);
        } else if c == delimiter {
            columns += 1;
            at_start = true;
        } else {
            at_start = false;
        }
    }
    add(columns);
    counts.into_values().max().unwrap_or(0)
}

/// `,` がすべて数字に挟まれているか。
fn commas_are_decimal(text: &str) -> bool {
    let bytes = text.as_bytes();
    let digit = |i: Option<usize>| i.and_then(|i| bytes.get(i)).is_some_and(u8::is_ascii_digit);
    bytes
        .iter()
        .enumerate()
        .filter(|(_, b)| **b == b',')
        .all(|(i, _)| digit(i.checked_sub(1)) && digit(Some(i + 1)))
}

/// 区切り文字を変える。同じなら何もしない。
fn change_delimiter(text: String, from: char, to: char) -> String {
    if from == to {
        return text;
    }
    let mut out = String::with_capacity(text.len());
    for row in parse(&text, from) {
        for (i, field) in row.iter().enumerate() {
            if i > 0 {
                out.push(to);
            }
            push_field(&mut out, field, to);
        }
        out.push('\n');
    }
    out
}

/// 小数点に `,` を使うファイルか。`;` 区切りで、`1,5` のような値があるか、`1.5` のような値がない。
fn uses_decimal_comma(rows: &[Vec<String>], delimiter: char) -> bool {
    let has_decimal = |point: char| {
        rows.iter().flatten().any(|field| {
            field
                .strip_prefix('-')
                .unwrap_or(field)
                .split_once(point)
                .is_some_and(|(a, b)| {
                    [a, b]
                        .iter()
                        .all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
                })
        })
    };
    delimiter == ';' && (has_decimal(',') || !has_decimal('.'))
}

/// スプレッドシートへの変換で値が変わりそうなセルを探す。
fn conversion_warnings(text: &str, delimiter: char) -> Vec<String> {
    let mut leading_zero = Vec::new();
    let mut long_number = Vec::new();
    let mut date_like = Vec::new();
    let mut currency = Vec::new();
    for field in parse(text, delimiter).iter().flatten() {
        let field = field.trim();
        let digits = field.strip_prefix('-').unwrap_or(field);
        if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) {
            if digits.len() > 15 {
                push_example(&mut long_number, field);
            } else if digits.len() > 1 && digits.starts_with('0') {
                push_example(&mut leading_zero, field);
            }
        } else if is_date_like(field) {
            push_example(&mut date_like, field);
        } else if is_reformatted_currency(field) {
            push_example(&mut currency, field);
        }
    }

    let mut warnings = Vec::new();
    let mut add = |examples: Vec<String>, message: String| {
        if !examples.is_empty() {
            let examples = examples.join(&t!("list-separator"));
            warnings.push(t!(
                "csv-warning-examples",
                message = message,
                examples = examples
            ));
        }
    };
    add(leading_zero, t!("csv-warning-leading-zero"));
    add(long_number, t!("csv-warning-long-number"));
    add(date_like, t!("csv-warning-date"));
    add(currency, t!("csv-warning-currency"));
    if !warnings.is_empty() {
        warnings.push(t!("csv-warning-written-back"));
    }
    warnings
}

fn push_example(examples: &mut Vec<String>, field: &str) {
    if examples.len() < MAX_EXAMPLES && !examples.iter().any(|e| e == field) {
        examples.push(field.to_owned());
    }
}

/// `2024-01-02`, `2024/1/2`, `1/2`, `12:30` のような値か。
fn is_date_like(field: &str) -> bool {
    let parts: Vec<&str> = field.split(['/', '-', ':']).collect();
    (2..=3).contains(&parts.len())
        && parts
            .iter()
            .all(|p| (1..=4).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit()))
}

/// Google スプレッドシートが表記を変えることのある金額か。記号と数字の間に空白がある
/// （`5 €` → `5€`）か、4 桁以上で桁区切りがない（`¥1000` → `¥1,000`）もの。
/// どの通貨が変わるかは、アカウントの地域によって違う。
fn is_reformatted_currency(field: &str) -> bool {
    const SYMBOLS: &[char] = &[
        '€', '$', '£', '¥', '￥', '₩', '₹', '₽', '₫', '₺', '₪', '฿', '₴', '₱',
    ];
    let field = field.strip_prefix('-').unwrap_or(field);
    // `R$`、`NT$` など。
    let letters = field.bytes().take_while(u8::is_ascii_uppercase).count();
    let prefixed = if letters <= 3 && field[letters..].starts_with('$') {
        &field[letters..]
    } else {
        field
    };
    let Some(amount) = prefixed
        .strip_prefix(SYMBOLS)
        .or_else(|| field.strip_suffix(SYMBOLS))
    else {
        return false;
    };
    let number = amount.trim();
    let spaced = number.len() != amount.len();
    let number = number.strip_prefix('-').unwrap_or(number);
    let is_digit = |c: char| c.is_ascii_digit();
    if !number.starts_with(is_digit)
        || !number.ends_with(is_digit)
        || !number
            .chars()
            .all(|c| is_digit(c) || c == '.' || c == ',' || c.is_whitespace())
    {
        return false;
    }
    // `5,00 €` や `R$ 10,00` は、その地域の標準の表記なので変わらない。
    let standard = number
        .rsplit_once(',')
        .is_some_and(|(_, d)| d.len() == 2 && d.chars().all(is_digit));
    let ungrouped = number.chars().take_while(|&c| is_digit(c)).count() >= 4;
    ungrouped || (spaced && !standard)
}

/// 行ごとのフィールド（引用符を外した値）。空行はフィールドのない行にする。
fn parse(text: &str, delimiter: char) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    // フィールドの途中の引用符は、ただの文字として扱う。
    let mut at_start = true;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if in_quotes {
            match c {
                '"' if chars.peek() == Some(&'"') => {
                    field.push('"');
                    chars.next();
                }
                '"' => in_quotes = false,
                c => field.push(c),
            }
            continue;
        }
        match c {
            '"' if at_start => {
                in_quotes = true;
                at_start = false;
            }
            '\r' | '\n' => {
                if c == '\r' && chars.peek() == Some(&'\n') {
                    chars.next();
                }
                if !row.is_empty() || !at_start {
                    row.push(std::mem::take(&mut field));
                }
                rows.push(std::mem::take(&mut row));
                at_start = true;
            }
            c if c == delimiter => {
                row.push(std::mem::take(&mut field));
                at_start = true;
            }
            c => {
                field.push(c);
                at_start = false;
            }
        }
    }
    if !row.is_empty() || !at_start {
        row.push(field);
        rows.push(row);
    }
    rows
}

/// xlsx にして、読み戻すときに必要な情報を `meta` に記録する。
fn to_workbook(text: &str, delimiter: char, meta: &mut FormatMeta) -> Result<Vec<u8>> {
    let mut rows = parse(text, delimiter);
    while rows.last().is_some_and(Vec::is_empty) {
        rows.pop();
    }
    let width = rows.first().map_or(0, Vec::len);
    let ragged = rows.iter().any(|r| r.len() != width);
    if ragged {
        meta.insert(KEY_RAGGED.into(), "true".into());
    } else if rows.iter().all(|r| r.last().is_some_and(String::is_empty)) {
        // 右端の列が空だと、読み戻したときに列があったことが分からない。
        meta.insert(KEY_COLUMNS.into(), width.to_string());
    }
    let decimal_comma = uses_decimal_comma(&rows, delimiter);
    meta.insert(KEY_DECIMAL_COMMA.into(), decimal_comma.to_string());
    workbook::write(&rows, ragged, decimal_comma)
}

/// 先頭のシートを、LF 区切りの CSV / TSV にする。
fn from_workbook(bytes: &[u8], delimiter: char, meta: &FormatMeta) -> Result<String> {
    let decimal_comma = meta.get(KEY_DECIMAL_COMMA).is_some_and(|v| v == "true");
    let sheet = workbook::read(bytes, decimal_comma)?;
    let ragged = meta.get(KEY_RAGGED).is_some_and(|v| v == "true");
    let last_value = |row: &BTreeMap<usize, String>| {
        row.iter()
            .rev()
            .find(|(_, v)| !v.is_empty())
            .map(|(c, _)| c + 1)
    };
    // 行の長さがそろっていないファイルでは、行ごとにセルのあるところまでを書く。
    let width = if ragged {
        0
    } else {
        let columns = meta
            .get(KEY_COLUMNS)
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        sheet
            .rows
            .values()
            .filter_map(last_value)
            .max()
            .unwrap_or(0)
            .max(columns)
    };
    // 書式だけが残った末尾の行は書かない。
    let height = sheet
        .rows
        .iter()
        .rev()
        .find(|(_, row)| last_value(row).is_some())
        .map_or(0, |(r, _)| r + 1);

    let mut out = String::new();
    let empty = BTreeMap::new();
    for r in 0..height {
        let row = sheet.rows.get(&r).unwrap_or(&empty);
        let cells = if ragged {
            row.last_key_value().map_or(0, |(c, _)| c + 1)
        } else {
            width
        };
        for c in 0..cells {
            if c > 0 {
                out.push(delimiter);
            }
            if let Some(value) = row.get(&c) {
                push_field(&mut out, value, delimiter);
            }
        }
        out.push('\n');
    }
    Ok(out)
}

fn push_field(out: &mut String, value: &str, delimiter: char) {
    if value.contains([delimiter, '"', '\r', '\n']) {
        out.push('"');
        out.push_str(&value.replace('"', "\"\""));
        out.push('"');
    } else {
        out.push_str(value);
    }
}

#[cfg(test)]
mod tests {
    use encoding_rs::SHIFT_JIS;

    use super::*;

    fn local(bytes: &[u8]) -> LocalFile {
        LocalFile {
            path: "test.csv".into(),
            bytes: bytes.to_vec(),
            sha256: String::new(),
        }
    }

    /// Google のエクスポートを模して、UTF-8・LF・末尾改行なしで返す。
    fn roundtrip(original: &[u8]) -> Vec<u8> {
        let prepared = CSV
            .pre_upload(&local(original), ProviderId::Google)
            .unwrap();
        let text = String::from_utf8(prepared.bytes).unwrap();
        let exported = text.replace("\r\n", "\n").trim_end().to_owned();
        CSV.post_fetch(exported.into_bytes(), &prepared.meta)
            .unwrap()
    }

    #[test]
    fn shift_jis_crlf_roundtrip() {
        let text =
            "氏名,住所,備考\r\n山田太郎,東京都千代田区,ﾃｽﾄ①\r\n鈴木花子,大阪府大阪市,髙橋\r\n";
        let (sjis, _, errors) = SHIFT_JIS.encode(text);
        assert!(!errors);
        let prepared = CSV.pre_upload(&local(&sjis), ProviderId::Google).unwrap();
        assert_eq!(prepared.meta[KEY_ENCODING], "Shift_JIS");
        assert_eq!(String::from_utf8(prepared.bytes).unwrap(), text);
        assert_eq!(roundtrip(&sjis), sjis.as_ref());
    }

    /// 表示言語のある地域で、Excel が CSV を保存するときの文字コード。
    #[test]
    fn regional_encodings_roundtrip() {
        use encoding_rs::{BIG5, EUC_KR, WINDOWS_1252};
        for (encoding, text) in [
            (
                WINDOWS_1252,
                "Name,Straße,Preis\r\nJörg Müller,Königsallee 5,10 €\r\n",
            ),
            (
                WINDOWS_1252,
                "Nom,Adresse\r\nHélène Lefèvre,3 rue de l’Église\r\n",
            ),
            (WINDOWS_1252, "Nombre,Año\r\nÍñigo Peña,¿Cuál?\r\n"),
            (
                WINDOWS_1252,
                "Nome,Endereço\r\nJoão Conceição,São Paulo\r\n",
            ),
            (
                EUC_KR,
                "이름,주소,비고\r\n김민수,서울특별시 강남구,확인\r\n",
            ),
            (BIG5, "姓名,地址,備註\r\n陳小明,臺北市信義區,測試資料\r\n"),
        ] {
            let (original, _, errors) = encoding.encode(text);
            assert!(!errors);
            let prepared = CSV
                .pre_upload(&local(&original), ProviderId::Google)
                .unwrap();
            assert_eq!(String::from_utf8(prepared.bytes).unwrap(), text);
            assert_eq!(prepared.meta[KEY_ENCODING], encoding.name());
            assert_eq!(roundtrip(&original), original.as_ref());
        }
    }

    #[test]
    fn detects_delimiter() {
        for (text, expected) in [
            ("a,b\r\n1,2\r\n", ','),
            ("a;b\r\n1;2\r\n", ';'),
            ("a\tb\r\n1\t2\r\n", '\t'),
            ("Name;Preis\nA;1,5\nB;2,50\n", ';'),
            ("1,5;2,5\n3,5;4,5\n", ';'),
            ("1,5\t2,5\n", '\t'),
            ("a,b\nx;y,1\nz,2\n", ','),
            ("\"x;y\",\"z;w\"\n\"a;b\",c\n", ','),
            ("\"a, \"\"b\"\", c\";1\n\"d\ne\";2\n", ';'),
            ("a;b;c\n\n1;2\n3;4;5", ';'),
            ("only\none\n", ','),
            ("", ','),
        ] {
            assert_eq!(detect_delimiter(text), expected, "{text:?}");
        }
    }

    #[test]
    fn other_delimiters_roundtrip() {
        for original in [
            "Name;Preis;Notiz\r\nJörg;1,50;\"a;b\"\r\nAnna;1.234,00;x, y\r\n",
            "a;b\n1;2",
            "a\tb,c\r\n1\t2\r\n",
        ] {
            let prepared = CSV
                .pre_upload(&local(original.as_bytes()), ProviderId::Google)
                .unwrap();
            // Google には `,` 区切りで送る。
            let sent = String::from_utf8(prepared.bytes).unwrap();
            assert_eq!(detect_delimiter(&sent), ',', "{sent:?}");
            let out = String::from_utf8(roundtrip(original.as_bytes())).unwrap();
            assert_eq!(out, original);
            let out = workbook_roundtrip(&CSV, original.as_bytes());
            assert_eq!(String::from_utf8(out).unwrap(), original);
        }
        // TSV はいつもタブ区切り。
        let prepared = TSV
            .pre_upload(&local(b"a;b\r\n1;2\r\n"), ProviderId::Google)
            .unwrap();
        assert_eq!(prepared.bytes, b"a;b\r\n1;2\r\n");
        // 区切り文字の記録がない、以前の版のセッション。
        let mut prepared = CSV
            .pre_upload(&local(b"a,b\r\n"), ProviderId::Google)
            .unwrap();
        prepared.meta.remove(KEY_DELIMITER);
        assert_eq!(
            CSV.post_fetch(b"a,c".to_vec(), &prepared.meta).unwrap(),
            b"a,c\r\n"
        );
    }

    #[test]
    fn typed_numbers_follow_the_decimal_separator() {
        for (original, expected) in [
            ("a;b\r\n1,5;2\r\n", "2,5;-0,25\r\n"),
            ("a;b\r\n1;2\r\n", "2,5;-0,25\r\n"),
            ("a;b\r\n1.5;2\r\n", "2.5;-0.25\r\n"),
            ("a,b\r\n1.5,2\r\n", "2.5,-0.25\r\n"),
        ] {
            let prepared = CSV
                .pre_upload(&local(original.as_bytes()), ProviderId::Microsoft)
                .unwrap();
            // エディタで数値を入力した xlsx。
            let typed = vec![vec!["2.5".to_owned(), "-0.25".to_owned()]];
            let edited = workbook::write(&typed, false, false).unwrap();
            let out = CSV.post_fetch(edited, &prepared.meta).unwrap();
            assert_eq!(String::from_utf8(out).unwrap(), expected);
        }
    }

    #[test]
    fn utf8_bom_lf_roundtrip() {
        let original = "\u{FEFF}a,b\nあ,い\n".as_bytes();
        let prepared = CSV
            .pre_upload(&local(original), ProviderId::Google)
            .unwrap();
        assert!(!prepared.bytes.starts_with(UTF8_BOM));
        assert_eq!(roundtrip(original), original);
    }

    #[test]
    fn no_trailing_newline_roundtrip() {
        let original = b"a,b\r\n1,2";
        assert_eq!(roundtrip(original), original);
    }

    #[test]
    fn ascii_file_gets_bom_when_non_ascii_added() {
        let prepared = CSV
            .pre_upload(&local(b"a,b\r\n"), ProviderId::Google)
            .unwrap();
        let out = CSV
            .post_fetch("a,あ\n".as_bytes().to_vec(), &prepared.meta)
            .unwrap();
        assert_eq!(out, "\u{FEFF}a,あ\r\n".as_bytes());
        let out = CSV.post_fetch(b"a,c\n".to_vec(), &prepared.meta).unwrap();
        assert_eq!(out, b"a,c\r\n");
    }

    #[test]
    fn unmappable_char_is_reported() {
        let (sjis, _, _) = SHIFT_JIS.encode("番号\r\n");
        let prepared = CSV.pre_upload(&local(&sjis), ProviderId::Google).unwrap();
        let err = CSV
            .post_fetch("a😀\n".as_bytes().to_vec(), &prepared.meta)
            .unwrap_err();
        assert!(err.to_string().contains("😀"), "{err}");
    }

    fn utf16(text: &str, to_bytes: fn(u16) -> [u8; 2]) -> Vec<u8> {
        text.encode_utf16().flat_map(to_bytes).collect()
    }

    #[test]
    fn utf16_bom_roundtrip() {
        for to_bytes in [u16::to_le_bytes, u16::to_be_bytes] {
            for text in [
                "\u{FEFF}名前,値\r\n髙橋😀,1\r\n",
                "\u{FEFF}a,b\n1,2",
                "\u{FEFF}",
            ] {
                let original = utf16(text, to_bytes);
                assert_eq!(roundtrip(&original), original);
                assert_eq!(workbook_roundtrip(&CSV, &original), original);
            }
            // ASCII だけのファイルに日本語を書き足しても、UTF-16 のまま保存する。
            let prepared = CSV
                .pre_upload(
                    &local(&utf16("\u{FEFF}a,b\r\n", to_bytes)),
                    ProviderId::Google,
                )
                .unwrap();
            assert_eq!(prepared.bytes, b"a,b\r\n");
            let out = CSV.post_fetch("a,東京😀".into(), &prepared.meta).unwrap();
            assert_eq!(out, utf16("\u{FEFF}a,東京😀\r\n", to_bytes));
        }
    }

    #[test]
    fn rejects_nul_and_broken_utf16() {
        for bytes in [
            // BOM のない UTF-16
            &utf16("a,b\r\n", u16::to_le_bytes)[..],
            &utf16("名前,値\r\n", u16::to_be_bytes),
            // UTF-32LE
            b"\xFF\xFE\0\0a\0\0\0",
            // 途中で切れた UTF-16 と、片方だけのサロゲート
            b"\xFF\xFEa\0b",
            b"\xFF\xFE\x3D\xD8a\0",
        ] {
            for provider in [ProviderId::Google, ProviderId::Microsoft] {
                assert!(
                    CSV.pre_upload(&local(bytes), provider).is_err(),
                    "{bytes:?}"
                );
            }
        }
    }

    #[test]
    fn warns_about_conversions() {
        let w = conversion_warnings(
            "id,code,date,n\r\n1,\"001\",2024-01-02,1234567890123456\r\n",
            ',',
        );
        assert!(w[0].contains("001"), "{w:?}");
        assert!(w[1].contains("1234567890123456"), "{w:?}");
        assert!(w[2].contains("2024-01-02"), "{w:?}");
        assert!(conversion_warnings("a,b\r\n1,2.5\r\n-3,x\r\n", ',').is_empty());
    }

    /// Google で実際に往復させて確かめた表記（日本のアカウント）。
    #[test]
    fn warns_about_currency() {
        for field in [
            "5 €",
            "5\u{a0}€",
            "-5 €",
            "€ 5",
            "5.00 €",
            "1,234.00 €",
            "¥1000",
            "¥ 1,000",
            "R$ 1000,00",
        ] {
            assert!(is_reformatted_currency(field), "{field}");
        }
        for field in [
            "5€",
            "€5",
            "5,00 €",
            "1.234,00 €",
            "1 234,00 €",
            "$5.00",
            "-$5.00",
            "$1,234.50",
            "¥1,000",
            "R$ 10,00",
            "NT$1,000",
            "1000",
            "5 EUR",
            "€",
            "$",
            "",
            "US",
            "a $",
            "東京 €",
        ] {
            assert!(!is_reformatted_currency(field), "{field}");
        }
        let w = conversion_warnings("a;b\r\nx;5 €\r\n", ';');
        assert_eq!(w.len(), 2, "{w:?}");
        assert!(w[0].contains("5 €"), "{w:?}");
    }

    #[test]
    fn tsv_roundtrip_and_warnings() {
        let original = b"id\tcode\r\n1\t007\r\n";
        let prepared = TSV
            .pre_upload(&local(original), ProviderId::Google)
            .unwrap();
        assert!(
            prepared.warnings[0].contains("007"),
            "{:?}",
            prepared.warnings
        );
        let exported = "id\tcode\n1\t007".as_bytes().to_vec();
        assert_eq!(TSV.post_fetch(exported, &prepared.meta).unwrap(), original);
        assert_eq!(TSV.mime_type(), "text/tab-separated-values");
    }

    #[test]
    fn parses_quoted_fields() {
        assert_eq!(
            parse("a,\"b,c\",\"d\"\"e\"\r\n\"x\ny\",\n\n5\" x,1", ','),
            [
                vec!["a", "b,c", "d\"e"],
                vec!["x\ny", ""],
                vec![],
                vec!["5\" x", "1"]
            ]
        );
    }

    /// 編集せずに xlsx から戻す。
    fn workbook_roundtrip(profile: &DelimitedText, original: &[u8]) -> Vec<u8> {
        let prepared = profile
            .pre_upload(&local(original), ProviderId::Microsoft)
            .unwrap();
        assert!(prepared.bytes.starts_with(ZIP_MAGIC));
        assert!(prepared.warnings.is_empty());
        profile.post_fetch(prepared.bytes, &prepared.meta).unwrap()
    }

    #[test]
    fn workbook_keeps_contents() {
        for original in [
            "id,code,date,price\r\n1,001,2024/1/2,1.50\r\n2,1234567890123456,1-2,10%\r\n",
            "a,b,\n1,2,\n",
            "a,b\n1,2",
            ",a\n,1\n",
            "a\n\nb,,\n1,2,3,4\n",
            "\"a,b\",\"say \"\"hi\"\"\",\"x\ny\"\n1,2,3\n",
            "\u{FEFF}名前,値\r\n東京,1\r\n",
            "",
        ] {
            let out = workbook_roundtrip(&CSV, original.as_bytes());
            assert_eq!(String::from_utf8(out).unwrap(), original);
        }
        assert_eq!(workbook_roundtrip(&TSV, b"a,b\t007\r\n"), b"a,b\t007\r\n");
        let (sjis, _, _) = SHIFT_JIS.encode("氏名,番号\r\n髙橋,007\r\n");
        assert_eq!(workbook_roundtrip(&CSV, &sjis), sjis.as_ref());
    }
}
