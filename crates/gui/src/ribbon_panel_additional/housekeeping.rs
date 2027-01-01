// SPDX-License-Identifier: GPL-2.0-only
//! The commands that delete the objects that the user does not need (#4405).

pub(super) const COMMANDS: &[(&str, &str)] = &[
    ("Delete Model", "Edit.DeleteModel"),
    ("Delete Null Nodes", "Edit.DeleteNullNodes"),
    ("Clean Up", "Edit.CleanUp"),
    ("Import Canvas", "File.ImportCanvas"),
    ("Canvas Lister", "View.CanvasLister"),
    (
        "Delete Canvases from Construction Plane",
        "Edit.DeleteCanvases",
    ),
];
