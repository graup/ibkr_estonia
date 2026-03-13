#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use ib_estonia::engine::symbol_balance::SymbolBalance;
    use ib_estonia::engine::tax_report::TaxReportEngine;
    use ib_estonia::models::{AssetCategory, SymbolInfo, Trade, TradeType};
    use rust_decimal::Decimal;

    #[test]
    fn test_fifo_matching() {
        let mut balance = SymbolBalance::new();

        let buy1 = Trade {
            date: NaiveDate::from_ymd_opt(2021, 1, 1).unwrap(),
            trade_type: TradeType::Buy,
            quantity: Decimal::from(10),
            price: Decimal::from(100),
            commission: Decimal::from(1),
            currency: "EUR".to_string(),
            conid: "123".to_string(),
            asset_category: AssetCategory::Stock,
            strike: None,
            multiplier: 1,
            trade_time: None,
            fx_rate_to_base: Some(Decimal::from(1)),
        };

        let buy2 = Trade {
            date: NaiveDate::from_ymd_opt(2021, 2, 1).unwrap(),
            trade_type: TradeType::Buy,
            quantity: Decimal::from(5),
            price: Decimal::from(120),
            commission: Decimal::from(2),
            currency: "EUR".to_string(),
            conid: "123".to_string(),
            asset_category: AssetCategory::Stock,
            strike: None,
            multiplier: 1,
            trade_time: None,
            fx_rate_to_base: Some(Decimal::from(1)),
        };

        balance.push(buy1);
        balance.push(buy2);

        // Sell 12 shares
        let sell_trade = Trade {
            date: NaiveDate::from_ymd_opt(2021, 3, 1).unwrap(),
            trade_type: TradeType::Sell,
            quantity: Decimal::from(12),
            price: Decimal::from(150),
            commission: Decimal::from(3),
            currency: "EUR".to_string(),
            conid: "123".to_string(),
            asset_category: AssetCategory::Stock,
            strike: None,
            multiplier: 1,
            trade_time: None,
            fx_rate_to_base: Some(Decimal::from(1)),
        };

        assert!(balance.should_close(&sell_trade));
        let (open_amount, open_comm) = balance.close(sell_trade.quantity);

        // the sell closes 10 shares from buy1, and 2 shares from buy2
        // open_amount = (10 * 100) + (2 * 120) = 1000 + 240 = 1240
        assert_eq!(open_amount, Decimal::from(1240));

        // open_comm = (1) + (2 * (2/5)) = 1 + 0.8 = 1.8
        assert_eq!(open_comm, Decimal::from(18) / Decimal::from(10));

        // Remainder should be 3 shares from buy2 (qty=5, closed=2)
        let (rem_amount, rem_comm) = balance.remainder();
        // rem_amount = 3 * 120 = 360
        assert_eq!(rem_amount, Decimal::from(360));
        // rem_comm = 2 * (3/5) = 1.2
        assert_eq!(rem_comm, Decimal::from(12) / Decimal::from(10));
    }

    #[test]
    fn test_tax_report_generation() {
        let buy = Trade {
            date: NaiveDate::from_ymd_opt(2021, 1, 1).unwrap(),
            trade_type: TradeType::Buy,
            quantity: Decimal::from(10),
            price: Decimal::from(100),
            commission: Decimal::from(1),
            currency: "USD".to_string(), // Let's pretend it was already converted to EUR in the engine normally, but we test the raw values
            conid: "123".to_string(),
            asset_category: AssetCategory::Stock,
            strike: None,
            multiplier: 1,
            trade_time: None,
            fx_rate_to_base: Some(Decimal::from(1)),
        };

        let sell = Trade {
            date: NaiveDate::from_ymd_opt(2021, 2, 1).unwrap(),
            trade_type: TradeType::Sell,
            quantity: Decimal::from(10),
            price: Decimal::from(150),
            commission: Decimal::from(2),
            currency: "USD".to_string(),
            conid: "123".to_string(),
            asset_category: AssetCategory::Stock,
            strike: None,
            multiplier: 1,
            trade_time: None,
            fx_rate_to_base: Some(Decimal::from(1)),
        };

        let sym = SymbolInfo {
            conid: "123".to_string(),
            name: "AAPL".to_string(),
            description: "APPLE INC".to_string(),
            isin: Some("US0378331005".to_string()),
        };

        let (records, final_balances) =
            TaxReportEngine::generate_tax_records(&vec![buy, sell], &vec![sym]);

        // Should have 1 tax record generated for the sell
        assert_eq!(records.len(), 1);
        let rec = &records[0];

        assert_eq!(rec.symbol_name, "AAPL");
        assert_eq!(rec.symbol_description, "APPLE INC");
        assert_eq!(rec.quantity, Decimal::from(10));
        assert_eq!(rec.open_amount, Decimal::from(1000));
        assert_eq!(rec.open_commission, Decimal::from(1));
        assert_eq!(rec.close_price, Decimal::from(150)); // close_price is per unit * multiplier, so 150 * 1 = 150
        assert_eq!(rec.close_commission, Decimal::from(2));

        // Position fully closed, so final balances should be empty
        assert_eq!(final_balances.len(), 0);
    }
}
