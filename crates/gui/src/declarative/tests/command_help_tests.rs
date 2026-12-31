// SPDX-License-Identifier: GPL-2.0-only
use super::browser_rows_tests::Probe;
use crate::declarative::command_help::command_help;
use crate::{GuiAuthoringContext, GuiCommandState, GuiInputEvent, GuiKey};
use oblikovati_foundation::DocumentSketchId;

#[test]
fn the_help_names_the_axis_or_the_plane_of_the_command() {
    let help = |command| command_help(command).expect("help");
    assert!(help("Sketch3D.ParallelY").starts_with("Parallel with Y Axis\n"));
    assert!(help("Sketch3D.ParallelXZ").contains("parallel to the XZ Plane"));
    assert!(help("Sketch3D.ShowConstraints").contains("Constraint Visibility"));
    assert!(help("Sketch3D.Trim").contains("(X)"));
    let extend = help("Sketch3D.Extend");
    assert!(
        extend.contains("nearest") && extend.contains("preview") && extend.contains("coincident")
    );
    let parallel = help("Sketch3D.Parallel");
    for token in [
        "sketch",
        "axes",
        "planes",
        "spline handles",
        "model geometry",
    ] {
        assert!(parallel.contains(token), "missing {token} in {parallel:?}");
    }
    let bend = help("Sketch3D.Bend");
    assert!(bend.starts_with("Bend\n") && bend.contains("Equal"));
    let silhouette = help("Sketch3D.SilhouetteCurve");
    assert!(
        silhouette.starts_with("Silhouette Curve\n")
            && silhouette.contains("boundary")
            && silhouette.contains("direction")
    );
    let center_point = help("Sketch3D.CenterPoint");
    assert!(
        center_point.starts_with("Point, Center Point\n")
            && center_point.contains("hole")
            && center_point.contains("Excel")
    );
    let on_face = help("Sketch3D.CurveOnFace");
    assert!(on_face.starts_with("Curve on Face\n") && on_face.contains("edges or vertices"));
    let include = help("Sketch3D.IncludeGeometry");
    assert!(include.contains("imported wireframe") && include.contains("Project Geometry"));
    assert_eq!(command_help("Sketch3D.Line"), None);
}

/// An open 3D sketch of a part.
fn spatial_state() -> GuiCommandState {
    GuiCommandState {
        document: Some(1),
        document_type: Some(oblikovati_api::types::DOCUMENT_PART),
        authoring: GuiAuthoringContext::Part,
        active_spatial_sketch: Some(DocumentSketchId(3)),
        ..Default::default()
    }
}

/// The lines and the picture below the pointer on the button `name`.
fn shows_help_with_picture(state: GuiCommandState, name: &str, picture: &str) {
    let mut probe = Probe::new(state);
    let [left, top, right, bottom] = probe.find(name).bounds;
    let at = [(left + right) / 2., (top + bottom) / 2.];
    probe.frame(vec![GuiInputEvent::PointerMoved(at)]);
    let tip = probe.labels();
    for text in [picture, "Press F1 for more help"] {
        assert!(tip.contains(&text.to_owned()), "{text:?} in {tip:?}");
    }
    let picture = probe.find(picture).bounds;
    assert!(picture[2] - picture[0] >= 200. && picture[3] - picture[1] >= 90.);
    opens_and_closes_its_window(&mut probe, &format!("{name} Help"));
}

/// The window has an accessible title, thus an assistive tool can announce it (#4430).
fn opens_and_closes_its_window(probe: &mut Probe, title: &str) {
    let has_window = |probe: &mut Probe| {
        let labels = probe.labels();
        ["Close", title].map(|text| labels.contains(&text.to_owned()))
    };
    for (key, is_open) in [(GuiKey::F1, true), (GuiKey::Escape, false)] {
        for pressed in [true, false] {
            probe.frame(vec![GuiInputEvent::Key { key, pressed }]);
        }
        probe.frame(Vec::new());
        let labels = probe.labels();
        assert_eq!(has_window(probe), [is_open; 2], "{key:?}: {labels:?}");
    }
}

#[test]
fn split_and_joint_have_a_picture_in_their_help() {
    let _lease = crate::test_context::acquire();
    shows_help_with_picture(spatial_state(), "Split", "Split illustration");
    let assembly = GuiCommandState {
        document: Some(1),
        document_type: Some(oblikovati_api::types::DOCUMENT_ASSEMBLY),
        ..Default::default()
    };
    shows_help_with_picture(assembly, "Joint", "Joint illustration");
}
