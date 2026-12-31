use anyhow::{Context, Result, bail, ensure};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::tokens::{DateStyle, format_date, format_local_number};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ColumnFormat {
    Text,
    Number {
        decimals: u8,
    },
    Date {
        input: DateInput,
        output: DateOutput,
    },
    Boolean,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DateInput {
    DayFirst,
    MonthFirst,
    Iso,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DateOutput {
    Long,
    Short,
    Iso,
}

pub struct FormattedCell {
    pub display: String,
    pub filter_input: String,
}

impl ColumnFormat {
    pub fn validate(&self) -> Result<()> {
        if let Self::Number { decimals } = self {
            ensure!(*decimals <= 2, "desimal angka harus antara 0 dan 2");
        }
        Ok(())
    }

    pub fn format(&self, raw: &str) -> Result<FormattedCell> {
        self.validate()?;
        let raw_trimmed = raw.trim();
        let (display, filter_input) = if raw_trimmed.is_empty() || matches!(self, Self::Text) {
            (raw.to_owned(), raw.to_owned())
        } else {
            match self {
                Self::Number { decimals } => {
                    let value = format_local_number(raw_trimmed, Some(*decimals))?;
                    (value.clone(), value)
                }
                Self::Date { input, output } => {
                    let pattern = match input {
                        DateInput::DayFirst => "%d/%m/%Y",
                        DateInput::MonthFirst => "%m/%d/%Y",
                        DateInput::Iso => "%Y-%m-%d",
                    };
                    // Calamine already supplies ISO dates for native spreadsheet date cells.
                    let date = NaiveDate::parse_from_str(raw_trimmed, "%Y-%m-%d")
                        .or_else(|_| NaiveDate::parse_from_str(raw_trimmed, pattern))
                        .context("tanggal tidak sesuai format masukan")?;
                    let style = match output {
                        DateOutput::Long => DateStyle::Long,
                        DateOutput::Short => DateStyle::Short,
                        DateOutput::Iso => DateStyle::Iso,
                    };
                    (format_date(date, style), format_date(date, DateStyle::Iso))
                }
                Self::Boolean => {
                    let value = match raw_trimmed.to_ascii_lowercase().as_str() {
                        "1" | "true" | "yes" | "ya" | "y" | "benar" => "Ya",
                        "0" | "false" | "no" | "tidak" | "n" | "salah" => "Tidak",
                        _ => bail!("nilai boolean harus Ya/Tidak, benar/salah, atau 1/0"),
                    };
                    (value.to_owned(), value.to_owned())
                }
                Self::Text => unreachable!(),
            }
        };
        Ok(FormattedCell {
            display,
            filter_input,
        })
    }
}
