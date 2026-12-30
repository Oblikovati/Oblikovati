// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-component-mirror` (#4302, #4433).

mod file_names_steps;
mod status_steps;

pub(super) const MIRROR_FIXTURE: &str =
    "fixtures/cad/rigid-assembly-separated-relative-candidate.oad";
/// The file of LayoutComponent. The new file and the new component have its name.
pub(super) const MIRRORED: &str = "extrusion-rect-8mm_MIR";
