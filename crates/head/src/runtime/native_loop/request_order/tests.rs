// SPDX-License-Identifier: GPL-2.0-only
use super::{FrameInput, LONGEST_DELAY, RequestOrder};

const NEW: FrameInput = FrameInput {
    is_new: true,
    is_left: false,
};
const LEFT: FrameInput = FrameInput {
    is_new: false,
    is_left: true,
};
const NONE: FrameInput = FrameInput {
    is_new: false,
    is_left: false,
};

#[test]
fn requests_wait_until_the_input_had_its_effect() {
    let mut order = RequestOrder::default();
    let input = [NONE, NONE, NEW, LEFT, NONE, NONE, NONE];
    let admitted = input.map(|input| order.admits(input));
    assert_eq!(admitted, [false, true, false, false, false, true, true]);
    assert!(!order.delays());
}

#[test]
fn endless_input_does_not_hold_the_requests() {
    let mut order = RequestOrder::default();
    for _ in 0..2 {
        let held = (0..LONGEST_DELAY).all(|_| !order.admits(NEW));
        assert!(held && order.delays());
        assert!(order.admits(NEW));
    }
}

/// A client typed a long text at one time: the answer must come after its last letter.
#[test]
fn a_long_text_that_came_at_one_time_holds_the_requests_to_its_end() {
    let mut order = RequestOrder::default();
    assert!(!order.admits(NEW));
    assert!((0..200).all(|_| !order.admits(LEFT)));
    assert_eq!([order.admits(NONE), order.admits(NONE)], [false, true]);
}
