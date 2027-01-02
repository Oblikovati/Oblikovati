// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn a_wildcard_takes_each_name_of_its_form() {
    for (pattern, name) in [
        ("door_*", "door_L"),
        ("DOOR_?", "door_r"),
        ("*", ""),
        ("*_L", "front_door_L"),
        ("d*r*L", "door_L"),
    ] {
        assert!(matches_name(pattern, name), "{pattern} {name}");
    }
    for (pattern, name) in [
        ("door_*", "window_L"),
        ("door_?", "door_"),
        ("door", "door_L"),
        ("", "door"),
    ] {
        assert!(!matches_name(pattern, name), "{pattern} {name}");
    }
}

#[test]
fn only_a_star_or_a_question_mark_makes_a_pattern() {
    assert!(has_wildcard("a*") && has_wildcard("?b"));
    assert!(!has_wildcard("Work Point1"));
}
