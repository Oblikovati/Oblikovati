// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn picks(left_out: usize) -> SetPicks {
    SetPicks {
        items: vec!["body/0".into()],
        left_out: (1..=left_out)
            .map(|it| format!("Srf{it} (hidden)"))
            .collect(),
    }
}

#[test]
fn a_note_names_some_bodies_and_counts_the_others() {
    assert_eq!(picks(0).note("hood"), None);
    let note = |count| picks(count).note("hood").unwrap();
    assert_eq!(
        note(1),
        "Selection set \"hood\": 1 picked, 1 not picked: Srf1 (hidden)"
    );
    assert!(note(3).ends_with("Srf3 (hidden)"), "{}", note(3));
    assert!(note(5).ends_with("Srf3 (hidden) and 2 more"), "{}", note(5));
}
