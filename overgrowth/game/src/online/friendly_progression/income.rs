//! One independent route per currency and source. Both shared accounts
//! and per-player accounts accept their own share of the same sale.
use super::*;

pub(super) struct Income {
    pub xp: bool,
    pub coins: bool,
    wallets: Vec<(Vec<u8>, Vec<u8>)>,
}
impl Income {
    pub unsafe fn for_source(source: &str) -> Self {
        unsafe {
            let key = format!("progression_gain_{source}");
            Self {
                xp: levels::enabled() && levels::setting(key.as_bytes()),
                coins: friendly_progression_anonymous_namespace_paid_shop()
                    && levels::setting(format!("{key}_coins").as_bytes()),
                wallets: crate::internal::modloading::income_wallets(source),
            }
        }
    }

    pub fn active(&self) -> bool {
        self.xp || self.coins || !self.wallets.is_empty()
    }

    pub fn units(&self) -> &'static [u8] {
        match (self.coins, self.xp, self.wallets.is_empty()) {
            (_, _, false) => b" reward",
            (true, true, true) => b" coins + XP",
            (true, false, true) => b" coins",
            _ => b" XP",
        }
    }

    pub unsafe fn extra(&self, player: u32, amount: f64) {
        for (id, currency) in &self.wallets {
            unsafe {
                crate::online::session_mods::credit_income(id, currency, player, amount);
            }
        }
    }

    pub unsafe fn sale(&self, recipients: &[u32], mut amount: f64) {
        for (i, &id) in recipients.iter().enumerate() {
            if amount <= 0. {
                break;
            }
            let part = amount.min((amount / (recipients.len() - i) as f64).ceil());
            unsafe {
                let seat = friendly_progression_anonymous_namespace_seat(id);
                if !participating(seat) {
                    continue;
                }
                if self.coins {
                    wallet_earn(
                        friendly_progression_anonymous_namespace_balance(seat),
                        part,
                        true,
                    );
                }
                if self.xp {
                    levels::credit(seat, part);
                }
                self.extra(id, part);
            }
            amount -= part;
        }
        ffi::DIRTY.set(true);
    }
}
