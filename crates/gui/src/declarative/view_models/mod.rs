// SPDX-License-Identifier: GPL-2.0-only
//! Pure GUI-owned view-model DTOs and input syntax helpers decoupled from CAD domain crates (#4308).

pub mod assembly_bom;
pub mod drawing;
pub mod expr_syntax;
pub mod feature;
pub mod part_views;
pub mod sketch;
#[cfg(test)]
mod tests;

pub use assembly_bom::BomSourceComponent;
pub use expr_syntax::expression_syntax_valid;
