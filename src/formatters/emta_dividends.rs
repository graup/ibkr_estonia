use crate::formatters::emta::extract_country;
use crate::models::DividendTaxRecord;
use comfy_table::modifiers::UTF8_ROUND_CORNERS;
use comfy_table::presets::UTF8_FULL;
use comfy_table::{Cell, Table};
use rust_decimal::Decimal;

pub struct EmtaDividendsFormatter;

impl EmtaDividendsFormatter {
    pub fn format(records: &[DividendTaxRecord]) -> Table {
        let mut table = Table::new();
        table
            .load_preset(UTF8_FULL)
            .apply_modifier(UTF8_ROUND_CORNERS)
            .set_header(vec![
                "ISIN",
                "Nimetus",
                "Riik",
                "Liik",
                "Valuuta",
                "Brutosumma",
                "Saamise kuupäev",
                "Kinnipeetud tulumaks",
                "Kinnipeetud tulumaksu kuupäev",
                "Netosumma EUR-s",
            ]);

        let format_amount = |amount: Decimal| format!("{:.2}", amount);

        let mut total_gross_eur = Decimal::ZERO;
        let mut total_tax_eur = Decimal::ZERO;
        let mut total_net_eur = Decimal::ZERO;

        for record in records {
            let country = extract_country(record.isin.as_deref());

            // Convert to EUR for the totals
            // Wait, gross amount and tax in the table are printed in original currency!
            // Netosumma in EUR is printed in column 10
            let rate = record.fx_rate_to_base.unwrap_or(Decimal::ONE);
            let net_eur = (record.gross_amount - record.tax) * rate;
            let gross_eur = record.gross_amount * rate;
            let tax_eur = record.tax * rate;

            total_gross_eur += gross_eur;
            total_tax_eur += tax_eur;
            total_net_eur += net_eur;

            table.add_row(vec![
                Cell::new(record.isin.as_deref().unwrap_or("ISIN NOT FOUND")),
                Cell::new(&record.symbol_name),
                Cell::new(&country),
                Cell::new("dividend"),
                Cell::new(&record.currency),
                Cell::new(format_amount(record.gross_amount)),
                Cell::new(record.date.format("%d.%m.%Y").to_string()),
                Cell::new(format_amount(record.tax)),
                Cell::new(record.date.format("%d.%m.%Y").to_string()),
                Cell::new(format_amount(net_eur)),
            ]);
        }

        table.add_row(vec![
            Cell::new(""),
            Cell::new(""),
            Cell::new(""),
            Cell::new(""),
            Cell::new("IN EUROS:"),
            Cell::new(format_amount(total_gross_eur)),
            Cell::new(""),
            Cell::new(format_amount(total_tax_eur)),
            Cell::new(""),
            Cell::new(format!("FOR 6.5: {}", format_amount(total_net_eur))),
        ]);

        table
    }
}
