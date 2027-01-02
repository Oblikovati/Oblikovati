// SPDX-License-Identifier: GPL-2.0-only
//! The commands that change how the view draws the objects (#4405).

pub(super) const COMMANDS: &[(&str, &str)] = &[
    ("Bounding Box", "View.BoundingBox"),
    ("Template", "View.Template"),
    ("Transparency", "View.Transparency"),
    ("Draw Style", "View.DrawStyle"),
    ("Draw Precision", "View.DrawPrecision"),
    ("Toggles", "View.Toggles"),
    ("Show", "View.Show"),
    ("Shaded Anti-Alias", "View.ShadedAntiAlias"),
    ("Wireframe Anti-Alias", "View.WireframeAntiAlias"),
    ("Display Control", "View.DisplayControl"),
    ("Xray", "View.Xray"),
    ("View Flip", "View.Flip"),
    ("View Both", "View.Both"),
];
