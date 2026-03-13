#[cfg(test)]
mod tests {
    use ib_estonia::models::{AssetCategory, TradeType};
    use ib_estonia::parser::parse_flex_query;
    use rust_decimal::Decimal;
    use std::str::FromStr;

    #[test]
    fn test_parse_stock_sell_fixture() {
        let file_path = "tests/fixtures/stock_sell.xml";
        let flex = parse_flex_query(file_path).expect("Failed to parse stock_sell.xml");

        // stock_sell.xml has 3 trades: 2 BUYs of 30 shares, and 1 SELL of 60 shares
        assert_eq!(flex.trades.len(), 3);

        // Check the first Buy trade
        let buy = &flex.trades[0];
        assert_eq!(buy.conid, "10753244");
        assert_eq!(buy.asset_category, AssetCategory::Stock);
        assert_eq!(buy.trade_type, TradeType::Buy);
        assert_eq!(buy.quantity, Decimal::from(30));
        assert_eq!(buy.price, Decimal::from_str("34.7").unwrap());
        assert_eq!(buy.commission, Decimal::from_str("0.29325725").unwrap());
        assert_eq!(buy.currency, "USD");
        assert_eq!(
            buy.fx_rate_to_base.unwrap(),
            Decimal::from_str("0.89423").unwrap()
        );

        // Check the Sell trade (3rd trade)
        let sell = &flex.trades[2];
        assert_eq!(sell.conid, "10753244");
        assert_eq!(sell.asset_category, AssetCategory::Stock);
        assert_eq!(sell.trade_type, TradeType::Sell);
        assert_eq!(sell.quantity, Decimal::from(60));
        assert_eq!(sell.price, Decimal::from_str("37.31").unwrap());
        assert_eq!(sell.commission, Decimal::from_str("0.33110891").unwrap());
        assert_eq!(sell.currency, "USD");
        assert_eq!(
            sell.fx_rate_to_base.unwrap(),
            Decimal::from_str("0.85639").unwrap()
        );

        // Check the SymbolInfo
        assert_eq!(flex.symbols.len(), 1);
        let symbol = &flex.symbols[0];
        assert_eq!(symbol.conid, "10753244");
        assert_eq!(symbol.name, "EWZ");
        assert_eq!(symbol.description, "ISHARES MSCI BRAZIL CAPPED E");
    }

    #[test]
    fn test_parse_dividend_fixture() {
        let file_path = "tests/fixtures/dividend.xml";
        let flex = parse_flex_query(file_path).expect("Failed to parse dividend.xml");

        // dividend.xml has 1 dividend and 1 withholding tax
        assert_eq!(flex.dividends.len(), 1);
        assert_eq!(flex.taxes.len(), 1);

        let div = &flex.dividends[0];
        assert_eq!(div.conid, "10753244");
        assert_eq!(div.gross_amount, Decimal::from_str("8.31").unwrap()); // parser takes abs()
        assert_eq!(div.currency, "USD");
        assert_eq!(
            div.fx_rate_to_base.unwrap(),
            Decimal::from_str("0.89434").unwrap()
        );

        let tax = &flex.taxes[0];
        assert_eq!(tax.conid, "10753244");
        assert_eq!(tax.amount, Decimal::from_str("-1.25").unwrap()); // parser takes abs()
        assert_eq!(tax.currency, "USD");
        assert_eq!(
            tax.fx_rate_to_base.unwrap(),
            Decimal::from_str("0.89434").unwrap()
        );
    }
}
