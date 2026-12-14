//! CSV / TSV と xlsx の変換。Excel for the web は CSV を CSV のまま編集できないので、
//! Microsoft 365 では xlsx にして送り、戻ってきた xlsx の先頭のシートを読む。
//!
//! Excel に解釈させずに値を置くので、`001` や日付のような値の表記は変わらない。数値として置くのは、
//! 読み戻したときに同じ文字列になるものだけで、ほかは文字列（書式「@」）にする。
//! 書式から表記を決めるため、セルの書式も読む。

use std::{
    collections::{BTreeMap, BTreeSet},
    io::{Cursor, Read},
};

use anyhow::{Context, Result, anyhow};
use cloudedit_i18n::err;
use quick_xml::{
    XmlVersion,
    events::{BytesRef, BytesStart, Event},
};
use rust_xlsxwriter::{Format, IgnoreError, Workbook, XlsxError};
use zip::{ZipArchive, result::ZipError};

/// 標準の書式のままだと、これ以上の長さの整数は指数で表示される。
const GENERAL_INTEGER_DIGITS: usize = 11;

/// 先頭のシートの内容。行ごとに「列 → 値」を持つ。
#[derive(Debug, Default, PartialEq)]
pub struct Sheet {
    pub rows: BTreeMap<usize, BTreeMap<usize, String>>,
}

/// `keep_blanks` なら、空のフィールドにも（書式だけの）セルを置き、行の長さが分かるようにする。
/// `decimal_comma` なら、小数点を `,` とみなす（`1.234` は桁区切りのことがあるので、文字列にする）。
pub fn write(rows: &[Vec<String>], keep_blanks: bool, decimal_comma: bool) -> Result<Vec<u8>> {
    build(rows, keep_blanks, decimal_comma).with_context(|| err!("csv-to-workbook-failed"))
}

fn build(
    rows: &[Vec<String>],
    keep_blanks: bool,
    decimal_comma: bool,
) -> Result<Vec<u8>, XlsxError> {
    let text = Format::new().set_num_format("@");
    let mut number_formats: BTreeMap<usize, Format> = BTreeMap::new();
    let mut text_columns = BTreeSet::new();
    let mut width = 0;
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    for (r, row) in rows.iter().enumerate() {
        let r_index = u32::try_from(r).map_err(|_| XlsxError::RowColumnLimitError)?;
        width = width.max(row.len());
        for (c, field) in row.iter().enumerate() {
            let col = u16::try_from(c).map_err(|_| XlsxError::RowColumnLimitError)?;
            if field.is_empty() {
                if keep_blanks {
                    sheet.write_blank(r_index, col, &text)?;
                }
            } else if let Some((value, decimals)) = exact_number(field, decimal_comma) {
                if decimals == 0 && field.len() < GENERAL_INTEGER_DIGITS {
                    sheet.write_number(r_index, col, value)?;
                } else {
                    let format = number_formats.entry(decimals).or_insert_with(|| {
                        let code = match decimals {
                            0 => "0".to_owned(),
                            n => format!("0.{}", "0".repeat(n)),
                        };
                        Format::new().set_num_format(code)
                    });
                    sheet.write_number_with_format(r_index, col, value, format)?;
                }
            } else {
                // 改行は Excel のセル内改行（LF）にそろえる。
                sheet.write_string_with_format(r_index, col, field.replace("\r\n", "\n"), &text)?;
                if looks_numeric(field) {
                    text_columns.insert(col);
                }
            }
        }
    }
    // 日付や `001` のある列では、書き足した値も入力したとおりに残るようにする。
    for col in text_columns {
        sheet.set_column_format(col, &text)?;
    }
    if let (Some(last_row), Some(last_col)) = (rows.len().checked_sub(1), width.checked_sub(1)) {
        // 「数値が文字列として保存されています」の印を出さない。
        sheet.ignore_error_range(
            0,
            0,
            last_row as u32,
            last_col as u16,
            IgnoreError::NumberStoredAsText,
        )?;
    }
    workbook.save_to_buffer()
}

