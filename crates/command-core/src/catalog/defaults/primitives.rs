// SPDX-License-Identifier: GPL-2.0-only
//! The catalog entries of Box, Cylinder, Sphere, and Torus (#4432).
//!
//! The ribbon starts these commands. The command line has no word for them, thus they are not in
//! [`crate::CommandVocabulary`].

use super::{CommandAvailability, CommandDescriptor};
use oblikovati_api::types::{BASE_ENVIRONMENT, PART_RIBBON};

const PRIMITIVES: [(&str, &str); 4] = [
    ("Box", "Extrude a rectangle that has its center at a point."),
    ("Cylinder", "Extrude a circle."),
    ("Sphere", "Revolve one half of a circle about its diameter."),
    ("Torus", "Revolve a circle about an axis outside it."),
];

pub(super) fn descriptors() -> impl Iterator<Item = CommandDescriptor> {
    PRIMITIVES
        .iter()
        .map(|&(name, summary)| descriptor(name, summary))
}

fn descriptor(name: &str, summary: &str) -> CommandDescriptor {
    let mut desc = CommandDescriptor::builtin(format!("Create.Primitive.{name}"), name);
    desc.ribbon = PART_RIBBON;
    desc.tab = "3D Model".into();
    desc.category = "Primitives".into();
    desc.environment = BASE_ENVIRONMENT;
    desc.availability = CommandAvailability::RequiresActiveDocument;
    desc.tooltip = summary.into();
    desc.tooltip_title = name.into();
    desc
}

#[cfg(test)]
mod tests;
