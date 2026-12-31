//! Only the checkpoint byte map is flat. A NUL cannot occur in a mod ID,
//! so the engine can store a second private publication per mod without
//! reserving any field in script JSON or changing replay framing.
// SPDX-License-Identifier: Apache-2.0
use super::*;
use crate::economy::Wallet;

pub(super) const PREFIX: &str = "\0wallets:";
pub(super) fn key(id: &str) -> String {
    format!("{PREFIX}{id}")
}

pub(crate) fn valid_key(name: &[u8]) -> bool {
    (1..=64).contains(&name.len())
        && name
            .iter()
            .all(|c| c.is_ascii_alphanumeric() || b"-_.:".contains(c))
}

pub(super) fn valid_book(book: &Value) -> bool {
    book.is_object()
        && book.entries().all(|(currency, accounts)| {
            valid_key(currency)
                && accounts.is_object()
                && accounts.entries().all(|(name, row)| {
                    valid_key(name)
                        && Wallet::decode(row)
                            .is_some_and(|w| w.pooled <= crate::economy::MAX_XP - w.held)
                })
        })
}

pub(crate) enum Action {
    Credit(f64, bool),
    Spend(f64),
    Lose(f64, bool),
    Commit,
    Discard,
}

impl Action {
    fn apply(self, w: &mut Wallet) -> bool {
        match self {
            Self::Credit(amount, pending) => return w.credit(amount, !pending),
            Self::Spend(cost) => return w.spend(cost),
            Self::Lose(amount, held) if Wallet::valid(amount) => w.lose(amount, held),
            Self::Commit => w.commit(),
            Self::Discard => w.discard(),
            _ => return false,
        }
        true
    }
}

impl Registry {
    fn account(&self, [id, currency, name]: [&[u8]; 3]) -> Option<(&Provider, Value, Wallet)> {
        let p = self.find(id).filter(|p| p.script)?;
        if !valid_key(currency) || !valid_key(name) {
            return None;
        }
        let book = parse(scripts().get(&key(&p.id)))?;
        let w = match book.field(currency).lookup(name) {
            Some(row) => Wallet::decode(row)?,
            None => Wallet::default(),
        };
        Some((p, book, w))
    }

    pub(crate) fn balance(&self, account: [&[u8]; 3], pending: bool) -> f64 {
        self.account(account)
            .map_or(-1., |(_, _, w)| if pending { w.pooled } else { w.held })
    }

    pub(in crate::online::session_mods) fn transact(
        &self,
        account: [&[u8]; 3],
        action: Action,
        hosting: bool,
        local: bool,
        engine: &mut impl Engine,
    ) -> bool {
        if !hosting && !local {
            return false;
        }
        let Some((p, mut book, mut w)) = self.account(account) else {
            return false;
        };
        let old = w;
        if !action.apply(&mut w) {
            return false;
        }
        if w == old {
            return true;
        }
        *book.member(account[1]).member(account[2]) = w.encode();
        let change = scripts().write(&key(&p.id), writer::encode(&book, false));
        if change == Change::Published && hosting {
            p.publish(engine);
        }
        change != Change::Rejected
    }
}
