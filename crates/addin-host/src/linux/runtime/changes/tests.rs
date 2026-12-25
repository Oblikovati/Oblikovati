// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn entry(id: &str, activated: bool) -> AddInInfo {
    AddInInfo {
        id: id.into(),
        activated,
        ..Default::default()
    }
}

fn told(before: &[AddInInfo], after: &[AddInInfo]) -> Vec<(String, bool)> {
    let events = changes(before, after);
    assert!(events.iter().all(|it| it.type_ == "addins.changed"));
    let pair = |it: AddInsChangedEvent| (it.id, it.activated);
    events.into_iter().map(pair).collect()
}

#[test]
fn a_start_and_a_stop_each_have_one_event() {
    let (idle, live) = (entry("cam", false), entry("cam", true));
    assert_eq!(
        told(&[], std::slice::from_ref(&live)),
        [("cam".into(), true)]
    );
    assert_eq!(
        told(&[idle.clone()], &[live.clone()]),
        [("cam".into(), true)]
    );
    assert_eq!(told(&[live.clone()], &[idle]), [("cam".into(), false)]);
    assert_eq!(told(&[live], &[]), [("cam".into(), false)]);
}

#[test]
fn a_load_and_a_failed_activation_have_no_event() {
    let idle = entry("cam", false);
    assert_eq!(told(&[], std::slice::from_ref(&idle)), []);
    assert_eq!(
        told(std::slice::from_ref(&idle), std::slice::from_ref(&idle)),
        []
    );
    let live = [entry("fea", true)];
    assert_eq!(told(&live, &live), []);
}
