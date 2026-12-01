// SPDX-License-Identifier: GPL-2.0-only
//! Sketch inspection state, following the scenario folders under `features/sketch`.
#[path = "acad-import/mod.rs"]
pub(crate) mod acad_import;
pub(crate) mod measure;
#[path = "region-properties/mod.rs"]
pub(crate) mod region_properties;
#[path = "sketch-doctor/mod.rs"]
pub(crate) mod sketch_doctor;