/// 数値にしても、読み戻したときに同じ文字列になるなら、その値と小数点以下の桁数。
fn exact_number(field: &str, decimal_comma: bool) -> Option<(f64, usize)> {
    let point = if decimal_comma { b',' } else { b'.' };
    if !field
        .bytes()
        .all(|b| b.is_ascii_digit() || b == point || b == b'-')
    {
        return None;
    }
    let field = field.replace(',', ".");
    let decimals = field.split_once('.').map_or(0, |(_, d)| d.len());
    let value: f64 = field.parse().ok()?;
    (decimals <= 15 && number_text(value, decimals) == field).then_some((value, decimals))
}

/// 数字と記号だけの値か（日付、時刻、`001`、電話番号、`1,234` など）。
fn looks_numeric(field: &str) -> bool {
    field.bytes().any(|b| b.is_ascii_digit())
        && field
            .bytes()
            .all(|b| b.is_ascii_digit() || b"/-:.,+%$() ".contains(&b))
}

/// Excel と同じ有効 15 桁の表記。小数点以下が `decimals` 桁に足りなければ 0 で埋める
/// （値を失わないよう、多くても丸めない）。
fn number_text(value: f64, decimals: usize) -> String {
    let rounded: f64 = format!("{value:.14e}").parse().unwrap_or(value);
    if rounded == 0.0 {
        return match decimals {
            0 => "0".to_owned(),
            n => format!("0.{}", "0".repeat(n)),
        };
    }
    if !(1e-15..1e21).contains(&rounded.abs()) {
        return format!("{rounded:E}");
    }
    let mut out = rounded.to_string();
    let have = out.split_once('.').map_or(0, |(_, d)| d.len());
    if have < decimals {
        if have == 0 {
            out.push('.');
        }
        out.push_str(&"0".repeat(decimals - have));
    }
    out
}

/// セルの書式のうち、値の表記に関わるもの。
#[derive(Debug, Clone, Copy, PartialEq)]
enum NumberFormat {
    /// 小数点以下の桁数。
    Number(usize),
    Percent(usize),
    /// 日付・時刻。
    DateTime {
        date: bool,
        time: bool,
    },
    /// 24 時間を超える経過時間（`[h]:mm`）。
    Elapsed,
}

impl NumberFormat {
    fn builtin(id: u32) -> Self {
        match id {
            2 | 4 | 7 | 8 | 39 | 40 | 43 | 44 => Self::Number(2),
            9 => Self::Percent(0),
            10 => Self::Percent(2),
            14..=17 | 27..=31 | 34..=36 | 50..=54 | 57..=58 => Self::DateTime {
                date: true,
                time: false,
            },
            // 55 と 56 は、言語によって年月か月日になる。
            55 | 56 => Self::DateTime {
                date: true,
                time: false,
            },
            18..=21 | 32 | 33 | 45 | 47 => Self::DateTime {
                date: false,
                time: true,
            },
            22 => Self::DateTime {
                date: true,
                time: true,
            },
            46 => Self::Elapsed,
            _ => Self::Number(0),
        }
    }

    fn parse(code: &str) -> Self {
        if code.eq_ignore_ascii_case("general") {
            return Self::Number(0);
        }
        // 引用符の中、`\x`、`_x`、`*x`、`[...]` を除いて、記号だけを見る。
        let mut symbols = String::new();
        let mut chars = code.chars();
        while let Some(c) = chars.next() {
            match c {
                '"' => {
                    chars.by_ref().find(|&c| c == '"');
                }
                '\\' | '_' | '*' => {
                    chars.next();
                }
                '[' => {
                    let inner: String = chars.by_ref().take_while(|&c| c != ']').collect();
                    let inner = inner.to_ascii_lowercase();
                    if !inner.is_empty()
                        && ['h', 'm', 's']
                            .iter()
                            .any(|&u| inner.chars().all(|c| c == u))
                    {
                        return Self::Elapsed;
                    }
                }
                // 正の数の書式だけを見る。
                ';' => break,
                c => symbols.push(c.to_ascii_lowercase()),
            }
        }
        let symbols = symbols.replace("general", "");
        let has = |set: &[char]| symbols.contains(set);
        let date = has(&['y', 'd', 'g', 'e']) && !has(&['0', '#']);
        let time = has(&['h', 's']);
        if date || time {
            return Self::DateTime { date, time };
        }
        if has(&['m']) {
            return Self::DateTime {
                date: true,
                time: false,
            };
        }
        let decimals = symbols
            .split_once('.')
            .map_or(0, |(_, d)| d.chars().take_while(|&c| c == '0').count());
        if has(&['%']) {
            Self::Percent(decimals)
        } else {
            Self::Number(decimals)
        }
    }

