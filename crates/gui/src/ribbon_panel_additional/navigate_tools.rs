// SPDX-License-Identifier: GPL-2.0-only
//! The tools of the view in the additional commands of the panel Navigate (#4405).
use super::Glyph;

pub(super) const ENTRIES: &[(&str, Glyph)] = &[
    ("Track", Glyph::Move),
    ("Dolly", Glyph::NavZoom),
    ("Tumble", Glyph::NavOrbit),
    ("Twist", Glyph::Rotate),
    ("Yaw/Pitch", Glyph::DirectionAsymmetric),
    ("Azimuth/Elevation", Glyph::WorkAxis),
    ("Set Non Proportional View", Glyph::Stretch),
    ("Toggle Non Proportional View", Glyph::Vertical),
    ("Adjust Clipping Plane", Glyph::SectionView),
    ("Calibrate 1:1", Glyph::Measure),
    ("Toggle 1:1", Glyph::Scale),
];

pub(super) const COMMANDS: &[(&str, &str)] = &[
    ("Track", "View.Track"),
    ("Dolly", "View.Dolly"),
    ("Tumble", "View.Tumble"),
    ("Twist", "View.Twist"),
    ("Yaw/Pitch", "View.YawPitch"),
    ("Azimuth/Elevation", "View.AzimuthElevation"),
    ("Set Non Proportional View", "View.NonProportional"),
    ("Toggle Non Proportional View", "View.ToggleNonProportional"),
    ("Adjust Clipping Plane", "View.ClippingPlanes"),
    ("Calibrate 1:1", "View.CalibrateTrueScale"),
    ("Toggle 1:1", "View.ToggleTrueScale"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_tool_of_the_view_has_a_command() {
        let icons = ENTRIES.iter().map(|entry| entry.0);
        assert!(icons.eq(COMMANDS.iter().map(|entry| entry.0)));
        assert!(COMMANDS.iter().all(|entry| entry.1.starts_with("View.")));
    }
}
