// SPDX-License-Identifier: GPL-2.0-only
//! The axes in which the user types coordinates (#4405).

use super::parser::{CommandCoord, CommandToken};

/// The origin, in the unit of the typed numbers, and the three unit axes of a construction plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct WorkingFrame {
    pub(crate) origin: [f64; 3],
    pub(crate) axes: [[f64; 3]; 3],
}

impl WorkingFrame {
    /// The typed coordinates in the axes of the model. A relative point has no origin.
    fn to_model(self, typed: CommandCoord) -> CommandCoord {
        let parts = [typed.x, typed.y, typed.z];
        let [x, y, z] = std::array::from_fn(|side| {
            let start = if typed.relative {
                0.0
            } else {
                self.origin[side]
            };
            let steps = self.axes.iter().zip(parts);
            steps.fold(start, |sum, (axis, part)| sum + axis[side] * part)
        });
        CommandCoord {
            x,
            y,
            z,
            has_z: true,
            ..typed
        }
    }

    pub(crate) fn token_to_model(self, token: CommandToken) -> CommandToken {
        match token {
            CommandToken::Coord(typed) => CommandToken::Coord(self.to_model(typed)),
            other => other,
        }
    }
}

#[cfg(test)]
#[path = "working_frame_tests.rs"]
mod tests;
