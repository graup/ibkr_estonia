use crate::models::{AssetCategory, TaxRecord, TradeType};
use comfy_table::modifiers::UTF8_ROUND_CORNERS;
use comfy_table::presets::UTF8_FULL;
use comfy_table::{Cell, Table};
use rust_decimal::Decimal;

pub struct EmtaFormatter;

impl EmtaFormatter {
    pub fn format(records: &[TaxRecord]) -> Table {
        let mut table = Table::new();
        table
            .load_preset(UTF8_FULL)
            .apply_modifier(UTF8_ROUND_CORNERS)
            .set_header(vec![
                "ISIN",
                "Nimetus",
                "Riik",
                "Liik",
                "Võõrandamise kuupäev",
                "Kogus",
                "Soetamise hind/kulud",
                "Võõrandamise kulu",
                "Võõrandamise hind",
                "Kinnipeetud tulumaks",
            ]);

        let format_amount = |amount: Decimal| {
            let s = format!("{:.2}", amount);
            // remove trailing .00 for cleaner display just like Ruby does (optional, sticking to .2 is fine)
            s
        };

        for record in records {
            let liik = match record.asset_category {
                AssetCategory::Stock => "aktsia",
                AssetCategory::Option => "optsioon",
                AssetCategory::Bill => "võlaväärtpaber",
            };

            let country = extract_country(record.isin.as_deref());
            // Use the full description for the "Nimetus" column per user request
            // Fall back to symbol_name if description is somehow empty
            let display_name = if record.symbol_description.is_empty() {
                &record.symbol_name
            } else {
                &record.symbol_description
            };

            // Calculate values
            let (acquisition_price, acquisition_cost, transfer_price, transfer_cost) =
                match record.trade_type {
                    TradeType::Sell => {
                        // Long position closed
                        // Open = Buy, Close = Sell
                        let acquisition_price = record.open_amount;
                        let acquisition_cost = record.open_commission;
                        let transfer_price = record.close_price * record.quantity;
                        let transfer_cost = record.close_commission;
                        (
                            acquisition_price,
                            acquisition_cost,
                            transfer_price,
                            transfer_cost,
                        )
                    }
                    TradeType::Buy => {
                        // Short position closed
                        // Open = Sell, Close = Buy
                        let acquisition_price = record.close_price * record.quantity;
                        let acquisition_cost = record.close_commission;
                        let transfer_price = record.open_amount;
                        let transfer_cost = record.open_commission;
                        (
                            acquisition_price,
                            acquisition_cost,
                            transfer_price,
                            transfer_cost,
                        )
                    }
                };

            let acquisition_total = acquisition_price + acquisition_cost;

            table.add_row(vec![
                Cell::new(record.isin.as_deref().unwrap_or("ISIN NOT FOUND")),
                Cell::new(&display_name),
                Cell::new(&country),
                Cell::new(liik),
                Cell::new(record.date.format("%d.%m.%Y").to_string()),
                Cell::new(record.quantity.to_string()),
                Cell::new(format_amount(acquisition_total)),
                Cell::new(format_amount(transfer_cost)),
                Cell::new(format_amount(transfer_price)),
                Cell::new("0"), // Kinnipeetud tulumaks is 0 for trades
            ]);
        }

        table
    }
}

pub fn extract_country(isin: Option<&str>) -> &str {
    match isin {
        Some(s) if s.len() >= 2 => &s[0..2],
        _ => "",
    }
}
