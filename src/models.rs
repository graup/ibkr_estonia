use chrono::{NaiveDate, NaiveDateTime};
use rust_decimal::Decimal;

#[derive(Debug, Clone, PartialEq, Eq, Copy)]
pub enum TradeType {
    Buy,
    Sell,
}

impl TradeType {
    pub fn from_shortcode(s: &str) -> Option<Self> {
        match s {
            "BUY" | "Buy" => Some(Self::Buy),
            "SELL" | "Sell" => Some(Self::Sell),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Copy)]
pub enum AssetCategory {
    Stock,
    Option,
    Bill,
}

impl AssetCategory {
    pub fn from_shortcode(s: &str) -> Option<Self> {
        match s {
            "STK" => Some(Self::Stock),
            "OPT" => Some(Self::Option),
            "BILL" => Some(Self::Bill),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymbolInfo {
    pub name: String,
    pub description: String,
    pub conid: String,
    pub isin: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Trade {
    pub date: NaiveDate,
    pub trade_type: TradeType,
    pub quantity: Decimal,
    pub price: Decimal,
    pub commission: Decimal,
    pub currency: String,
    pub conid: String,
    pub asset_category: AssetCategory,
    pub strike: Option<Decimal>,
    pub multiplier: u32,
    pub trade_time: Option<NaiveDateTime>,
    pub fx_rate_to_base: Option<Decimal>,
}

#[derive(Debug, Clone)]
pub struct Dividend {
    pub date: NaiveDate,
    pub gross_amount: Decimal,
    pub currency: String,
    pub conid: String,
    pub datetime_identifier: Option<NaiveDateTime>,
    pub fx_rate_to_base: Option<Decimal>,
}

#[derive(Debug, Clone)]
pub struct WithholdingTax {
    pub date: NaiveDate,
    pub amount: Decimal,
    pub currency: String,
    pub conid: String,
    pub datetime_identifier: Option<NaiveDateTime>,
    pub fx_rate_to_base: Option<Decimal>,
}

#[derive(Debug, Clone)]
pub struct TaxRecord {
    pub asset_category: AssetCategory,
    pub trade_type: TradeType,
    pub symbol_name: String,
    pub symbol_description: String,
    pub isin: Option<String>,
    pub date: NaiveDate,
    pub currency: String,
    pub quantity: Decimal,
    pub close_commission: Decimal,
    pub close_price: Decimal,
    pub open_amount: Decimal,
    pub open_commission: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DividendTaxRecord {
    pub date: NaiveDate,
    pub currency: String,
    pub symbol_name: String,
    pub isin: Option<String>,
    pub gross_amount: Decimal,
    pub tax: Decimal,
    pub fx_rate_to_base: Option<Decimal>,
}
