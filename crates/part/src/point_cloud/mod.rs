// SPDX-License-Identifier: GPL-2.0-only
//! Laser scans that are attached to a part as a reference: placement, display, and crops (#4390).
//! A scan is never solid topology, and it does not change the bodies of the part.

mod anchor;
mod ascii;
mod cloud;
mod codec;
mod collection;
mod document;
mod las;
mod las_unit;
mod ply;
mod samples;
mod space;
mod thinned;
mod wire;

#[cfg(test)]
mod codec_tests;
#[cfg(test)]
mod limit_tests;
#[cfg(test)]
mod reader_tests;
#[cfg(test)]
mod tests;

pub(crate) use codec::{restore_point_clouds, write_point_clouds};
pub(crate) use collection::PointClouds;
