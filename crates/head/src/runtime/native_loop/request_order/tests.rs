// SPDX-License-Identifier: GPL-2.0-only
use super::{LONGEST_DELAY, RequestOrder};

#[test]
fn requests_wait_until_the_input_had_its_effect() {
    let mut order = RequestOrder::default();
    let input = [false, false, true, true, false, false, false];
    let admitted = input.map(|has_input| order.admits(has_input));
    assert_eq!(admitted, [false, true, false, false, false, true, true]);
    assert!(!order.delays());
}

#[test]
fn endless_input_does_not_hold_the_requests() {
    let mut order = RequestOrder::default();
    for _ in 0..2 {
        let held = (0..LONGEST_DELAY).all(|_| !order.admits(true));
        assert!(held && order.delays());
        assert!(order.admits(true));
    }
}
