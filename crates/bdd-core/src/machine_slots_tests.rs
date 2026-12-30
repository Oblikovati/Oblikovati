// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the limit for the live scenarios of this machine.

use crate::machine_slots::{acquire, free_slot, parse_count};
use std::time::Duration;

#[test]
fn a_slot_is_free_again_only_after_its_owner_lets_it_go() {
    let folder = tempfile::tempdir().unwrap();
    let first = acquire(folder.path(), 2, || ()).unwrap();
    let _second = acquire(folder.path(), 2, || ()).unwrap();
    assert!(free_slot(folder.path(), 2).unwrap().is_none());
    drop(first);
    assert!(free_slot(folder.path(), 2).unwrap().is_some());
}

#[test]
fn a_request_closes_its_application_and_waits_until_a_slot_is_free() {
    let folder = tempfile::tempdir().unwrap();
    let held = acquire(folder.path(), 1, || panic!("a free slot needs no wait")).unwrap();
    let path = folder.path().to_path_buf();
    let (closed, is_closed) = std::sync::mpsc::channel();
    let close = move || closed.send(()).unwrap();
    let waiter = std::thread::spawn(move || acquire(&path, 1, close).map(drop));
    is_closed.recv_timeout(Duration::from_secs(10)).unwrap();
    assert!(!waiter.is_finished());
    drop(held);
    waiter.join().unwrap().unwrap();
}

#[test]
fn the_number_of_slots_must_be_above_zero() {
    assert_eq!(parse_count("16"), Ok(16));
    for wrong in ["", "0", "many"] {
        assert!(
            parse_count(wrong)
                .unwrap_err()
                .contains(&format!("{wrong:?}"))
        );
    }
}
