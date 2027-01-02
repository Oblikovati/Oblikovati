// SPDX-License-Identifier: GPL-2.0-only
use super::*;

const WINDOW: [f32; 2] = [640., 480.];

fn place(at: [f32; 2], size: [f32; 2]) -> ListPlace {
    ListPlace {
        at,
        ends_at_x: false,
        is_beside: false,
        size,
    }
}

#[test]
fn a_short_list_keeps_its_button_and_its_size() {
    let shown = place([100., 150.], [200., 112.]).in_window(WINDOW, 14.);
    assert_eq!(shown, ([100., 150.], [200., 112.]));
}

/// The list of Evaluate has 37 commands, and its last columns were behind the edge (#4405).
#[test]
fn a_list_wider_than_the_window_stays_in_it_with_room_for_its_scroll_bar() {
    let shown = place([500., 150.], [2200., 112.]).in_window(WINDOW, 14.);
    assert_eq!(shown, ([8., 150.], [624., 126.]));
}

#[test]
fn a_list_at_the_right_edge_moves_to_the_left() {
    let shown = place([600., 150.], [200., 112.]).in_window(WINDOW, 14.);
    assert_eq!(shown, ([432., 150.], [200., 112.]));
}

#[test]
fn a_list_beside_its_button_covers_neither_the_button_nor_the_edge() {
    let beside = ListPlace {
        is_beside: true,
        ..place([120., 440.], [900., 112.])
    };
    let shown = beside.in_window(WINDOW, 14.);
    assert_eq!(shown, ([120., 346.], [512., 126.]));
    let left = ListPlace {
        at: [520., 440.],
        ends_at_x: true,
        ..beside
    };
    assert_eq!(left.in_window(WINDOW, 14.), ([8., 346.], [512., 126.]));
}

#[test]
fn a_very_small_window_still_gives_a_size() {
    let (_, size) = place([0., 0.], [200., 112.]).in_window([10., 10.], 14.);
    assert!(size[0] >= 1. && size[1] >= 1.);
}
