// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for the private zebra band slicing helpers of the viewport diagnostic shader.

use super::{BandEmitSpec, BandVertex, emit_one_zebra_cycle};
use crate::{ZebraColorScheme, zebra_band_rgba};

fn ramp_vertices() -> [BandVertex; 3] {
    let coords = [0.0, 1.0, 0.5];
    let positions = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    [0, 1, 2].map(|i| BandVertex {
        pos: positions[i],
        norm: None,
        coord: coords[i],
    })
}

#[test]
fn band_emit_spec_new_keeps_every_field() {
    let spec = BandEmitSpec::new(0.25, 0.75, [1.0, 0.0, 0.0, 1.0], Some(7));
    assert_eq!((spec.lo, spec.hi), (0.25, 0.75));
    assert_eq!(spec.color, [1.0, 0.0, 0.0, 1.0]);
    assert_eq!(spec.face_index, Some(7));
}

#[test]
fn one_zebra_cycle_emits_dark_then_light_bands_on_the_source_face() {
    let scheme = ZebraColorScheme::BlackWhite;
    let mut out = Vec::new();
    emit_one_zebra_cycle(&ramp_vertices(), 0.0, 0.5, scheme, Some(3), &mut out);
    let dark = zebra_band_rgba(true, scheme);
    let light = zebra_band_rgba(false, scheme);
    assert!(
        out.iter().any(|t| t.color == dark),
        "no dark band in {out:?}"
    );
    assert!(
        out.iter().any(|t| t.color == light),
        "no light band in {out:?}"
    );
    assert!(out.iter().all(|t| t.face_index == Some(3)));
}
