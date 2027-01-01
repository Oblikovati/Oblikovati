// SPDX-License-Identifier: GPL-2.0-only
//! The commands for new scenes, pictures, lights, and cameras (#4405).

pub(super) const COMMANDS: &[(&str, &str)] = &[
    ("File New", "File.NewFromTemplate"),
    ("Export Current Window", "File.ExportWindow"),
    ("Hidden Line", "View.HiddenLine"),
    ("Camera Editor", "View.CameraEditor"),
    ("Light Lister", "View.LightLister"),
    ("Light Editor", "View.LightEditor"),
    ("Delete All Lights", "View.DeleteAllLights"),
    ("Hardware Shade Options", "View.HardwareShadeOptions"),
    ("Show Image", "File.ShowImage"),
    ("Four View", "View.FourView"),
    ("New Camera", "View.NewCamera"),
];
