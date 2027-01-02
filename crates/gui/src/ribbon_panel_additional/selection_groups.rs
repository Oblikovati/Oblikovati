// SPDX-License-Identifier: GPL-2.0-only
//! The commands that change the selection by groups of items (#4405).

pub(super) const COMMANDS: &[(&str, &str)] = &[
    ("Pick by Layer", "Select.PickByLayer"),
    ("Pick by Shader", "Select.PickByShader"),
    ("Pick Selection Set", "Select.PickSet"),
    ("Create Selection Set", "Select.CreateSet"),
    ("Selection Sets", "Select.SelectionSets"),
    ("Pick All Objects", "Select.PickAllObjects"),
    ("Pick Nothing", "Select.PickNothing"),
    ("Grow Current Selection", "Select.Grow"),
    ("Shrink Current Selection", "Select.Shrink"),
];
