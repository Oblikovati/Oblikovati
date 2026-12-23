// SPDX-License-Identifier: GPL-2.0-only

#[path = "release_probe/create.rs"]
mod create;
use crate::tests::harness::document_snapshot;
#[path = "release_probe/extrusion_taper.rs"]
mod extrusion_taper;
#[path = "release_probe/loft_tangent.rs"]
mod loft_tangent;
#[path = "release_probe/revolve_sources.rs"]
mod revolve_sources;
#[path = "release_probe/sweep_sources.rs"]
mod sweep_sources;
