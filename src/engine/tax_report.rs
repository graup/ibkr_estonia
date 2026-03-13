use crate::engine::symbol_balance::SymbolBalance;
use crate::models::{Dividend, DividendTaxRecord, SymbolInfo, TaxRecord, Trade, WithholdingTax};
use rust_decimal::Decimal;
use std::collections::HashMap;

pub struct TaxReportEngine;

impl TaxReportEngine {
    pub fn generate_tax_records(
        trades: &[Trade],
        symbols: &[SymbolInfo],
    ) -> (Vec<TaxRecord>, Vec<(String, String, Decimal, Decimal)>) {
        let mut records = Vec::new();
        let mut trades_by_symbol: HashMap<String, Vec<Trade>> = HashMap::new();

        for trade in trades {
            trades_by_symbol
                .entry(trade.conid.clone())
                .or_default()
                .push(trade.clone());
        }

        let mut symbol_map: HashMap<String, SymbolInfo> = HashMap::new();
        for sym in symbols {
            symbol_map.insert(sym.conid.clone(), sym.clone());
        }

        let mut final_balances = Vec::new();

        for (conid, mut symbol_trades) in trades_by_symbol {
            symbol_trades.sort_by(|a, b| {
                match (a.date.cmp(&b.date), &a.trade_time, &b.trade_time) {
                    (std::cmp::Ordering::Equal, Some(t1), Some(t2)) => t1.cmp(t2),
                    (cmp, _, _) => cmp,
                }
            });

            let mut balance = SymbolBalance::new();
            let (symbol_name, symbol_description, isin) = symbol_map
                .get(&conid)
                .map(|info| {
                    (
                        info.name.clone(),
                        info.description.clone(),
                        info.isin.clone(),
                    )
                })
                .unwrap_or_else(|| (String::from("Unknown"), String::new(), None));

            for trade in symbol_trades {
                if balance.should_close(&trade) {
                    let (open_amount, open_commission) = balance.close(trade.quantity);

                    records.push(TaxRecord {
                        asset_category: trade.asset_category,
                        trade_type: trade.trade_type,
                        symbol_name: symbol_name.clone(),
                        symbol_description: symbol_description.clone(),
                        isin: isin.clone(),
                        date: trade.date,
                        currency: trade.currency,
                        quantity: trade.quantity,
                        close_commission: trade.commission,
                        close_price: trade.price * Decimal::from(trade.multiplier),
                        open_amount,
                        open_commission,
                    });
                } else {
                    balance.push(trade);
                }
            }

            let (rem_amount, rem_comm) = balance.remainder();
            if rem_amount > rust_decimal::Decimal::ZERO {
                final_balances.push((symbol_name, symbol_description, rem_amount, rem_comm));
            }
        }

        (records, final_balances)
    }
}

pub fn generate_dividend_tax_records(
    dividends: &[Dividend],
    taxes: &[WithholdingTax],
    symbols: &[SymbolInfo],
) -> Vec<DividendTaxRecord> {
    let mut symbols_by_conid = HashMap::new();
    for symbol in symbols {
        symbols_by_conid.insert(symbol.conid.clone(), symbol.clone());
    }

    // Key: (date, conid)
    let mut records_by_id: HashMap<(chrono::NaiveDate, String), DividendTaxRecord> = HashMap::new();

    for div in dividends {
        let key = (div.date, div.conid.clone());
        let symbol = symbols_by_conid
            .get(&div.conid)
            .cloned()
            .unwrap_or_else(|| SymbolInfo {
                name: "UNKNOWN".to_string(),
                description: "".to_string(),
                conid: div.conid.clone(),
                isin: None,
            });

        let entry = records_by_id.entry(key).or_insert(DividendTaxRecord {
            date: div.date,
            currency: div.currency.clone(),
            symbol_name: format!("{}: {}", symbol.name, symbol.description),
            isin: symbol.isin,
            gross_amount: Decimal::ZERO,
            tax: Decimal::ZERO,
            fx_rate_to_base: div.fx_rate_to_base,
        });
        entry.gross_amount += div.gross_amount;
    }

    for tax in taxes {
        let key = (tax.date, tax.conid.clone());
        if let Some(entry) = records_by_id.get_mut(&key) {
            // IB Flex queries usually report tax as a negative amount in CashTransactions
            entry.tax += tax.amount.abs();
        } else {
            eprintln!(
                "WARNING: Found holding tax without matching dividend on {} for conid {}",
                tax.date, tax.conid
            );
        }
    }

    let mut records: Vec<_> = records_by_id.into_values().collect();
    records.sort_by_key(|r| r.date);
    records
}
