use anyhow::{Context, Result, bail, ensure};
use chrono::{Datelike, NaiveDate};
use percent_encoding::{AsciiSet, CONTROLS, utf8_percent_encode};
use unicode_normalization::UnicodeNormalization;

use crate::model::windows_reserved;

const URL_COMPONENT: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'!')
    .add(b'"')
    .add(b'#')
    .add(b'$')
    .add(b'%')
    .add(b'&')
    .add(b'\'')
    .add(b'(')
    .add(b')')
    .add(b'*')
    .add(b'+')
    .add(b',')
    .add(b'/')
    .add(b':')
    .add(b';')
    .add(b'<')
    .add(b'=')
    .add(b'>')
    .add(b'?')
    .add(b'@')
    .add(b'[')
    .add(b'\\')
    .add(b']')
    .add(b'^')
    .add(b'`')
    .add(b'{')
    .add(b'|')
    .add(b'}');

pub fn render_tokens<'a>(
    pattern: &str,
    filename: bool,
    mut lookup: impl FnMut(&str) -> Option<&'a str>,
) -> Result<String> {
    render_tokens_with_format(pattern, filename, |key, _| lookup(key))
}

pub(crate) fn render_tokens_with_format<'a>(
    pattern: &str,
    filename: bool,
    mut lookup: impl FnMut(&str, bool) -> Option<&'a str>,
) -> Result<String> {
    ensure!(pattern.len() <= 16_384, "pola token terlalu panjang");
    let (open, close) = if filename { ("{", "}") } else { ("{{", "}}") };
    let mut remaining = pattern;
    let mut output = String::new();
    while let Some((prefix, rest)) = remaining.split_once(open) {
        ensure!(!prefix.contains(close), "kurung token tidak seimbang");
        output.push_str(prefix);
        let (expression, tail) = rest.split_once(close).context("token belum ditutup")?;
        let mut parts = expression.split('|');
        let key = parts.next().unwrap_or_default().trim();
        ensure!(
            !key.is_empty() && !key.contains(['{', '}']),
            "nama token tidak valid"
        );
        let formatting_filter = parts.clone().any(|filter| {
            let filter = filter.trim();
            matches!(
                filter.split(':').next(),
                Some("date" | "number" | "currency")
            )
        });
        let mut value = lookup(key, formatting_filter)
            .with_context(|| format!("token tidak dikenal: {key}"))?
            .to_owned();
        for filter in parts {
            value = apply_filter(&value, filter.trim())?;
        }
        ensure!(
            output.len().saturating_add(value.len()) <= 65_536,
            "hasil token terlalu panjang"
        );
        output.push_str(&value);
        remaining = tail;
    }
    ensure!(!remaining.contains(close), "kurung token tidak seimbang");
    output.push_str(remaining);
    Ok(output)
}

fn apply_filter(value: &str, filter: &str) -> Result<String> {
    Ok(match filter {
        "trim" => value.trim().into(),
        "upper" | "uppercase" => value.to_uppercase(),
        "lower" | "lowercase" => value.to_lowercase(),
        "title" | "titlecase" => value
            .split_whitespace()
            .map(|word| {
                let mut chars = word.chars();
                chars.next().map_or_else(String::new, |first| {
                    format!("{}{}", first.to_uppercase(), chars.as_str().to_lowercase())
                })
            })
            .collect::<Vec<_>>()
            .join(" "),
        "urlencode" => utf8_percent_encode(value, URL_COMPONENT).to_string(),
        "date" | "date:id_long" | "date:dd/MM/yyyy" | "date:yyyy-MM-dd" => {
            let date = parse_date(value)?;
            let style = match filter {
                "date:dd/MM/yyyy" => DateStyle::Short,
                "date:yyyy-MM-dd" => DateStyle::Iso,
                _ => DateStyle::Long,
            };
            format_date(date, style)
        }
        "number" | "number:id" | "currency" | "currency:IDR" => {
            let number = format_local_number(value, None)?;
            if filter.starts_with("currency") {
                format!("Rp {number}")
            } else {
                number
            }
        }
        _ => bail!("filter tidak dikenal: {filter}"),
    })
}

pub(crate) enum DateStyle {
    Long,
    Short,
    Iso,
}

pub(crate) fn format_date(date: NaiveDate, style: DateStyle) -> String {
    const MONTHS: [&str; 12] = [
        "Januari",
        "Februari",
        "Maret",
        "April",
        "Mei",
        "Juni",
        "Juli",
        "Agustus",
        "September",
        "Oktober",
        "November",
        "Desember",
    ];
    match style {
        DateStyle::Short => date.format("%d/%m/%Y").to_string(),
        DateStyle::Iso => date.format("%Y-%m-%d").to_string(),
        DateStyle::Long => format!(
            "{} {} {}",
            date.day(),
            MONTHS[date.month0() as usize],
            date.year()
        ),
    }
}

fn parse_date(value: &str) -> Result<NaiveDate> {
    let value = value.trim();
    if let Ok(date) = NaiveDate::parse_from_str(value, "%Y-%m-%d") {
        return Ok(date);
    }
    let day_first = NaiveDate::parse_from_str(value, "%d/%m/%Y").ok();
    let month_first = NaiveDate::parse_from_str(value, "%m/%d/%Y").ok();
    if let (Some(left), Some(right)) = (day_first, month_first) {
        ensure!(left == right, "tanggal ambigu: gunakan YYYY-MM-DD");
    }
    day_first.or(month_first).context("tanggal tidak valid")
}

