# IB Estonia (Rust Edition)

This is a modern, fast Rust rewrite of the original Ruby `ib_estonia` converter. It takes trade, corporate action, and dividend data from Interactive Brokers Flex Queries and creates a tax report designed for submission to the Estonian Tax and Customs Board (EMTA).

It currently supports **Stocks**, **Options**, **Treasury Bills/Bonds**, and **Dividends**.

## Requirements

* [Rust](https://rustup.rs/) (edition 2021)
* Cargo (`rustc` and `cargo` installed via rustup is all you need)

## Usage

### 1. Download Trades & Dividends data

1. Open Interactive Brokers Account Management.
2. Go to **Performance & Reports** -> **Flex Queries**.
3. Create a new Activity Flex Query:
   1. **Query Name:** ib-estonia-tax
   2. **Trades:** Select this section, and include all fields from "Executions".
   3. **Cash Transactions:** Select this section, and include all fields from "Dividends", "Withholding Tax", and "Detail".
   4. **Financial Instrument Information:** Select this section, and include all fields.
   5. **Corporate Actions:** Select this section, and include all fields. *(Critical for T-bill/bond maturities)*.
4. Set the delivery format to **XML**.
5. Save changes.
6. Run the `ib-estonia-tax` query for the entire year you wish to report on.
7. Download the export.

**Important:** The FIFO calculation requires your _entire trading history_ to accurately match opening buys with closing sells. You must generate XML files for **every year since your account inception**.

### 2. Create the Report

Pass all of the exported XML files (in chronological order) to the Cargo runner. For example, if you have data from 2020 through 2025:

```shell
cargo run -- data/2020.xml data/2021.xml data/2022.xml data/2023.xml data/2024.xml data/2025.xml
```

The output will automatically format three separate tables directly in your terminal:
- **Tabel 8.1 / 8.8 (Dividends Received)**: Summarizes all dividends and withholding tax.
- **Tabel 8.2 (Securities Alienation)**: Summarizes all closed positions (sales and maturities).
- **Final Balance**: A summary of all open positions currently held in your portfolio after all transactions have been processed.

## Major Changes & Improvements from Ruby Version

- **No External ISIN Provider Needed**: The Rust implementation relies entirely on the ISINs provided natively in the `<SecurityInfo>` and `<CorporateAction>` blocks of the Flex Query XML. The old IB TWS API requirement has been entirely removed.
- **Embedded Exchange Rates**: EUR conversions use the exact exchange rate at the time of the transaction, courtesy of the `fxRateToBase` field in the Flex Query XML. The ECB historical exchange rate scraper has been removed.
- **Support for Treasury Bills**: Correctly synthesizes sell transactions and face-value pricing for Bill/Bond maturity events (Type `TM`).
- **Performance**: Executing 10 years of trading history completes in milliseconds.

## Known Limitations

- **Direction Changes**: Long positions that flip directly to short positions (or vice versa) in a single trade are not split correctly. Closing a position entirely and opening a new one works correctly.
- **Corporate Actions**: Specifically, Stock splits, acquisitions for cash, and acquisitions for shares are currently unsupported and will likely require manual correction or future feature additions.
- **Options Assignment/Exercise**: Option premiums are not currently bundled into the acquired/sold stock price upon assignment or exercise. They are treated as separate standalone P&L events.
- **Dividend Dates**: We use the dividend report date for both the "report date" and "tax withheld date". In practice, these rarely deviate significantly enough to impact yearly EMTA filings.
