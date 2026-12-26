// SPDX-License-Identifier: GPL-2.0-only
//! A setter must not accept an option that nothing reads (#4394).

use oblikovati_api::{
    Error,
    types::THUMBNAIL_NONE,
    wire::{DisplayOptionsView, SaveOptionsView},
};
use serde::Serialize;
use serde_json::{Map, Value};

/// Refuse a request that changes an option outside of `used`. A client can send back the values
/// that it got, thus only a change counts.
///
/// # Errors
/// Returns the name, the wanted value, and the value that stays.
pub(super) fn refuse_unused_changes<T: Serialize>(
    method: &str,
    (now, wanted): (&T, &T),
    used: &[&str],
) -> Result<(), Error> {
    let [now, wanted] = [fields(now)?, fields(wanted)?];
    let names = now.keys().chain(wanted.keys());
    let mut unused = names.filter(|name| !used.contains(&name.as_str()));
    let Some(name) = unused.find(|name| now.get(*name) != wanted.get(*name)) else {
        return Ok(());
    };
    let text = |fields: &Map<String, Value>| fields.get(name).unwrap_or(&Value::Null).to_string();
    Err(Error(format!(
        "{method}: {name} {}: expected {}; the application does not use this option yet",
        text(&wanted),
        text(&now)
    )))
}

fn fields<T: Serialize>(view: &T) -> Result<Map<String, Value>, Error> {
    match serde_json::to_value(view) {
        Ok(Value::Object(fields)) => Ok(fields),
        other => Err(Error(format!("options {other:?}: expected a JSON object"))),
    }
}

/// The side of the orientation control in pixels. Zero means the usual size.
const CUBE_SIZES: std::ops::RangeInclusive<i64> = 60..=400;
const MOST_OLD_VERSIONS: i64 = 100;

/// Check the values of the display group.
///
/// # Errors
/// Returns the name, the value, and the values that the application supports.
pub(crate) fn check_display_values(display: &DisplayOptionsView) -> Result<(), Error> {
    let size = display.cube_size_px;
    let is_size = size == 0 || CUBE_SIZES.contains(&size);
    within("cubeSizePx", size, is_size, "0 or 60 to 400")?;
    let corner = display.cube_corner;
    within("cubeCorner", corner, (0..4).contains(&corner), "0 to 3")?;
    let opacity = display.cube_inactive_opacity;
    let is_part = (0.0..=1.0).contains(&opacity);
    within("cubeInactiveOpacity", opacity, is_part, "0 to 1")
}

/// Check the values of the save group.
///
/// # Errors
/// Returns the name, the value, and the values that the application supports.
pub(crate) fn check_save_values(save: &SaveOptionsView) -> Result<(), Error> {
    let count = save.old_versions_to_keep;
    let is_count = (0..=MOST_OLD_VERSIONS).contains(&count);
    within("oldVersionsToKeep", count, is_count, "0 to 100")?;
    let is_none = save.thumbnail == THUMBNAIL_NONE;
    let expected = "none; the picture comes from the Preview page";
    within("thumbnail", save.thumbnail.0, is_none, expected)
}

fn within(
    name: &str,
    value: impl std::fmt::Display,
    correct: bool,
    expected: &str,
) -> Result<(), Error> {
    match correct {
        true => Ok(()),
        false => Err(Error(format!("{name} {value}: expected {expected}"))),
    }
}
