// SPDX-License-Identifier: GPL-2.0-only
//! Freeform tools that change the edges, faces, or vertices of a subdivision body (#4405).
//!
//! Each tool makes a feature that replaces its body and follows it. Thus Edit shows the values
//! again, and a change of the body before it stays possible.
pub(crate) mod divide_faces;
pub(crate) mod insert_edge;
pub(crate) mod make_uniform;
pub(super) mod parts;
pub(crate) mod weld_vertices;

pub(crate) use weld_vertices::{COMMAND as WELD_COMMAND, is_shown as weld_shows};

/// What is different between the commands of these tools.
struct EditCommand {
    command_id: &'static str,
    label: &'static str,
    alias: &'static str,
    primary_word: &'static str,
    syntax: &'static str,
    prompt: &'static str,
}

#[cfg(test)]
mod tests;
