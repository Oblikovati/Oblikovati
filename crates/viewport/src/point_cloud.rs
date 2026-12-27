// SPDX-License-Identifier: GPL-2.0-only
//! The points of a laser scan: many small marks with their own colors (#4390).

/// One point of a scan. A large scan has millions of them, thus the type is small.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewportCloudPoint {
    pub at: [f32; 3],
    /// sRGB channels.
    pub color: [u8; 3],
}
