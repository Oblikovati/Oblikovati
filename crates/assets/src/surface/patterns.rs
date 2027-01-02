// SPDX-License-Identifier: GPL-2.0-only
//! The share of the second color of a computed texture at one place.

use super::{
    noise::{between, ease, of_type, smooth},
    texture::Spot,
    values::Values,
};
use std::f64::consts::{PI, TAU};

const INCH: f64 = 25.4;

pub(super) fn second_share(kind: &str, values: &Values<'_>, spot: &Spot) -> f64 {
    match kind {
        "Checker" => checker(values, spot),
        "Gradient" => gradient(values, spot),
        "Marble" => marble(values, spot),
        "Noise" => noise(values, spot),
        "Speckle" => speckle(values, spot),
        "Tiles" => super::tiles::grout_share(values, spot),
        "Waves" => waves(values, spot),
        "Wood" => wood(values, spot),
        // A picture has its own colors.
        _ => 0.0,
    }
}

fn read(values: &Values<'_>, id: &str) -> f64 {
    values.number(id).unwrap_or_default()
}

fn checker(values: &Values<'_>, spot: &Spot) -> f64 {
    let [x, y] = spot.flat.map(|it| (it * TAU).sin());
    let side = -(x * y);
    let soften = read(values, "soften");
    if soften <= 0.0 {
        return if side < 0.0 { 0.0 } else { 1.0 };
    }
    ease(0.5 + 0.5 * side / soften)
}

fn gradient(values: &Values<'_>, spot: &Spot) -> f64 {
    let place = gradient_place(values.choice("type").unwrap_or_default(), spot);
    ramp(values, place + gradient_noise(values, spot))
}

fn gradient_noise(values: &Values<'_>, spot: &Spot) -> f64 {
    if !values.is_on("noise") {
        return 0.0;
    }
    let scale = 8.0 / read(values, "noise.size");
    let point = [
        spot.flat[0] * scale,
        spot.flat[1] * scale,
        read(values, "phase"),
    ];
    let kind = values.choice("noise.type").unwrap_or_default();
    let raw = of_type(kind, point, read(values, "levels"));
    let shaped = between(raw, read(values, "low"), read(values, "high"));
    read(values, "noise.amount") * (2.0 * shaped - 1.0)
}

/// The color of the ramp at a place from 0 to 1.
pub(super) fn ramp(values: &Values<'_>, place: f64) -> f64 {
    let place = place.clamp(0.0, 1.0);
    let middle = read(values, "position").clamp(0.001, 0.999);
    let share = if place < middle {
        0.5 * place / middle
    } else {
        0.5 + 0.5 * (place - middle) / (1.0 - middle)
    };
    let share = match values.choice("interpolation") {
        Some("Ease In") => share * share,
        Some("Ease Out") => 1.0 - (1.0 - share) * (1.0 - share),
        Some("Solid") => share.round(),
        _ => share,
    };
    if values.flag("invert") {
        1.0 - share
    } else {
        share
    }
}

fn gradient_place(kind: &str, spot: &Spot) -> f64 {
    let [u, v] = spot.flat.map(|it| it - it.floor());
    let [x, y] = [2.0 * u - 1.0, 2.0 * v - 1.0];
    let angle = (y.atan2(x) + PI) / TAU;
    let distance = x.hypot(y);
    match kind {
        "Linear asymmetrical" => u,
        "Box" => x.abs().max(y.abs()),
        "Diagonal" => 0.5 * (u + v),
        "Light normal" => spot.facing[0],
        "Camera normal" => spot.facing[1],
        "Pong" => x.abs(),
        "Radial" => distance,
        "Spiral" => (angle + distance).fract(),
        "Sweep" => angle,
        "Tartan" => 0.5 * (x.abs() + y.abs()),
        _ => v,
    }
}

fn marble(values: &Values<'_>, spot: &Spot) -> f64 {
    let spacing = 2.0 * INCH * read(values, "spacing");
    let point = spot.solid.map(|it| it / spacing);
    let bend = 2.0 * of_type("Turbulence", point, 4.0);
    let vein = (PI * (point[0] + 0.5 * point[1] + bend)).sin().abs();
    let width = 0.35 * read(values, "vein");
    if width <= 0.0 {
        0.0
    } else {
        1.0 - ease(vein / width)
    }
}

fn noise(values: &Values<'_>, spot: &Spot) -> f64 {
    let size = INCH * read(values, "noise.size");
    let mut point = spot.solid.map(|it| it / size);
    point[2] += read(values, "phase");
    let kind = values.choice("noise.type").unwrap_or_default();
    let raw = of_type(kind, point, read(values, "levels"));
    between(raw, read(values, "low"), read(values, "high"))
}

fn speckle(values: &Values<'_>, spot: &Spot) -> f64 {
    // A grain has the diameter of some units of the noise, thus the factor.
    let size = 8.0 * INCH * read(values, "size");
    ease(3.0 * smooth(spot.solid.map(|it| it / size)) - 1.0)
}

fn waves(values: &Values<'_>, spot: &Spot) -> f64 {
    let count = read(values, "number").round().max(1.0);
    let height: f64 = (0..count as i64)
        .map(|wave| one_wave(values, spot, wave))
        .sum();
    (0.5 + 0.5 * read(values, "amplitude") * height / count).clamp(0.0, 1.0)
}

/// Waves run from sources on a circle (2D) or on a ball (3D).
fn one_wave(values: &Values<'_>, spot: &Spot, wave: i64) -> f64 {
    let seed = read(values, "seed");
    let random = |salt: f64| smooth([seed + 7.3 * wave as f64, salt, 0.5]);
    let source = wave_source(values, &random);
    let away: f64 = (0..3)
        .map(|axis| (spot.solid[axis] - source[axis]).powi(2))
        .sum();
    let [shortest, longest] = ["shortest", "longest"].map(|id| INCH * read(values, id));
    let length = shortest + (longest - shortest) * random(9.5);
    (TAU * (away.sqrt() / length - read(values, "phase"))).sin()
}

fn wave_source(values: &Values<'_>, random: &impl Fn(f64) -> f64) -> [f64; 3] {
    let around = TAU * random(1.5);
    let rise = if values.choice("distribution") == Some("2D") {
        0.0
    } else {
        PI * (random(5.5) - 0.5)
    };
    let radius = INCH * read(values, "radius");
    [
        radius * around.cos() * rise.cos(),
        radius * around.sin() * rise.cos(),
        radius * rise.sin(),
    ]
}

/// Rings around the length of a trunk that is parallel to the X axis.
fn wood(values: &Values<'_>, spot: &Spot) -> f64 {
    let grain = INCH * read(values, "grain");
    let [x, y, z] = spot.solid.map(|it| it / INCH);
    let radial = read(values, "radial") * smooth([0.1 * x, 0.7 * y, 0.7 * z]);
    let axial = read(values, "axial") * smooth([0.25 * x, 0.2 * y, 7.5]);
    let ring = (y.hypot(z + 6.0) + 0.6 * radial + 0.8 * axial) * INCH / grain;
    let share = ring - ring.floor();
    ease(share) * (0.75 + 0.25 * smooth([0.5 * x, 12.0 * y, 12.0 * z]))
}
