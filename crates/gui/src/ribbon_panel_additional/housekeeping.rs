// SPDX-License-Identifier: GPL-2.0-only
//! The commands that delete the objects that the user does not need (#4405).

pub(super) const COMMANDS: &[(&str, &str)] = &[
    ("Delete Model", "Edit.DeleteModel"),
    ("Delete Null Nodes", "Edit.DeleteNullNodes"),
    ("Clean Up", "Edit.CleanUp"),
    ("Import Canvas", "File.ImportCanvas"),
    ("Increment and Save", "File.SaveNextVersion"),
    ("Checkpoint", "File.Checkpoint"),
    ("Auto Checkpoint", "File.SaveAutomaticCheckpoint"),
    ("Export Active As", "File.ExportActive"),
    ("Export Rapid Prototype", "File.ExportPrototype"),
    ("Export Sliced Contours", "File.ExportContours"),
    ("Import Cloud", "File.ImportCloud"),
    ("Categories Lister", "Layers.CategoriesLister"),
    ("System Diagnostics", "Tools.SystemDiagnostics"),
    ("Reset All Tool Options", "Tools.ResetAllToolOptions"),
    ("Tool Resets", "Tools.ToolResets"),
    ("Export Active as Subdiv", "File.ExportSubdiv"),
    ("Export Illustrator", "File.ExportIllustrator"),
    ("Canvas Lister", "View.CanvasLister"),
    (
        "Delete Canvases from Construction Plane",
        "Edit.DeleteCanvases",
    ),
];
