//! The local test bridge is synchronous, while a recorded purchase is an input
//! for a future simulation tick. Observe the matching decision without adding a
//! test field to the wire protocol, replay or simulation state.
#![forbid(unsafe_code)]

use crate::{json::jsoncpp::Value, timeline::orders::Order};
use std::cell::RefCell;

#[derive(Default)]
enum Receipt {
    #[default]
    Idle,
    Waiting(Order),
    Resolved(bool),
}

thread_local! {
    // Bridge requests are serialized on the same main thread as order application.
    static RECEIPT: RefCell<Receipt> = const { RefCell::new(Receipt::Idle) };
}

pub(crate) fn resolve(order: &Order, accepted: bool) {
    RECEIPT.with_borrow_mut(|state| {
        if matches!(state, Receipt::Waiting(expected) if expected == order) {
            *state = Receipt::Resolved(accepted);
        }
    });
}

pub(super) fn report(output: &mut Value) {
    RECEIPT.with_borrow_mut(|state| {
        if let Some(submitted) = output.field(b"submitted").boolean_value() {
            *state = Receipt::Idle;
            if submitted
                && crate::timeline::current_tick().is_some()
                && let Some(order) = crate::timeline::orders::last_queued()
            {
                *state = Receipt::Waiting(order);
            }
        }
        match state {
            Receipt::Idle => {}
            Receipt::Waiting(_) => *output.member(b"awaiting_order") = Value::boolean(true),
            Receipt::Resolved(accepted) => {
                *output.member(b"order_accepted") = Value::boolean(*accepted);
                *state = Receipt::Idle;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn staged_drop_reports_only_its_own_decision_once() {
        let drop = Order::new(255, 256, 3, "drop", "1:421").unwrap();
        let (_, decoded) = Order::decode(&drop.encode(0).unwrap()).unwrap();
        RECEIPT.set(Receipt::Waiting(drop));
        resolve(&Order::new(255, 256, 3, "drop", "1:420").unwrap(), true);
        let mut pending = Value::object();
        report(&mut pending);
        assert!(pending.field_bool(b"awaiting_order"));
        resolve(&decoded, false);
        resolve(&decoded, true);
        let mut response = Value::object();
        report(&mut response);
        assert_eq!(
            response.field(b"order_accepted").boolean_value(),
            Some(false)
        );
        let mut next = Value::object();
        report(&mut next);
        assert_eq!(next.size(), 0);
    }
}