pub(crate) fn format_local_number(value: &str, decimals: Option<u8>) -> Result<String> {
    let value = value.trim();
    let (negative, unsigned) = value
        .strip_prefix('-')
        .map_or((false, value), |value| (true, value));
    let unsigned = unsigned
        .strip_prefix('+')
        .filter(|_| !negative)
        .unwrap_or(unsigned);
    let (whole, fraction, grouping) = match (unsigned.rfind(','), unsigned.rfind('.')) {
        (Some(comma), Some(dot)) if comma > dot => {
            (&unsigned[..comma], &unsigned[comma + 1..], '.')
        }
        (Some(comma), Some(_)) => {
            let dot = unsigned.rfind('.').unwrap_or(comma);
            (&unsigned[..dot], &unsigned[dot + 1..], ',')
        }
        (Some(comma), None) => (&unsigned[..comma], &unsigned[comma + 1..], '.'),
        (None, Some(dot))
            if unsigned.matches('.').count() > 1
                || (unsigned.len() - dot == 4 && (1..=3).contains(&dot)) =>
        {
            (unsigned, "", '.')
        }
        (None, Some(dot)) => (&unsigned[..dot], &unsigned[dot + 1..], ','),
        (None, None) => (unsigned, "", '.'),
    };
    let parts: Vec<_> = whole.split(grouping).collect();
    ensure!(
        !whole.is_empty()
            && parts
                .iter()
                .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
            && (parts.len() == 1
                || (parts[0].len() <= 3 && parts[1..].iter().all(|part| part.len() == 3)))
            && fraction.bytes().all(|b| b.is_ascii_digit())
            && fraction.len() <= if decimals.is_some() { 16 } else { 2 },
        "angka tidak valid atau memiliki terlalu banyak desimal"
    );
    let digits = parts.concat();
    let digits = digits.trim_start_matches('0');
    let digits = if digits.is_empty() { "0" } else { digits };
    let (digits, fraction) = if let Some(decimals) = decimals {
        round_decimal(digits, fraction, usize::from(decimals))
    } else {
        (digits.to_owned(), fraction.to_owned())
    };
    let mut output = if negative {
        "-".to_owned()
    } else {
        String::new()
    };
    for (index, digit) in digits.chars().enumerate() {
        if index != 0 && (digits.len() - index).is_multiple_of(3) {
            output.push('.');
        }
        output.push(digit);
    }
    if !fraction.is_empty() {
        output.push(',');
        output.push_str(&fraction);
    }
    Ok(output)
}

fn round_decimal(whole: &str, fraction: &str, decimals: usize) -> (String, String) {
    let mut digits: Vec<u8> = whole
        .bytes()
        .chain(fraction.bytes().take(decimals))
        .chain(std::iter::repeat_n(
            b'0',
            decimals.saturating_sub(fraction.len()),
        ))
        .collect();
    if fraction
        .as_bytes()
        .get(decimals)
        .is_some_and(|digit| *digit >= b'5')
    {
        let mut carry = true;
        for digit in digits.iter_mut().rev() {
            if *digit == b'9' {
                *digit = b'0';
            } else {
                *digit += 1;
                carry = false;
                break;
            }
        }
        if carry {
            digits.insert(0, b'1');
        }
    }
    let fraction = digits.split_off(digits.len() - decimals);
    (
        digits.into_iter().map(char::from).collect(),
        fraction.into_iter().map(char::from).collect(),
    )
}

pub fn render_filename<'a>(
    pattern: &str,
    row: u32,
    mut lookup: impl FnMut(&str) -> Option<&'a str>,
) -> Result<String> {
    render_filename_with_format(pattern, row, |key, _| lookup(key))
}

pub(crate) fn render_filename_with_format<'a>(
    pattern: &str,
    row: u32,
    lookup: impl FnMut(&str, bool) -> Option<&'a str>,
) -> Result<String> {
    ensure!(
        pattern.to_ascii_lowercase().ends_with(".pdf"),
        "pola nama harus berakhiran .pdf"
    );
    let name = render_tokens_with_format(&pattern[..pattern.len() - 4], true, lookup)?;
    let name = name
        .nfc()
        .filter(|c| !c.is_control() && !"<>:\"/\\|?*".contains(*c))
        .collect::<String>();
    let name = name.trim().trim_end_matches(['.', ' ']);
    let name = if name.is_empty() {
        format!("sertifikat-{row:04}")
    } else {
        name.to_owned()
    };
    Ok(with_pdf_suffix(&name, ""))
}

pub(crate) fn with_pdf_suffix(stem: &str, suffix: &str) -> String {
    let stem = if windows_reserved(stem) {
        format!("_{stem}")
    } else {
        stem.into()
    };
    let mut units = 0;
    let max = 120 - suffix.len() - ".pdf".len();
    let stem: String = stem
        .chars()
        .take_while(|c| {
            units += c.len_utf16();
            units <= max
        })
        .collect();
    format!("{}{suffix}.pdf", stem.trim_end_matches(['.', ' ']))
}

pub(crate) fn neutralize_csv(value: &str) -> String {
    if value.starts_with(['\t', '\r', '\n']) || value.trim_start().starts_with(['=', '+', '-', '@'])
    {
        format!("'{value}")
    } else {
        value.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_names_dates_and_numbers() {
        assert_eq!(
            render_filename("{nama}.pdf", 2, |_| Some("CON")).unwrap(),
            "_CON.pdf"
        );
        assert_eq!(
            render_filename("{nama}.pdf", 2, |_| Some("/")).unwrap(),
            "sertifikat-0002.pdf"
        );
        assert_eq!(
            render_tokens("{{d|date}}", false, |_| Some("30/12/2026")).unwrap(),
            "30 Desember 2026"
        );
        assert!(render_tokens("{{d|date}}", false, |_| Some("01/02/2026")).is_err());
        assert_eq!(
            render_tokens("{{n|number}}", false, |_| Some("1234.56")).unwrap(),
            "1.234,56"
        );
    }
}
