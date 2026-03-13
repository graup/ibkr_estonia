use crate::models::*;
use chrono::{NaiveDate, NaiveDateTime};
use quick_xml::events::Event;
use quick_xml::Reader;
use rust_decimal::Decimal;
use std::fs::File;
use std::io::BufReader;
use std::str::FromStr;

#[derive(Debug, Default)]
pub struct FlexQuery {
    pub trades: Vec<Trade>,
    pub dividends: Vec<Dividend>,
    pub taxes: Vec<WithholdingTax>,
    pub symbols: Vec<SymbolInfo>,
}

pub fn parse_flex_query(path: &str) -> anyhow::Result<FlexQuery> {
    let file = File::open(path)?;
    let mut reader = Reader::from_reader(BufReader::new(file));
    let mut buf = Vec::new();

    let mut flex = FlexQuery::default();

    loop {
        match reader.read_event_into(&mut buf)? {
            Event::Eof => break,
            Event::Empty(e) | Event::Start(e) => {
                match e.name().as_ref() {
                    b"Trade" => {
                        // Extract attributes
                        let mut asset_category = None;
                        let mut buy_sell = None;
                        let mut quantity = Decimal::ZERO;
                        let mut trade_price = Decimal::ZERO;
                        let mut ib_commission = Decimal::ZERO;
                        let mut currency = String::new();
                        let mut conid = String::new();
                        let mut settle_date = None;
                        let mut option_strike = None;
                        let mut multiplier = 1;
                        let mut fx_rate_to_base = None;

                        for attr in e.attributes() {
                            let attr = attr?;
                            let key = attr.key.as_ref();
                            let value_slice = attr.value;
                            let value = String::from_utf8_lossy(&value_slice);

                            match key {
                                b"assetCategory" => {
                                    asset_category = AssetCategory::from_shortcode(&value);
                                }
                                b"buySell" => {
                                    buy_sell = TradeType::from_shortcode(&value);
                                }
                                b"quantity" => {
                                    quantity =
                                        Decimal::from_str(&value).unwrap_or(Decimal::ZERO).abs()
                                }
                                b"tradePrice" => {
                                    trade_price = Decimal::from_str(&value).unwrap_or(Decimal::ZERO)
                                }
                                b"ibCommission" => {
                                    ib_commission =
                                        Decimal::from_str(&value).unwrap_or(Decimal::ZERO).abs()
                                }
                                b"currency" => currency = value.to_string(),
                                b"conid" => conid = value.to_string(),
                                b"settleDateTarget" => {
                                    if !value.is_empty() {
                                        settle_date =
                                            NaiveDate::parse_from_str(&value, "%Y%m%d").ok();
                                    }
                                }
                                b"strike" => option_strike = Decimal::from_str(&value).ok(),
                                b"multiplier" => multiplier = u32::from_str(&value).unwrap_or(1),
                                b"fxRateToBase" => fx_rate_to_base = Decimal::from_str(&value).ok(),
                                _ => {}
                            }
                        }

                        if let (Some(cat), Some(bs), Some(date)) =
                            (asset_category, buy_sell, settle_date)
                        {
                            // Bond/bill prices in IB are quoted as percentage of face value
                            // (e.g. 98.09 means $0.9809 per $1 face value). Normalise to per-unit.
                            let normalised_price = match cat {
                                AssetCategory::Bill => trade_price / Decimal::ONE_HUNDRED,
                                _ => trade_price,
                            };
                            flex.trades.push(Trade {
                                date,
                                trade_type: bs,
                                quantity,
                                price: normalised_price,
                                commission: ib_commission,
                                currency,
                                conid,
                                asset_category: cat,
                                strike: option_strike,
                                multiplier,
                                trade_time: None,
                                fx_rate_to_base,
                            });
                        }
                    }
                    b"CashTransaction" => {
                        let mut tx_type = String::new();
                        let mut amount = Decimal::ZERO;
                        let mut currency = String::new();
                        let mut conid = String::new();
                        let mut report_date = None;
                        let mut date_time = None;
                        let mut fx_rate_to_base = None;

                        for attr in e.attributes() {
                            let attr = attr?;
                            let key = attr.key.as_ref();
                            let value = String::from_utf8_lossy(&attr.value);

                            match key {
                                b"type" => tx_type = value.to_string(),
                                b"amount" => {
                                    amount = Decimal::from_str(&value).unwrap_or(Decimal::ZERO)
                                }
                                b"currency" => currency = value.to_string(),
                                b"conid" => conid = value.to_string(),
                                b"reportDate" => {
                                    if !value.is_empty() {
                                        report_date =
                                            NaiveDate::parse_from_str(&value, "%Y%m%d").ok();
                                    }
                                }
                                b"dateTime" => {
                                    if !value.is_empty() {
                                        // Typical IB format: YYYYMMDD;HHMMSS
                                        date_time =
                                            NaiveDateTime::parse_from_str(&value, "%Y%m%d;%H%M%S")
                                                .ok();
                                    }
                                }
                                b"fxRateToBase" => fx_rate_to_base = Decimal::from_str(&value).ok(),
                                _ => {}
                            }
                        }

                        if let Some(date) = report_date {
                            if tx_type == "Dividends" && !conid.is_empty() {
                                flex.dividends.push(Dividend {
                                    date,
                                    gross_amount: amount,
                                    currency,
                                    conid,
                                    datetime_identifier: date_time,
                                    fx_rate_to_base,
                                });
                            } else if tx_type == "Withholding Tax" && !conid.is_empty() {
                                flex.taxes.push(WithholdingTax {
                                    date,
                                    amount: amount,
                                    currency,
                                    conid,
                                    datetime_identifier: date_time,
                                    fx_rate_to_base,
                                });
                            }
                        }
                    }
                    b"CorporateAction" => {
                        let mut ca_type = String::new();
                        let mut asset_category = None;
                        let mut quantity = Decimal::ZERO;
                        let mut proceeds = Decimal::ZERO;
                        let mut currency = String::new();
                        let mut conid = String::new();
                        let mut report_date = None;
                        let mut fx_rate_to_base = None;

                        for attr in e.attributes() {
                            let attr = attr?;
                            let key = attr.key.as_ref();
                            let value = String::from_utf8_lossy(&attr.value);

                            match key {
                                b"type" => ca_type = value.to_string(),
                                b"assetCategory" => {
                                    asset_category = AssetCategory::from_shortcode(&value)
                                }
                                b"quantity" => {
                                    quantity =
                                        Decimal::from_str(&value).unwrap_or(Decimal::ZERO).abs()
                                }
                                b"proceeds" => {
                                    proceeds = Decimal::from_str(&value).unwrap_or(Decimal::ZERO)
                                }
                                b"currency" => currency = value.to_string(),
                                b"conid" => conid = value.to_string(),
                                b"reportDate" => {
                                    if !value.is_empty() {
                                        report_date =
                                            NaiveDate::parse_from_str(&value, "%Y%m%d").ok();
                                    }
                                }
                                b"fxRateToBase" => fx_rate_to_base = Decimal::from_str(&value).ok(),
                                _ => {}
                            }
                        }

                        // TM = T-bill / bond maturity: treat as a Sell at face value
                        if ca_type == "TM" {
                            if let (Some(cat), Some(date)) = (asset_category, report_date) {
                                let price = if quantity > Decimal::ZERO {
                                    proceeds / quantity
                                } else {
                                    Decimal::ZERO
                                };
                                flex.trades.push(Trade {
                                    date,
                                    trade_type: TradeType::Sell,
                                    quantity,
                                    price,
                                    commission: Decimal::ZERO,
                                    currency,
                                    conid,
                                    asset_category: cat,
                                    strike: None,
                                    multiplier: 1,
                                    trade_time: None,
                                    fx_rate_to_base,
                                });
                            }
                        }
                    }
                    b"SecurityInfo" => {
                        let mut symbol = String::new();
                        let mut description = String::new();
                        let mut conid = String::new();
                        let mut isin: Option<String> = None;

                        for attr in e.attributes() {
                            let attr = attr?;
                            let key = attr.key.as_ref();
                            let value = String::from_utf8_lossy(&attr.value);

                            match key {
                                b"symbol" => symbol = value.to_string(),
                                b"description" => description = value.to_string(),
                                b"conid" => conid = value.to_string(),
                                b"isin" => {
                                    if !value.is_empty() {
                                        isin = Some(value.to_string());
                                    }
                                }
                                _ => {}
                            }
                        }

                        if !conid.is_empty() {
                            flex.symbols.push(SymbolInfo {
                                name: symbol,
                                description,
                                conid,
                                isin,
                            });
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        buf.clear();
    }

    Ok(flex)
}
