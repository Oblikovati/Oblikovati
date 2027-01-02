// SPDX-License-Identifier: GPL-2.0-only
//! The methods for surfaces, bodies and collections that came with contract 0.174.0 and that no
//! host serves yet (#4405). A method goes out of this table when a host serves it.

use oblikovati_api::wire::*;

const NO_ROUTE: &str = "a route from a request to the tool that only the window has now";
const NO_FUNCTION: &str = "a function of the modeler that does not exist yet";

/// The tools that the user has in the window, and an add-in does not.
const ONLY_IN_THE_WINDOW: &[&str] = &[
    METHOD_ANALYSIS_CHECK_MODEL,
    METHOD_ANALYSIS_CONTACT,
    METHOD_COLLECTION_FOLDERS_CREATE,
    METHOD_COLLECTION_FOLDERS_DELETE,
    METHOD_COLLECTION_FOLDERS_LIST,
    METHOD_COLLECTION_FOLDERS_MOVE,
    METHOD_COLLECTION_FOLDERS_SET_PROPERTIES,
    METHOD_CONSTRUCTION_PLANE_GET,
    METHOD_CONSTRUCTION_PLANE_SET,
    METHOD_FREEFORM_CHECK_CAGES,
    METHOD_LIGHTING_DELETE_LIGHT,
    METHOD_LOCATORS_ADD,
    METHOD_LOCATORS_DELETE,
    METHOD_LOCATORS_EDIT,
    METHOD_LOCATORS_LIST,
    METHOD_OBJECT_TRANSFORMS_SET,
    METHOD_SELECTION_SETS_CREATE,
    METHOD_SELECTION_SETS_DELETE,
    METHOD_SELECTION_SETS_DUPLICATE,
    METHOD_SELECTION_SETS_LIST,
    METHOD_SELECTION_SETS_SELECT,
    METHOD_SELECTION_SETS_SET_EXCLUSIVE,
    METHOD_SELECTION_SETS_SET_MEMBERS,
    METHOD_SURFACES_GET_PATCH_PRECISION,
    METHOD_SURFACES_SET_PATCH_PRECISION,
];

const NOT_MADE: &[&str] = &[
    METHOD_BLEND_CURVE_POINT_AT,
    METHOD_BODY_KEYS,
    METHOD_BODY_OWNERS,
    METHOD_DOCUMENT_GET_MODELING_SETTINGS,
    METHOD_DOCUMENT_SET_MODELING_SETTINGS,
    METHOD_FREEFORM_SET_CAGE_VISIBLE,
    METHOD_SURFACES_GET_VISUAL_ORIENTATION,
    METHOD_SURFACES_SET_VISUAL_ORIENTATION,
    METHOD_WORK_FEATURES_EDIT,
];

/// The part that `method` needs, or nothing when this table does not have the method.
pub(super) fn missing_part(method: &str) -> Option<&'static str> {
    if ONLY_IN_THE_WINDOW.contains(&method) {
        return Some(NO_ROUTE);
    }
    NOT_MADE.contains(&method).then_some(NO_FUNCTION)
}

#[cfg(test)]
#[path = "unsupported_surfacing_tests.rs"]
mod tests;
