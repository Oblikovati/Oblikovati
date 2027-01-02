// SPDX-License-Identifier: GPL-2.0-only
//! Create iPart: the table of members of a part, its editor, and the change of member (#4424).

pub(crate) mod draft;
mod panel;
mod table;
mod tool;

pub(crate) use draft::property_keys;

/// The command that opens the editor; its panel is the member table.
pub(crate) const COMMAND: &str = "Manage.CreateIPart";
/// The value of the finished editor that has the complete table.
pub(crate) const TABLE_VALUE: &str = "table";
