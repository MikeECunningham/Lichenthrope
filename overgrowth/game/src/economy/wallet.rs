//! A currency account has a spendable balance and rewards awaiting a commit.
//! The run owns XP accounts, and session mod publications own script accounts.
// SPDX-License-Identifier: Apache-2.0

#[derive(Default, Debug, PartialEq, Clone, Copy)]
#[repr(C)]
pub struct Wallet {
    pub held: f64,
    pub pooled: f64,
    pub commit_amount: f64,
    pub serial: u32,
}
const _: () = assert!(size_of::<Wallet>() == 32);
pub const MAXIMUM: f64 = 9_007_199_254_740_991.; // 2^53 - 1

impl Wallet {
    pub fn valid(amount: f64) -> bool {
        (0.0..=MAXIMUM).contains(&amount)
    }

    /// Reserve space for pending rewards so a commit cannot lose them.
    pub fn credit(&mut self, amount: f64, bank: bool) -> bool {
        if !Self::valid(amount) || amount > (MAXIMUM - self.held) - self.pooled {
            return false;
        }
        let dst = if bank {
            &mut self.held
        } else {
            &mut self.pooled
        };
        if amount > 0. && *dst + amount == *dst {
            return false;
        }
        *dst += amount;
        true
    }

    /// Progression also allows signed corrections and saturation.
    pub fn earn(&mut self, amount: f64, bank: bool) {
        if !amount.is_finite() {
            return;
        }
        let balance = if bank {
            &mut self.held
        } else {
            &mut self.pooled
        };
        *balance = (*balance + amount).clamp(0., MAXIMUM);
    }

    pub fn spend(&mut self, amount: f64) -> bool {
        if !Self::valid(amount)
            || amount > self.held
            || (amount > 0. && self.held - amount == self.held)
        {
            return false;
        }
        self.held -= amount;
        true
    }

    pub fn lose(&mut self, cost: f64, committed: bool) {
        if !cost.is_finite() || cost <= 0. {
            return;
        }
        let debit = self.pooled.min(cost);
        self.pooled -= debit;
        if committed {
            self.held = (self.held - (cost - debit)).max(0.);
        }
    }

    pub fn discard(&mut self) {
        self.pooled = 0.;
    }

    pub fn commit(&mut self) {
        if self.pooled <= 0. {
            return;
        }
        self.commit_amount = self.pooled;
        self.earn(self.pooled, true);
        self.discard();
        self.serial = self.serial.wrapping_add(1);
    }
}

#[cfg(any(lich_client, not(lich_reference)))]
use crate::json::jsoncpp::Value;

#[cfg(any(lich_client, not(lich_reference)))]
impl Wallet {
    pub(crate) fn encode(self) -> Value {
        let mut row = Value::object();
        *row.member(b"held") = Value::real(self.held);
        *row.member(b"pooled") = Value::real(self.pooled);
        *row.member(b"serial") = Value::unsigned(self.serial.into());
        *row.member(b"amount") = Value::real(self.commit_amount);
        row
    }

    pub(crate) fn decode(row: &Value) -> Option<Self> {
        let value = |name: &[u8]| row.field(name).number().filter(|v| Self::valid(*v));
        Some(Self {
            held: value(b"held")?,
            pooled: value(b"pooled")?,
            commit_amount: value(b"amount")?,
            serial: row.field(b"serial").uint()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credit_reserves_room_for_a_future_commit() {
        let mut w = Wallet::default();
        assert!(w.credit(7., true));
        assert!(!w.credit(-5., true));
        assert!(!w.credit(MAXIMUM, false));
        assert!(w.credit(MAXIMUM - 7., false));
        assert!(!w.credit(1., true));
        w.commit();
        assert_eq!(w.held, MAXIMUM);
        assert!(!w.spend(0.01));
        assert!(w.spend(MAXIMUM));
    }

    #[test]
    fn purchases_are_atomic_and_cannot_spend_pending_credit() {
        let mut w = Wallet::default();
        w.earn(3.25, true);
        w.earn(9.5, false);
        let before = w;
        for cost in [3.5, -1., f64::INFINITY, f64::NAN] {
            assert!(!w.spend(cost));
            assert_eq!(before, w);
        }
        w.commit();
        assert!(w.spend(12.75));
        assert_eq!(
            (w.held, w.pooled, w.commit_amount, w.serial),
            (0., 0., 9.5, 1)
        );
        assert_eq!(Wallet::decode(&w.encode()), Some(w));
    }
}
