// SPDX-License-Identifier: GPL-2.0-only
use crate::declarative::command_help::command_help;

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
