// SPDX-License-Identifier: GPL-2.0-only
//! A texture of an image slot: a picture from a file or a computed pattern.

use super::{
    patterns,
    picture::StoredPicture,
    schema::Section,
    textures::{PICTURE, TEXTURES},
    values::{Stored, StoredValues, Values},
};
use oblikovati_command_core::SurfacePicture;

/// The saved state of one texture.
#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub(super) struct SurfaceTexture {
    pub(super) kind: String,
    #[serde(default, skip_serializing_if = "StoredValues::is_empty")]
    pub(super) values: StoredValues,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) picture: Option<StoredPicture>,
}

/// A place on a body: flat for a picture, and solid for a material that has a depth.
#[derive(Clone, Copy)]
pub(super) struct Spot {
    pub(super) flat: [f64; 2],
    pub(super) solid: [f64; 3],
    /// How much the surface looks to the light and to the camera, from 0 to 1.
    pub(super) facing: [f64; 2],
}

/// The visible part of the plane in samples; the edge of the next sample shows the repeat.
const SHOWN_SAMPLES: f64 = 1.25;
const BLANK: [f64; 3] = [1.0; 3];

pub(super) fn sections_of(kind: &str) -> Option<&'static [Section]> {
    let mut known = TEXTURES.iter();
    known.find(|it| it.name == kind).map(|it| it.sections)
}

impl SurfaceTexture {
    pub(super) fn computed(kind: &str) -> Result<Self, String> {
        if kind == PICTURE || sections_of(kind).is_none() {
            return Err(format!(
                "texture {kind:?}: expected a computed texture such as \"Checker\""
            ));
        }
        Ok(Self {
            kind: kind.into(),
            values: StoredValues::new(),
            picture: None,
        })
    }

    pub(super) fn from_picture(picture: StoredPicture) -> Self {
        Self {
            kind: PICTURE.into(),
            values: StoredValues::new(),
            picture: Some(picture),
        }
    }

    /// The name below the picture in the image slot.
    pub(super) fn name(&self) -> &str {
        self.picture.as_ref().map_or(&self.kind, |it| &it.name)
    }

    pub(super) fn values(&self) -> Values<'_> {
        Values {
            sections: sections_of(&self.kind).unwrap_or_default(),
            stored: &self.values,
        }
    }

    pub(super) fn with(mut self, id: &str, value: Stored) -> Self {
        self.values.insert(id.into(), value);
        self
    }

    pub(super) fn sample_size(&self) -> [f64; 2] {
        let values = self.values();
        // A solid texture has no sample size; the picture of the window shows 12 inches of it.
        ["width", "height"].map(|id| values.number(id).unwrap_or(304.8))
    }

    /// The color from 0 to 1 at `at` millimeters; `None` beside a picture that does not repeat.
    pub(super) fn color(&self, at: [f64; 3], facing: [f64; 2]) -> Option<[f64; 3]> {
        let spot = self.spot(at, facing);
        let values = self.values();
        let is_outside =
            |share: f64, id| values.choice(id) == Some("None") && !(0.0..1.0).contains(&share);
        if is_outside(spot.flat[0], "repeat-x") || is_outside(spot.flat[1], "repeat-y") {
            return None;
        }
        Some(match &self.picture {
            Some(picture) => picture_color(&values, picture, &spot),
            None => pattern_color(&self.kind, &values, &spot),
        })
    }

    fn spot(&self, at: [f64; 3], facing: [f64; 2]) -> Spot {
        let values = self.values();
        let read = |id| values.number(id).unwrap_or_default();
        let moved = [at[0] - read("x"), at[1] - read("y"), at[2] - read("z")];
        let solid = turn(
            moved,
            [read("rotation-x"), read("rotation-y"), read("rotation")],
        );
        let [width, height] = self.sample_size();
        Spot {
            flat: [solid[0] / width, solid[1] / height],
            solid,
            facing,
        }
    }

    /// The texture on a plane; the longest side has `side` pixels.
    pub(super) fn flat_view(&self, side: u32) -> SurfacePicture {
        super::picture::paint(self.extent(side), |at| self.plane_color(at))
    }

    /// The small picture of an image slot, which also shows lines thinner than its pixels.
    pub(super) fn thumbnail(&self, side: u32) -> SurfacePicture {
        super::picture::paint_fine(self.extent(side), |at| self.plane_color(at))
    }

    fn extent(&self, side: u32) -> [u32; 2] {
        let size = self.sample_size();
        let longest = size[0].max(size[1]);
        size.map(|it| ((f64::from(side) * it / longest).round() as u32).max(1))
    }

    /// The color at a place of the plane, in shares of the shown samples.
    fn plane_color(&self, [u, v]: [f64; 2]) -> [f64; 3] {
        let size = self.sample_size();
        let start = 0.5 * (1.0 - SHOWN_SAMPLES);
        let at = [
            size[0] * (start + SHOWN_SAMPLES * u),
            size[1] * (start + SHOWN_SAMPLES * v),
            0.0,
        ];
        // A plane has one direction. The facing of a ball shows the colors of the gradient.
        let facing = 1.0 - (2.0 * u - 1.0).hypot(2.0 * v - 1.0).min(1.0);
        self.color(at, [facing; 2]).unwrap_or(BLANK)
    }

    /// The colors of the gradient from its start to its end.
    pub(super) fn ramp(&self) -> SurfacePicture {
        let values = self.values();
        super::picture::paint([64, 4], |[u, _]| {
            two_colors(&values, patterns::ramp(&values, u))
        })
    }
}

fn picture_color(values: &Values<'_>, picture: &StoredPicture, spot: &Spot) -> [f64; 3] {
    let color = picture.color(spot.flat.map(|it| it - it.floor()));
    let light = values.number("brightness").unwrap_or(100.0) / 100.0;
    let is_inverted = values.flag("invert");
    color.map(|it| light * if is_inverted { 1.0 - it } else { it })
}

fn pattern_color(kind: &str, values: &Values<'_>, spot: &Spot) -> [f64; 3] {
    let share = patterns::second_share(kind, values, spot);
    let color = two_colors(values, share);
    if kind != "Tiles" || share > 0.0 {
        return color;
    }
    let tone = super::tiles::tile_tone(values, spot);
    color.map(|it| it * tone)
}

fn two_colors(values: &Values<'_>, share: f64) -> [f64; 3] {
    let [first, second] = ["color1", "color2"].map(|id| {
        values
            .color(id)
            .unwrap_or_default()
            .map(super::picture::unit)
    });
    super::picture::mix(first, second, share)
}

/// Turn a point around the X, Y and Z axes against the turn of the texture.
fn turn([x, y, z]: [f64; 3], degrees: [f64; 3]) -> [f64; 3] {
    let [(sx, cx), (sy, cy), (sz, cz)] = degrees.map(|it| it.to_radians().sin_cos());
    let (y, z) = (y * cx + z * sx, z * cx - y * sx);
    let (x, z) = (x * cy - z * sy, z * cy + x * sy);
    [x * cz + y * sz, y * cz - x * sz, z]
}
