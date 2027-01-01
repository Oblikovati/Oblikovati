// SPDX-License-Identifier: GPL-2.0-only
//! Names of the commands for new scenes, pictures, lights, cameras, and construction objects
//! (#4405).

pub(super) const NAMES: &[(&str, &str)] = &[
    ("File.NewFromTemplate", "File New"),
    ("File.ExportWindow", "Export Current Window"),
    ("View.HiddenLine", "Hidden Line"),
    ("View.CameraEditor", "Camera Editor"),
    ("View.LightLister", "Light Lister"),
    ("View.LightEditor", "Light Editor"),
    ("View.DeleteAllLights", "Delete All Lights"),
    ("View.HardwareShadeOptions", "Hardware Shade Options"),
    ("File.ShowImage", "Show Image"),
    ("View.FourView", "Four View"),
    ("View.NewCamera", "New Camera"),
    ("Surface.ConstructionPlane", "Construction Plane"),
    ("Surface.ConstructionPoint", "Construction Point"),
    ("View.DiagnosticShading", "Diagnostic Shading"),
    ("View.ApplyShaders", "Apply Shaders"),
    ("View.ShaderLister", "Shader Lister"),
    ("View.ShaderLibrary", "Shader Library"),
    ("Analysis.DiagnosticColor", "Diagnostic Color"),
    (
        "Analysis.AssignDiagnosticColor",
        "Assign Diagnostic Color as Hardware Shader",
    ),
    ("Select.PickByShader", "Pick by Shader"),
];
