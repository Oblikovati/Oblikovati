// SPDX-License-Identifier: GPL-2.0-only
//! The grid and the axes of the edited sketch are presentation only (#4429).
use oblikovati_api::types::Rgba;

/// Lines of the sketch grid with one color, in model space.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewportGridLines {
    pub color: Rgba,
    pub lines: Vec<[[f64; 3]; 2]>,
}
