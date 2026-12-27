// SPDX-License-Identifier: GPL-2.0-only
//! The Appearance Editor without its window: kinds of appearances and textures as data, one set of
//! rules for all of them, and the preview (#4429).

mod coatings;
mod definition;
mod draft;
mod families;
mod finishes;
mod form;
mod legacy;
mod look;
mod noise;
mod parts;
mod patterns;
mod picture;
mod record;
mod render;
mod rows;
mod scene;
mod schema;
mod texture;
mod texture_edit;
mod textures;
mod tiles;
mod values;

pub use definition::SurfaceDefinition;
pub use draft::AppearanceDraft;
pub(crate) use draft::{create_appearance, duplicate_appearance};
pub(crate) use legacy::OlderSettings;
pub(crate) use rows::{of_document as document_rows, of_libraries as library_rows};
