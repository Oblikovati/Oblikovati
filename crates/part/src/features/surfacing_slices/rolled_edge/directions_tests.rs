// SPDX-License-Identifier: GPL-2.0-only
use super::{super::tube_flange::TUBE_FLANGE_SPEC, *};
use crate::features::test_args_fixture::fixture;

/// A panel shows a vector again as the choice that made it.
#[test]
fn a_shown_vector_gives_the_same_argument() {
    let mut part = fixture();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    for vector in [[0.0, 0.0, 1.0], [0.0, 1.0, 0.0], [0.5, -2.0, 1.0]] {
        let values = shown_vector(vector);
        let mut input = PanelInput::new(&part.doc, &evaluated, &TUBE_FLANGE_SPEC, &values);
        assert_eq!(vector_arg(&mut input, true), Ok(json!(vector)));
        assert_eq!(vector_arg(&mut input, false), Ok(Value::Null));
    }
}

#[test]
fn the_camera_button_is_only_for_the_view() {
    let shows = |used, vector| is_shown(REFRESH, used, &shown_vector(vector));
    assert_eq!(shows(true, [1.0, 2.0, 3.0]), Some(true));
    assert_eq!(shows(true, [1.0, 0.0, 0.0]), Some(false));
    assert_eq!(shows(false, [1.0, 2.0, 3.0]), Some(false));
    assert_eq!(is_shown("radius", true, &InitialPanelValues::new()), None);
}
