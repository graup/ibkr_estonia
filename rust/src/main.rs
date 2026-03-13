use clap::Parser;
use comfy_table::modifiers::UTF8_ROUND_CORNERS;
use comfy_table::presets::UTF8_FULL;
use comfy_table::{Cell, Table};
use ib_estonia::engine::tax_report::{generate_dividend_tax_records, TaxReportEngine};
use ib_estonia::formatters::emta::EmtaFormatter;
use ib_estonia::formatters::emta_dividends::EmtaDividendsFormatter;
use ib_estonia::parser::parse_flex_query;

use std::error::Error;

// Main program logic

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// IB flex query XML files
    #[arg(required = true)]
    files: Vec<String>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();

    let mut all_trades = Vec::new();
    let mut all_dividends = Vec::new();
    let mut all_taxes = Vec::new();
    let mut all_symbols = Vec::new();

    for file in &args.files {
        println!(">>> Importing {}", file);
        let mut flex = parse_flex_query(file)?;

        // Convert trades to EUR using embedded fx rate from IB Flex query.
        for trade in &mut flex.trades {
            if trade.currency != "EUR" {
                let rate = trade.fx_rate_to_base.ok_or_else(|| {
                    anyhow::anyhow!(
                        "Missing fxRateToBase for trade on {} in {}",
                        trade.date,
                        trade.currency
                    )
                })?;
                trade.price *= rate;
                trade.commission *= rate;
                trade.currency = "EUR".to_string();
            }
        }

        // NOTE: Dividends and Taxes are NOT converted to EUR here!
        // Table 8.8 expects them to be reported in their original currency.
        // The EmtaDividendsFormatter will handle the EUR conversion for the Net Sum column.

        all_trades.append(&mut flex.trades);
        all_dividends.append(&mut flex.dividends);
        all_taxes.append(&mut flex.taxes);
        all_symbols.append(&mut flex.symbols);
    }

    // Check for missing ISINs
    for symbol in &all_symbols {
        if symbol.isin.is_none() || symbol.isin.as_deref() == Some("") {
            eprintln!(
                "WARNING: Missing ISIN for symbol: {} (conid: {})",
                symbol.name, symbol.conid
            );
        }
    }

    let (mut tax_records, final_balances) =
        TaxReportEngine::generate_tax_records(&all_trades, &all_symbols);

    println!("\n##########################################");
    println!("# TABEL 8.2 - Väärtpaberite võõrandamine #");
    println!("##########################################");

    tax_records.sort_by_key(|r| r.date);
    let table = EmtaFormatter::format(&tax_records);
    println!("{}", table);

    println!("\n################");
    println!("# FINAL BALANCE #");
    println!("################");
    let mut final_balances = final_balances;
    final_balances.sort_by(|a, b| a.0.cmp(&b.0));
    let mut balance_table = Table::new();
    balance_table
        .load_preset(UTF8_FULL)
        .apply_modifier(UTF8_ROUND_CORNERS)
        .set_header(vec!["Symbol", "Description", "Quantity", "Cost (EUR)"]);
    for (name, description, qty, cost) in final_balances {
        balance_table.add_row(vec![
            Cell::new(&name),
            Cell::new(&description),
            Cell::new(format!("{:.4}", qty)),
            Cell::new(format!("{:.2}", cost)),
        ]);
    }
    println!("{balance_table}");

    // Generate Dividends Tax Report
    // NOTE: `all_taxes` is not defined in the provided context. This will cause a compilation error.
    // Assuming `all_taxes` should be derived or is a placeholder for another variable.
    let dividend_records = generate_dividend_tax_records(&all_dividends, &all_taxes, &all_symbols);
    if !dividend_records.is_empty() {
        println!("\n##############################");
        println!("# TABEL 8.8 - Saadud dividendid #");
        println!("##############################");
        let div_table = EmtaDividendsFormatter::format(&dividend_records);
        println!("{div_table}");
    }

    Ok(())
}
