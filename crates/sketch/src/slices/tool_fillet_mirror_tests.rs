// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for 2D Sketch Fillet session radius / Equal auto-constraint and Mirror Self Symmetric.

use super::{
    SketchToolKind, SketchToolSlice,
    tool_fields::{clear_fillet_anchor, reset_fillet_session},
    tool_recipe::SketchToolRecipe,
};
use crate::sketch::{PlanarConstraint, Sketch2D, SketchEntityId};
use oblikovati_command_core::{
    CommandSlice, PanelControlSpec, PanelValue, ToolLaunchMode, ToolPick,
};
use oblikovati_foundation::RecipeIdAllocator;
use oblikovati_parameters::ParameterSheet;
use std::collections::BTreeMap;

fn rectangle_sketch() -> (Sketch2D, [SketchEntityId; 4]) {
    let mut sketch = Sketch2D::default();
    let pts = [
        (SketchEntityId(1), [0.0, 0.0]),
        (SketchEntityId(2), [2.0, 0.0]),
        (SketchEntityId(3), [2.0, 2.0]),
        (SketchEntityId(4), [0.0, 2.0]),
    ];
    for (id, pos) in pts {
        sketch.add_defining_point(id, pos).unwrap();
    }
    let lines = [
        (SketchEntityId(10), [pts[0].0, pts[1].0]), // bottom
        (SketchEntityId(11), [pts[1].0, pts[2].0]), // right
        (SketchEntityId(12), [pts[2].0, pts[3].0]), // top
        (SketchEntityId(13), [pts[3].0, pts[0].0]), // left
    ];
    for (id, ends) in lines {
        sketch.add_line(id, ends).unwrap();
    }
    (sketch, lines.map(|(id, _)| id))
}

fn fillet_values(
    a: SketchEntityId,
    b: SketchEntityId,
    radius: &str,
) -> BTreeMap<String, PanelValue> {
    BTreeMap::from([
        (
            "entities".into(),
            PanelValue::Selection(vec![a.0.to_string(), b.0.to_string()]),
        ),
        ("primary".into(), PanelValue::Expression(radius.into())),
    ])
}

#[test]
fn fillet_remembers_session_radius_across_reopen_and_auto_creates_equal_constraint() {
    reset_fillet_session();
    let sheet = ParameterSheet::new(Default::default());
    let mut ids = RecipeIdAllocator::restore(Some(100), &[]).unwrap();
    let (mut sketch, [_bottom, right, top, left]) = rectangle_sketch();
    let slice = SketchToolSlice::new(SketchToolKind::Fillet);

    // First corner in session: gets its own Radius dimension and records session radius 1.000 mm.
    let (made1, dims1) = slice
        .edit_sketch(
            &fillet_values(top, left, "1 mm"),
            &mut sketch,
            &sheet,
            &mut ids,
            None,
        )
        .expect("first fillet");
    assert_eq!(made1.len(), 1);
    assert_eq!(
        dims1.len(),
        1,
        "first fillet emits a driving radius dimension"
    );
    assert_eq!(
        SketchToolRecipe::new(SketchToolKind::Fillet)
            .fields
            .get("primary")
            .map(String::as_str),
        Some("1.000 mm"),
        "session radius persists for reopen"
    );

    // Second corner in the same session: auto-creates EqualRadius and omits duplicate Radius dim.
    let (made2, dims2) = slice
        .edit_sketch(
            &fillet_values(top, right, "1 mm"),
            &mut sketch,
            &sheet,
            &mut ids,
            None,
        )
        .expect("second fillet");
    assert_eq!(made2.len(), 1);
    assert!(
        dims2.is_empty(),
        "second fillet in same session shares radius via EqualRadius instead of duplicate dim"
    );
    let has_equal = sketch.constraints().iter().any(|c| {
        matches!(
            c.relation,
            PlanarConstraint::EqualRadius { curves: [a, b] }
                if a == SketchEntityId(made1[0]) && b == SketchEntityId(made2[0])
        )
    });
    assert!(
        has_equal,
        "expected EqualRadius between corners filleted in one session"
    );

    // Closing Fillet clears the equal anchor but keeps the remembered radius.
    clear_fillet_anchor();
    let reopened = slice
        .start_tool(ToolLaunchMode::Create)
        .into_option()
        .unwrap();
    assert_eq!(
        reopened.commit_values().get("primary"),
        Some(&PanelValue::Text("1.000 mm".into()))
    );
    reset_fillet_session();
}

