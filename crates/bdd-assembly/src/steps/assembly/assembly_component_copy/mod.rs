// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-component-copy` (#4302, #4433).

mod exclude_cancel_steps;
mod options_naming_steps;
mod select_place_steps;

pub(super) const COPY_FIXTURE: &str =
    "fixtures/cad/assembly-constraint-curved-unique-candidate/assembly.oad";
/// The file of Component:1. The new file and the new component have its name.
pub(super) const FIRST_COPY: &str = "extrusion-rect-8mm_CPY";
/// The file of Component:2.
pub(super) const SECOND_COPY: &str = "exposed-cylinder-end-candidate_CPY";
