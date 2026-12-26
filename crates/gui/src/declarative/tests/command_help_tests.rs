// SPDX-License-Identifier: GPL-2.0-only
use crate::declarative::command_help::command_help;

#[test]
fn the_help_names_the_axis_or_the_plane_of_the_command() {
    let help = |command| command_help(command).expect("help");
    assert!(help("Sketch3D.ParallelY").starts_with("Parallel with Y Axis\n"));
    assert!(help("Sketch3D.ParallelXZ").contains("parallel to the XZ Plane"));
    assert!(help("Sketch3D.ShowConstraints").contains("Constraint Visibility"));
    assert_eq!(command_help("Sketch3D.Line"), None);
}