    fn render(self, value: f64, date_1904: bool) -> String {
        match self {
            Self::Number(decimals) => number_text(value, decimals),
            Self::Percent(decimals) => format!("{}%", number_text(value * 100.0, decimals)),
            // Excel は負の日付を表示できない。
            _ if value < 0.0 => number_text(value, 0),
            Self::Elapsed => {
                let seconds = (value * 86400.0).round() as u64;
                clock(seconds / 3600, seconds % 3600)
            }
            Self::DateTime { date, time } => {
                let seconds = (value * 86400.0).round() as u64;
                let (days, rest) = ((seconds / 86400) as i64, seconds % 86400);
                let clock = clock(rest / 3600, rest % 3600);
                if !date {
                    return clock;
                }
                let day = date_text(days, date_1904);
                // 時刻のない書式でも、時刻が入っていれば失わない。
                if time || rest != 0 {
                    format!("{day} {clock}")
                } else {
                    day
                }
            }
        }
    }
}

fn clock(hours: u64, rest: u64) -> String {
    let (minutes, seconds) = (rest / 60, rest % 60);
    if seconds == 0 {
        format!("{hours}:{minutes:02}")
    } else {
        format!("{hours}:{minutes:02}:{seconds:02}")
    }
}

/// 日付のシリアル値を `2026-01-05` の形にする。表示の形は見る人の地域の設定で変わるので、
/// どこでも同じに読める形にそろえる。
fn date_text(serial: i64, date_1904: bool) -> String {
    // 1970-01-01 からの日数。1900 年を誤って閏年とするため、1900-03-01 より前は 1 日ずれる。
    let days = match serial {
        s if date_1904 => s - 24107,
        // 実在しない 1900-02-29。
        60 => return "1900-02-29".to_owned(),
        s if s < 60 => s - 25568,
        s => s - 25569,
    };
    // Howard Hinnant の civil_from_days。
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

type Package<'a> = ZipArchive<Cursor<&'a [u8]>>;

/// シートの名前を、タブの並び順で返す。
pub fn sheet_names(bytes: &[u8]) -> Result<Vec<String>> {
    let read = || -> Result<_> {
        let mut package = ZipArchive::new(Cursor::new(bytes))?;
        let info = WorkbookInfo::read(&mut package)?;
        Ok(info.sheets.into_iter().map(|(name, _)| name).collect())
    };
    read().with_context(|| err!("csv-from-workbook-failed"))
}

/// 先頭のシートを読む。`decimal_comma` なら、数値の小数点を `,` で書く。
pub fn read(bytes: &[u8], decimal_comma: bool) -> Result<Sheet> {
    read_first_sheet(bytes, decimal_comma).with_context(|| err!("csv-from-workbook-failed"))
}

fn read_first_sheet(bytes: &[u8], decimal_comma: bool) -> Result<Sheet> {
    let mut package = ZipArchive::new(Cursor::new(bytes))?;
    let info = WorkbookInfo::read(&mut package)?;
    let (_, id) = info.sheets.first().context("no sheets")?;
    let rels = part(&mut package, "xl/_rels/workbook.xml.rels")?.context("no relationships")?;
    let target = relationship(&rels, id)?.context("no worksheet")?;
    let path = match target.strip_prefix('/') {
        Some(absolute) => absolute.to_owned(),
        None => format!("xl/{target}"),
    };
    let strings = match part(&mut package, "xl/sharedStrings.xml")? {
        Some(xml) => shared_strings(&xml)?,
        None => Vec::new(),
    };
    let formats = match part(&mut package, "xl/styles.xml")? {
        Some(xml) => cell_formats(&xml)?,
        None => Vec::new(),
    };
    let xml = part(&mut package, &path)?.context("no worksheet")?;
    worksheet(&xml, &strings, &formats, info.date_1904, decimal_comma)
}

/// パッケージの中の 1 ファイル。なければ `None`。
fn part(package: &mut Package<'_>, path: &str) -> Result<Option<String>> {
    let mut file = match package.by_name(path) {
        Ok(file) => file,
        Err(ZipError::FileNotFound) => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    let mut xml = String::new();
    file.read_to_string(&mut xml)?;
    Ok(Some(xml))
}

/// 要素の始まり・終わりと文字を順に渡す。空要素は、始まりと終わりの 2 回に分けて渡す。
fn each_event(xml: &str, mut f: impl FnMut(Event<'_>) -> Result<()>) -> Result<()> {
    let mut reader = quick_xml::Reader::from_str(xml);
    reader.config_mut().expand_empty_elements = true;
    loop {
        match reader.read_event()? {
            Event::Eof => return Ok(()),
            event => f(event)?,
        }
    }
}

fn attribute(e: &BytesStart<'_>, name: &str) -> Result<Option<String>> {
    Ok(match e.try_get_attribute(name)? {
        Some(a) => Some(a.normalized_value(XmlVersion::Implicit1_0)?.into_owned()),
        None => None,
    })
}

fn is_true(value: Option<String>) -> bool {
    matches!(value.as_deref(), Some("1" | "true"))
}

/// `&amp;` や `&#10;` を文字にする。
fn push_reference(out: &mut String, e: &BytesRef<'_>) -> Result<()> {
    if let Some(c) = e.resolve_char_ref()? {
        out.push(c);
        return Ok(());
    }
    let name = e.decode()?;
    let text = quick_xml::escape::resolve_predefined_entity(&name)
        .ok_or_else(|| anyhow!("unknown entity {name}"))?;
    out.push_str(text);
    Ok(())
}

/// XML に書けない文字の `_x000D_` という表記を元に戻す。
fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find("_x") {
        out.push_str(&rest[..i]);
        let code = rest[i..]
            .get(2..7)
            .and_then(|s| s.strip_suffix('_'))
            .filter(|s| s.bytes().all(|b| b.is_ascii_hexdigit()))
            .and_then(|s| u32::from_str_radix(s, 16).ok())
            .and_then(char::from_u32);
        match code {
            Some(c) => {
                out.push(c);
                rest = &rest[i + 7..];
            }
            None => {
                out.push_str("_x");
                rest = &rest[i + 2..];
            }
        }
    }
    out.push_str(rest);
    out
}

struct WorkbookInfo {
    /// （名前, リレーションシップの ID）。
    sheets: Vec<(String, String)>,
    date_1904: bool,
}

impl WorkbookInfo {
    fn read(package: &mut Package<'_>) -> Result<Self> {
        let xml = part(package, "xl/workbook.xml")?.context("no workbook")?;
        let mut info = Self {
            sheets: Vec::new(),
            date_1904: false,
        };
        each_event(&xml, |event| {
            if let Event::Start(e) = event {
                match e.local_name().as_ref() {
                    b"workbookPr" => info.date_1904 = is_true(attribute(&e, "date1904")?),
                    b"sheet" => info.sheets.push((
                        attribute(&e, "name")?.unwrap_or_default(),
                        attribute(&e, "r:id")?.context("no sheet id")?,
                    )),
                    _ => {}
                }
            }
            Ok(())
        })?;
        Ok(info)
    }
}

fn relationship(xml: &str, id: &str) -> Result<Option<String>> {
    let mut target = None;
    each_event(xml, |event| {
        if let Event::Start(e) = event
            && e.local_name().as_ref() == b"Relationship"
            && attribute(&e, "Id")?.as_deref() == Some(id)
        {
            target = attribute(&e, "Target")?;
        }
        Ok(())
    })?;
    Ok(target)
}

/// 文字列の本文を集める。ふりがな（`rPh`）は除く。
#[derive(Default)]
struct TextCollector {
    text: String,
    in_text: bool,
    in_phonetic: bool,
}

impl TextCollector {
    fn event(&mut self, event: &Event<'_>) -> Result<()> {
        match event {
            Event::Start(e) => match e.local_name().as_ref() {
                b"t" => self.in_text = true,
                b"rPh" => self.in_phonetic = true,
                _ => {}
            },
            Event::End(e) => match e.local_name().as_ref() {
                b"t" => self.in_text = false,
                b"rPh" => self.in_phonetic = false,
                _ => {}
            },
            _ if !self.in_text || self.in_phonetic => {}
            Event::Text(e) => self.text.push_str(&e.decode()?),
            Event::CData(e) => self.text.push_str(&e.decode()?),
            Event::GeneralRef(e) => push_reference(&mut self.text, e)?,
            _ => {}
        }
        Ok(())
    }

    fn take(&mut self) -> String {
        unescape(&std::mem::take(&mut self.text))
    }
}

fn shared_strings(xml: &str) -> Result<Vec<String>> {
    let mut strings = Vec::new();
    let mut text = TextCollector::default();
    each_event(xml, |event| {
        text.event(&event)?;
        if let Event::End(e) = event
            && e.local_name().as_ref() == b"si"
        {
            strings.push(text.take());
        }
        Ok(())
    })?;
    Ok(strings)
}

/// セルの `s` 属性の番号順に並んだ書式。
fn cell_formats(xml: &str) -> Result<Vec<NumberFormat>> {
    let mut custom = BTreeMap::new();
    let mut ids = Vec::new();
    let mut in_cell_xfs = false;
    each_event(xml, |event| {
        match event {
            Event::Start(e) => match e.local_name().as_ref() {
                b"numFmt" => {
                    if let (Some(id), Some(code)) =
                        (attribute(&e, "numFmtId")?, attribute(&e, "formatCode")?)
                    {
                        custom.insert(id.parse::<u32>()?, NumberFormat::parse(&code));
                    }
                }
                b"cellXfs" => in_cell_xfs = true,
                b"xf" if in_cell_xfs => ids.push(match attribute(&e, "numFmtId")? {
                    Some(id) => id.parse::<u32>()?,
                    None => 0,
                }),
                _ => {}
            },
            Event::End(e) if e.local_name().as_ref() == b"cellXfs" => in_cell_xfs = false,
            _ => {}
        }
        Ok(())
    })?;
    Ok(ids
        .into_iter()
        .map(|id| {
            custom
                .get(&id)
                .copied()
                .unwrap_or_else(|| NumberFormat::builtin(id))
        })
        .collect())
}

fn worksheet(
    xml: &str,
    strings: &[String],
    formats: &[NumberFormat],
    date_1904: bool,
    decimal_comma: bool,
) -> Result<Sheet> {
    let mut sheet = Sheet::default();
    // 位置の属性は省略できる。省略されたら 1 つ前の次とみなす。
    let (mut next_row, mut next_col) = (0, 0);
    let mut row = 0;
    let mut kind = String::new();
    let mut format = NumberFormat::Number(0);
    let mut value = String::new();
    let mut in_value = false;
    let mut inline = TextCollector::default();
    let mut in_cell = false;
    each_event(xml, |event| {
        if in_cell {
            inline.event(&event)?;
        }
        match event {
            Event::Start(e) => match e.local_name().as_ref() {
                b"row" => {
                    row = match attribute(&e, "r")? {
                        Some(r) => r.parse::<usize>()?.checked_sub(1).context("bad row")?,
                        None => next_row,
                    };
                    next_row = row + 1;
                    next_col = 0;
                }
                b"c" => {
                    in_cell = true;
                    if let Some(r) = attribute(&e, "r")? {
                        next_col = column(&r).context("bad cell reference")?;
                    }
                    kind = attribute(&e, "t")?.unwrap_or_default();
                    format = match attribute(&e, "s")? {
                        Some(s) => formats.get(s.parse::<usize>()?).copied(),
                        None => None,
                    }
                    .unwrap_or(NumberFormat::Number(0));
                }
                b"v" if in_cell => in_value = true,
                _ => {}
            },
            Event::End(e) => match e.local_name().as_ref() {
                b"v" => in_value = false,
                b"c" => {
                    in_cell = false;
                    let value = std::mem::take(&mut value);
                    let inline = inline.take();
                    let text = match kind.as_str() {
                        "inlineStr" => inline,
                        "s" => strings
                            .get(value.trim().parse::<usize>()?)
                            .context("bad shared string")?
                            .clone(),
                        "str" => unescape(&value),
                        "b" => if value.trim() == "1" { "TRUE" } else { "FALSE" }.to_owned(),
                        "e" | "d" => value,
                        _ if value.trim().is_empty() => String::new(),
                        _ => {
                            let text = format.render(value.trim().parse()?, date_1904);
                            // 日付や時刻の表記に `.` は出てこない。
                            if decimal_comma {
                                text.replace('.', ",")
                            } else {
                                text
                            }
                        }
                    };
                    sheet.rows.entry(row).or_default().insert(next_col, text);
                    next_col += 1;
                }
                _ => {}
            },
            Event::Text(e) if in_value => value.push_str(&e.decode()?),
            Event::CData(e) if in_value => value.push_str(&e.decode()?),
            Event::GeneralRef(e) if in_value => push_reference(&mut value, &e)?,
            _ => {}
        }
        Ok(())
    })?;
    Ok(sheet)
}

/// `AB12` の列（0 から数える）。
fn column(reference: &str) -> Option<usize> {
    reference
        .bytes()
        .take_while(u8::is_ascii_alphabetic)
        .try_fold(0usize, |n, b| {
            n.checked_mul(26)?
                .checked_add((b.to_ascii_uppercase() - b'A') as usize + 1)
        })?
        .checked_sub(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(rows: &[&[&str]]) -> Vec<Vec<String>> {
        rows.iter()
            .map(|r| r.iter().map(|f| f.to_string()).collect())
            .collect()
    }

    #[test]
    fn fields_survive_unchanged() {
        let fields = [
            "001",
            "1.50",
            "0.10",
            "-3",
            "-0",
            "+5",
            "1e5",
            "1E-7",
            "1234567890123456",
            "123456789012345",
            "12345678901",
            "2024/1/2",
            "2024-01-02",
            "1/2",
            "12:30",
            "50%",
            "1,234",
            "TRUE",
            "=1+1",
            "'x",
            "#N/A",
            " a ",
            "a&<b>\"",
            "_x000D_",
            "x\ny",
            "東京",
            "😀",
            ".5",
            "5.",
            "0.1",
            "0.30000000000000004",
            "--1",
            "-",
            ".",
            "0.00",
            "-0.0",
            "https://example.com/",
            "NaN",
            "inf",
        ];
        let input = rows(&[&fields]);
        let sheet = read(&write(&input, false, false).unwrap(), false).unwrap();
        let got: Vec<_> = sheet.rows[&0].values().map(String::as_str).collect();
        assert_eq!(got, fields);
    }

    #[test]
    fn only_exact_numbers_become_numbers() {
        for n in ["1", "-3", "1.50", "0.001", "123456789012345"] {
            assert!(exact_number(n, false).is_some(), "{n}");
        }
        for t in [
            "001",
            "-0",
            "1234567890123456",
            "1e5",
            ".5",
            "5.",
            "1-2",
            "2024-01-02",
        ] {
            assert!(exact_number(t, false).is_none(), "{t}");
        }
    }

    #[test]
    fn keeps_blank_cells_when_asked() {
        let input = rows(&[&["a", "", ""], &["b"]]);
        let sheet = read(&write(&input, true, false).unwrap(), false).unwrap();
        assert_eq!(sheet.rows[&0].len(), 3);
        assert_eq!(sheet.rows[&1].len(), 1);
        let sheet = read(&write(&input, false, false).unwrap(), false).unwrap();
        assert_eq!(sheet.rows[&0].len(), 1);
    }

    #[test]
    fn renders_typed_values() {
        let day = NumberFormat::builtin(14);
        assert_eq!(day.render(45292.0, false), "2024-01-01");
        assert_eq!(day.render(1.0, false), "1900-01-01");
        assert_eq!(day.render(61.0, false), "1900-03-01");
        assert_eq!(day.render(0.0, true), "1904-01-01");
        assert_eq!(
            NumberFormat::builtin(22).render(45292.5, false),
            "2024-01-01 12:00"
        );
        assert_eq!(NumberFormat::builtin(20).render(0.5, false), "12:00");
        assert_eq!(NumberFormat::builtin(46).render(1.5, false), "36:00");
        assert_eq!(NumberFormat::builtin(9).render(0.07, false), "7%");
        assert_eq!(NumberFormat::builtin(10).render(0.125, false), "12.50%");
        // 表示では丸められる値も失わない。
        assert_eq!(NumberFormat::builtin(2).render(1.239, false), "1.239");
        assert_eq!(NumberFormat::builtin(0).render(0.1 + 0.2, false), "0.3");
        assert_eq!(
            NumberFormat::builtin(0).render(123456789012.0, false),
            "123456789012"
        );
    }

    #[test]
    fn parses_number_formats() {
        let date = NumberFormat::DateTime {
            date: true,
            time: false,
        };
        assert_eq!(NumberFormat::parse("m\"月\"d\"日\""), date);
        assert_eq!(
            NumberFormat::parse("[$-411]ggge\"年\"m\"月\"d\"日\";@"),
            date
        );
        assert_eq!(NumberFormat::parse("yyyy/m/d;@"), date);
        assert_eq!(NumberFormat::parse("mmm"), date);
        assert_eq!(NumberFormat::parse("[h]:mm:ss"), NumberFormat::Elapsed);
        assert_eq!(
            NumberFormat::parse("[Red]h:mm AM/PM"),
            NumberFormat::DateTime {
                date: false,
                time: true
            }
        );
        assert_eq!(NumberFormat::parse("General"), NumberFormat::Number(0));
        assert_eq!(
            NumberFormat::parse("General\"個\""),
            NumberFormat::Number(0)
        );
        assert_eq!(NumberFormat::parse("@"), NumberFormat::Number(0));
        assert_eq!(
            NumberFormat::parse("#,##0.00_);[Red]\\(#,##0.00\\)"),
            NumberFormat::Number(2)
        );
        assert_eq!(
            NumberFormat::parse("\"days\" 0.0%"),
            NumberFormat::Percent(1)
        );
        assert_eq!(NumberFormat::parse("0.00E+00"), NumberFormat::Number(2));
    }

    #[test]
    fn reads_excel_markup() {
        let strings = shared_strings(
            "<sst><si><t>東京</t><rPh sb=\"0\" eb=\"2\"><t>トウキョウ</t></rPh></si>\
             <si><r><t>a &amp; </t></r><r><t xml:space=\"preserve\"> b&#10;c</t></r></si></sst>",
        )
        .unwrap();
        assert_eq!(strings, ["東京", "a &  b\nc"]);
        let sheet = worksheet(
            "<worksheet><sheetData><row r=\"2\"><c r=\"B2\" t=\"s\"><v>0</v></c>\
             <c t=\"inlineStr\"><is><t>x</t></is></c><c r=\"AA2\"><f>1+1</f><v>2</v></c>\
             <c t=\"b\"><v>1</v></c><c t=\"str\"><f>A1&amp;B1</f><v>p&lt;q</v></c></row>\
             </sheetData></worksheet>",
            &strings,
            &[],
            false,
            false,
        )
        .unwrap();
        let row: Vec<_> = sheet.rows[&1]
            .iter()
            .map(|(c, v)| (*c, v.as_str()))
            .collect();
        assert_eq!(
            row,
            [(1, "東京"), (2, "x"), (26, "2"), (27, "TRUE"), (28, "p<q")]
        );
    }

    #[test]
    fn lists_sheets() {
        let mut workbook = Workbook::new();
        workbook.add_worksheet().set_name("先頭").unwrap();
        workbook.add_worksheet().set_name("次 & 次").unwrap();
        let bytes = workbook.save_to_buffer().unwrap();
        assert_eq!(sheet_names(&bytes).unwrap(), ["先頭", "次 & 次"]);
        assert!(sheet_names(b"not a zip").is_err());
    }
}
