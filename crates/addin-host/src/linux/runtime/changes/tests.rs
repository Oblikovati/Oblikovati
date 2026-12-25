// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn entry(id: &str, activated: bool) -> AddInInfo {
    AddInInfo {
        id: id.into(),
        activated,
        ..Default::default()
    }
}

fn told(before: &[(&str, bool)], after: &[(&str, bool)]) -> Vec<(String, bool)> {
    let catalog = |entries: &[(&str, bool)]| -> Vec<AddInInfo> {
        entries.iter().map(|(id, live)| entry(id, *live)).collect()
    };
    let events = changes(&catalog(before), &catalog(after));
    assert!(events.iter().all(|it| it.type_ == "addins.changed"));
    let pair = |it: AddInsChangedEvent| (it.id, it.activated);
    events.into_iter().map(pair).collect()
}

#[test]
fn a_start_and_a_stop_each_have_one_event() {
    let [idle, live] = [("cam", false), ("cam", true)];
    let [stopped, started] = [idle, live].map(|(id, on)| (id.to_owned(), on));
    assert_eq!(told(&[], &[live]), [started.clone()]);
    assert_eq!(told(&[idle], &[live]), [started]);
    assert_eq!(told(&[live], &[idle]), [stopped.clone()]);
    assert_eq!(told(&[live], &[]), [stopped]);
}

#[test]
fn a_load_and_a_failed_activation_have_no_event() {
    let idle = ("cam", false);
    assert_eq!(told(&[], &[idle]), []);
    assert_eq!(told(&[idle], &[idle]), []);
    assert_eq!(told(&[("fea", true)], &[("fea", true)]), []);
}
