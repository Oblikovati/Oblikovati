// SPDX-License-Identifier: GPL-2.0-only
//! Wire methods of the API contract that this application cannot do yet. A call gets an error that
//! names the missing part. It never gets an invented result.

use oblikovati_api::{Error, wire::*};

const NO_FLAT_PATTERN: &str = "sheet-metal features and a flat-pattern solver";
const NO_STYLE_LIBRARY: &str = "a reader for style library files";
const NO_WIRE_OFFSET: &str = "an offset of the connected edges of a planar wire";
const NO_DYNAMIC_SECTION: &str =
    "a section plane that cuts the shown surfaces and moves with its handle";
const NO_OBJECT_TRANSFORMS: &str = "a stored transform for each surface object";
const NO_WEB_VIEW: &str = "a window that can show a web page; `help.registerContext` and \
                           `help.display` open a page in the web browser";
const NO_SCRIPT_ENGINE: &str = "a host with a script engine, such as the desktop application";

/// Return the refusal of `method`, or `None` when the method is not a known gap.
pub(super) fn refuse(method: &str) -> Option<Error> {
    let missing = missing_part(method)?;
    Some(Error(format!(
        "{method}: not supported yet: this operation needs {missing}"
    )))
}

fn missing_part(method: &str) -> Option<&'static str> {
    if method == METHOD_SHEET_METAL_UNFOLD || method.starts_with("flatPattern.") {
        return Some(NO_FLAT_PATTERN);
    }
    if method == METHOD_DIALOGS_SHOW_WEB_DIALOG
        || method == METHOD_DIALOGS_CLOSE_WEB_DIALOG
        || method == METHOD_DIALOGS_LIST_WEB_VIEWS
    {
        return Some(NO_WEB_VIEW);
    }
    match method {
        METHOD_STYLES_IMPORT_LIBRARY => Some(NO_STYLE_LIBRARY),
        METHOD_WIRE_OFFSET_PLANAR => Some(NO_WIRE_OFFSET),
        METHOD_SCRIPT_RUN => Some(NO_SCRIPT_ENGINE),
        METHOD_OBJECT_TRANSFORMS_GET => Some(NO_OBJECT_TRANSFORMS),
        _ if method.starts_with("dynamicSection.") => Some(NO_DYNAMIC_SECTION),
        _ => None,
    }
}
