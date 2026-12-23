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

/// Check the values of the display group and of the save group.
///
/// # Errors
/// Returns the name, the value, and the values that the application supports.
pub(crate) fn check_option_values(
    display: Option<&DisplayOptionsView>,
    save: Option<&SaveOptionsView>,
) -> Result<(), Error> {
    if let Some(display) = display {
        let size = display.cube_size_px;
        within(
            "cubeSizePx",
            size,
            size == 0 || CUBE_SIZES.contains(&size),
            "0 or 60 to 400",
        )?;
        let corner = display.cube_corner;
        within("cubeCorner", corner, (0..4).contains(&corner), "0 to 3")?;
        let opacity = display.cube_inactive_opacity;
        within(
            "cubeInactiveOpacity",
            opacity,
            (0.0..=1.0).contains(&opacity),
            "0 to 1",
        )?;
    }
    if let Some(save) = save {
        let count = save.old_versions_to_keep;
        let known = (0..=MOST_OLD_VERSIONS).contains(&count);
        within("oldVersionsToKeep", count, known, "0 to 100")?;
        let none = save.thumbnail == THUMBNAIL_NONE;
        within(
            "thumbnail",
            save.thumbnail.0,
            none,
            "none; the picture comes from the Preview page",
        )?;
    }
    Ok(())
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
