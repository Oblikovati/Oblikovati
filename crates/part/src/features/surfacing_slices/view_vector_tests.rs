// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::features::{spec::InitialPanelValues, test_args_fixture::fixture};

/// The field has the direction to the eye, and the tools use the opposite one.
#[test]
fn the_view_goes_from_the_eye_into_the_scene() {
    let mut part = fixture();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let spec = &super::super::project_curve::PROJECT_CURVE_SPEC;
    let read = |field: PanelValue| {
        let values = InitialPanelValues::from([(VIEW_DIRECTION.to_owned(), field)]);
        view_direction(&mut PanelInput::new(&part.doc, &evaluated, spec, &values))
    };
    assert_eq!(read(shown_view([1.0, -2.0, 0.5])), Ok(vec![1.0, -2.0, 0.5]));
    let refusal = read(PanelValue::Text("north".into())).unwrap_err();
    assert!(
        refusal.to_string().contains("choose View again"),
        "{refusal}"
    );
}
