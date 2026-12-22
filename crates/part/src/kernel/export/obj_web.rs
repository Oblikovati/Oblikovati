// SPDX-License-Identifier: GPL-2.0-only
//! The browser has no file system, and the kernel OBJ writer accepts only a file path.
use super::EncodedShapes;
use martensite_tkbrep::topods::Shape;

pub(super) fn encode_obj(_shape: &Shape) -> Result<EncodedShapes, String> {
    Err("OBJ export in the browser: expected step, iges, or stl".into())
}