#[test]
fn mirror_panel_exposes_self_symmetric_toggle_enabled_after_mirror_line_pick() {
    let slice = SketchToolSlice::new(SketchToolKind::Mirror);
    let mut tool = slice
        .start_tool(ToolLaunchMode::Create)
        .into_option()
        .unwrap();
    let initial = tool.panel_spec();
    let has_toggle = initial.sections.iter().flat_map(|s| &s.controls).any(|c| {
        matches!(
            c,
            PanelControlSpec::Toggle { id, label, .. }
                if id == "self_symmetric" && label == "Self Symmetric"
        )
    });
    assert!(has_toggle, "Mirror panel must expose Self Symmetric toggle");
    assert!(
        initial.disabled_fields.contains("self_symmetric"),
        "Self Symmetric must start disabled before mirror line is selected"
    );

    let _ = tool.on_viewport_pick(ToolPick::Entity {
        id: "10".into(),
        role: "entity".into(),
    });
    assert!(tool.panel_spec().disabled_fields.contains("self_symmetric"));

    let _ = tool.on_viewport_pick(ToolPick::Entity {
        id: "11".into(),
        role: "entity".into(),
    });
    assert!(!tool.panel_spec().disabled_fields.contains("self_symmetric"));
    let _ = tool.on_panel_edit("self_symmetric", PanelValue::Toggle(true));
    assert_eq!(
        tool.commit_values().get("self_symmetric"),
        Some(&PanelValue::Toggle(true))
    );
}

#[test]
fn mirror_self_symmetric_requires_source_spline_and_distinct_mirror_line() {
    let mut sketch = Sketch2D::default();
    let p0 = SketchEntityId(1);
    let p1 = SketchEntityId(2);
    let p2 = SketchEntityId(3);
    let p3 = SketchEntityId(4);
    let p4 = SketchEntityId(5);
    let p5 = SketchEntityId(6);
    for (id, pos) in [
        (p0, [0.0, 0.0]),
        (p1, [1.0, 1.0]),
        (p2, [2.0, 0.0]),
        (p3, [1.0, -2.0]),
        (p4, [1.0, 2.0]),
        (p5, [4.0, 0.0]),
    ] {
        sketch.add_defining_point(id, pos).unwrap();
    }
    let mirror_line = SketchEntityId(10);
    let other_line = SketchEntityId(11);
    let circle = SketchEntityId(12);
    let spline = SketchEntityId(13);
    sketch.add_line(mirror_line, [p3, p4]).unwrap();
    sketch.add_line(other_line, [p0, p2]).unwrap();
    sketch.add_circle(circle, p5, 1.0).unwrap();
    let spline_obj = crate::sketch::SketchSpline2D::new(
        spline,
        vec![p0, p1, p2],
        false,
        crate::sketch::SketchSplineKind::Fit {
            method: oblikovati_api::types::SPLINE_FIT_CHORD,
        },
    )
    .unwrap();
    sketch.add_spline(spline_obj).unwrap();

    // Same line as source and mirror line -> disabled.
    assert!(!SketchToolSlice::mirror_allows_self_symmetric(
        &sketch,
        &[mirror_line, mirror_line]
    ));
    // Straight lines only -> disabled.
    assert!(!SketchToolSlice::mirror_allows_self_symmetric(
        &sketch,
        &[other_line, mirror_line]
    ));
    // Circle source -> disabled.
    assert!(!SketchToolSlice::mirror_allows_self_symmetric(
        &sketch,
        &[circle, mirror_line]
    ));
    // Spline alone without mirror line -> disabled.
    assert!(!SketchToolSlice::mirror_allows_self_symmetric(
        &sketch,
        &[spline]
    ));
    // Spline + circle (non-line mirror axis) -> disabled.
    assert!(!SketchToolSlice::mirror_allows_self_symmetric(
        &sketch,
        &[spline, circle]
    ));
    // Spline + distinct mirror line -> enabled!
    assert!(SketchToolSlice::mirror_allows_self_symmetric(
        &sketch,
        &[spline, mirror_line]
    ));
    // Spline fit point + distinct mirror line -> also enabled!
    assert!(SketchToolSlice::mirror_allows_self_symmetric(
        &sketch,
        &[p1, mirror_line]
    ));

    // Recipe-level check also disables duplicate mirror line == source.
    let slice = SketchToolSlice::new(SketchToolKind::Mirror);
    let mut tool = slice
        .start_tool(ToolLaunchMode::Create)
        .into_option()
        .unwrap();
    let _ = tool.on_viewport_pick(ToolPick::Entity {
        id: "10".into(),
        role: "curve".into(),
    });
    let _ = tool.on_viewport_pick(ToolPick::Entity {
        id: "10".into(),
        role: "curve".into(),
    });
    assert!(
        tool.panel_spec().disabled_fields.contains("self_symmetric"),
        "Self Symmetric must stay disabled when mirror line equals source"
    );
}
