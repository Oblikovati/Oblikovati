// SPDX-License-Identifier: GPL-2.0-only
//! Numbers and words on the command line for Keypoint Curve: a radius, `d 20` for a diameter, and
//! `30 20` for the size of a rectangle (#4405).
use super::{
    COMMAND,
    arc_modes::{ARC_MODE, SIDE},
    panel::{DIAMETER, RADIUS, SIZE, TWO_POINT_ARC, is_shown},
};
use crate::{
    document::PartDocument,
    features::{panel_input::point_of_text, spec::prelude::*},
};

/// The field that the next number changes. The first number of a rectangle is its width.
pub(crate) fn number_field(values: &mut InitialPanelValues) -> Option<&'static str> {
    if !is_shown("width", values) {
        let sizes = ["radius", "diameter", "distance", "length"];
        return sizes.into_iter().find(|field| is_shown(field, values));
    }
    let is_second = values.contains_key("width") && !values.contains_key("height");
    if is_second {
        return Some("height");
    }
    values.remove("height");
    Some("width")
}

/// `d` and `r` tell if the next number is a diameter or a radius.
pub(crate) fn take_word(word: &str, values: &mut InitialPanelValues) -> bool {
    let size = match word.to_ascii_lowercase().as_str() {
        "d" => DIAMETER,
        "r" => RADIUS,
        _ => return false,
    };
    let is_taken = is_shown(SIZE, values);
    if is_taken {
        values.insert(SIZE.into(), choice_value(size));
    }
    is_taken
}

impl PartDocument {
    /// A point of the arc that waits for its radius, and the field for a place on its side. The
    /// pointer chooses that side while the user types the radius. The point is absent when the user
    /// clicked an entity.
    ///
    /// # Example
    /// `let waiting = part.arc_side(tool.command_id(), &tool.commit_values());`
    pub fn arc_side(
        &self,
        command: &str,
        values: &InitialPanelValues,
    ) -> Option<(Option<[f64; 3]>, &'static str)> {
        let mode = values.get(ARC_MODE);
        let is_arc = command == COMMAND
            && is_shown(SIDE, values)
            && matches!(mode, Some(PanelValue::Choice(mode)) if mode == TWO_POINT_ARC);
        match values.get("points") {
            Some(PanelValue::Selection(points)) if is_arc && points.len() == 2 => {
                Some((point_of_text(&points[0]), SIDE))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "typed_tests.rs"]
mod tests;
