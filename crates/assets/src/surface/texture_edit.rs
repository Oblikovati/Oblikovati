// SPDX-License-Identifier: GPL-2.0-only
//! Changes of the fields of a texture, with the links between its transforms.

use super::{
    schema::Switch,
    texture::SurfaceTexture,
    values::{Stored, accept, find_field},
};
use oblikovati_command_core::SurfaceValue;

/// Two fields that have the same value while the flag is on.
const PAIRS: [(&str, [&str; 2]); 2] = [
    ("offsets-linked", ["x", "y"]),
    ("size-linked", ["width", "height"]),
];
/// The fields that `Link texture transforms` gives to the other linked textures.
const SHARED: [&str; 12] = [
    "x",
    "y",
    "z",
    "rotation",
    "rotation-x",
    "rotation-y",
    "width",
    "height",
    "offsets-linked",
    "size-linked",
    "repeat-x",
    "repeat-y",
];

pub(super) fn change(
    texture: &mut SurfaceTexture,
    id: &str,
    value: SurfaceValue,
) -> Result<(), String> {
    let sections = texture.values().sections;
    if is_switch_section(sections, id)
        && let SurfaceValue::Flag(is_on) = value
    {
        texture.values.insert(id.into(), Stored::Flag(is_on));
        return Ok(());
    }
    let field = find_field(sections, id)
        .ok_or_else(|| format!("texture field {id:?}: expected a field of {}", texture.kind))?;
    texture.values.extend(accept(field, value)?);
    keep_pairs(texture, id);
    Ok(())
}

fn is_switch_section(sections: &[super::schema::Section], id: &str) -> bool {
    sections
        .iter()
        .any(|section| section.id == id && section.switch != Switch::Absent)
}

fn keep_pairs(texture: &mut SurfaceTexture, changed: &str) {
    for (flag, [first, second]) in PAIRS {
        if !texture.values().flag(flag) {
            continue;
        }
        let (from, to) = if changed == second {
            (second, first)
        } else if changed == first || changed == flag {
            (first, second)
        } else {
            continue;
        };
        if let Some(value) = texture.values().number(from) {
            texture.values.insert(to.into(), Stored::Number(value));
        }
    }
}

/// Copy a shared transform into another texture that has the link on.
pub(super) fn follow(other: &mut SurfaceTexture, source: &SurfaceTexture, id: &str) {
    let known = find_field(other.values().sections, id).is_some();
    if !known || !SHARED.contains(&id) || !other.values().flag("linked") {
        return;
    }
    if let Some(value) = source.values.get(id) {
        other.values.insert(id.into(), value.clone());
        keep_pairs(other, id);
    }
}
