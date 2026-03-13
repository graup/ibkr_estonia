use crate::models::Trade;
use rust_decimal::Decimal;

#[derive(Debug, Default)]
pub struct SymbolBalance {
    pub open_trades: Vec<Trade>,
}

impl SymbolBalance {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn should_close(&self, trade: &Trade) -> bool {
        if let Some(first) = self.open_trades.first() {
            first.trade_type != trade.trade_type
        } else {
            false
        }
    }

    pub fn close(&mut self, mut quantity_to_close: Decimal) -> (Decimal, Decimal) {
        let mut total_open_amount = Decimal::ZERO;
        let mut total_open_commission = Decimal::ZERO;

        while quantity_to_close > Decimal::ZERO && !self.open_trades.is_empty() {
            let mut first_trade = self.open_trades.remove(0);

            if first_trade.quantity <= quantity_to_close {
                total_open_amount += first_trade.quantity
                    * first_trade.price
                    * Decimal::from(first_trade.multiplier);
                total_open_commission += first_trade.commission;
                quantity_to_close -= first_trade.quantity;
            } else {
                let ratio = quantity_to_close / first_trade.quantity;
                let partially_closed_commission = first_trade.commission * ratio;

                total_open_amount +=
                    quantity_to_close * first_trade.price * Decimal::from(first_trade.multiplier);
                total_open_commission += partially_closed_commission;

                first_trade.quantity -= quantity_to_close;
                first_trade.commission -= partially_closed_commission;

                self.open_trades.insert(0, first_trade);
                quantity_to_close = Decimal::ZERO;
            }
        }

        (total_open_amount, total_open_commission)
    }

    pub fn push(&mut self, trade: Trade) {
        self.open_trades.push(trade);
    }

    pub fn remainder(&self) -> (Decimal, Decimal) {
        let open_amount: Decimal = self
            .open_trades
            .iter()
            .map(|t| t.quantity * t.price * Decimal::from(t.multiplier))
            .sum();
        let open_commission: Decimal = self.open_trades.iter().map(|t| t.commission).sum();
        (open_amount, open_commission)
    }
}
