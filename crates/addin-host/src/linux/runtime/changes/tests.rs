// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn entry(id: &str, activated: bool) -> AddInInfo {
    AddInInfo {
        id: id.into(),
        activated,
        ..Default::default()
    }
}

/// "+cam" for a start of the add-in "cam" and "-cam" for a stop.
fn told(before: &[(&str, bool)], after: &[(&str, bool)]) -> Vec<String> {
    let catalog = |entries: &[(&str, bool)]| -> Vec<AddInInfo> {
        entries.iter().map(|(id, live)| entry(id, *live)).collect()
    };
    let events = changes(&catalog(before), &catalog(after));
    assert!(events.iter().all(|it| it.type_ == "addins.changed"));
    let sign = |it: &AddInsChangedEvent| if it.activated { '+' } else { '-' };
    events
        .iter()
        .map(|it| format!("{}{}", sign(it), it.id))
        .collect()
}

#[test]
fn a_start_and_a_stop_each_have_one_event() {
    let [idle, live] = [("cam", false), ("cam", true)];
    assert_eq!(told(&[], &[live]), ["+cam"]);
    assert_eq!(told(&[idle], &[live]), ["+cam"]);
    assert_eq!(told(&[live], &[idle]), ["-cam"]);
    assert_eq!(told(&[live], &[]), ["-cam"]);
}

#[test]
fn a_load_and_a_failed_activation_have_no_event() {
    let idle = ("cam", false);
    assert!(told(&[], &[idle]).is_empty());
    assert!(told(&[idle], &[idle]).is_empty());
    assert!(told(&[("fea", true)], &[("fea", true)]).is_empty());
}
