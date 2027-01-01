// SPDX-License-Identifier: GPL-2.0-only
//! The commands for the layers and their folders (#4405).

pub(super) const COMMANDS: &[(&str, &str)] = &[
    ("New Layer Folder", "Layers.NewFolder"),
    ("Layer Set Colors", "Layers.SetColors"),
    ("Select Layers", "Layers.Select"),
    ("Layer Range", "Layers.Range"),
    ("Pick Layer Objects", "Layers.PickObjects"),
    ("Duplicate Layers and Contents", "Layers.Duplicate"),
    ("Merge Duplicate Layers", "Layers.MergeDuplicates"),
    ("Delete Unused Layers and Folders", "Layers.DeleteUnused"),
    (
        "Delete Layers Folders and Contents",
        "Layers.DeleteWithContents",
    ),
    ("Toggle Unused Layers in Layer Bar", "Layers.ToggleUnused"),
    ("Layer Bar", "Layers.LayerBar"),
];
