// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part surfacing, repair, import/export, and body-management steps (#4305).

mod boundary_patch;
mod copy_object;
mod delete_face;
mod derive;
mod export_objects;
mod extend_surface;
mod import;
mod move_bodies;
mod repair_bodies;
mod repair_bodies_ext;
mod replace_face;
mod ruled_surface;
mod sculpt;
mod simplify;
mod simplify_ext;
mod stitch;
mod surface_trim;
mod thicken_offset;
mod thicken_offset_ext;
mod unwrap;
