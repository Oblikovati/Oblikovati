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
    assert_eq!(command_help("Sketch3D.Line"), None);
}
