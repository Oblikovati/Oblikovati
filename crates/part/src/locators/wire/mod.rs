// SPDX-License-Identifier: GPL-2.0-only
//! The requests for the locators and for the checks of a model (#4405).
//!
//! A request becomes the options of the panel, and then the same function as in the window runs.

pub(crate) mod bodies;
mod cage_check;
mod contact;
mod contact_targets;
mod fields;
mod locator_report;
mod locator_requests;
mod model_check;
mod option_entry;
mod option_report;
mod option_table;
mod precision;

#[cfg(test)]
mod cage_check_tests;
#[cfg(test)]
mod contact_tests;
#[cfg(test)]
mod locator_tests;
#[cfg(test)]
mod model_check_tests;
#[cfg(test)]
mod precision_tests;

use super::LocatorOptions;
use crate::{PartDocument, eval::PartEvaluationService};
use oblikovati_api::wire::{
    METHOD_ANALYSIS_CONTACT, METHOD_FREEFORM_CHECK_CAGES, METHOD_LOCATORS_ADD,
    METHOD_LOCATORS_DELETE, METHOD_LOCATORS_EDIT, METHOD_LOCATORS_LIST,
    METHOD_SURFACES_GET_PATCH_PRECISION, METHOD_SURFACES_SET_PATCH_PRECISION,
};
use oblikovati_foundation::DomainError;

/// The reply to `method`, or nothing when it is not a request of this module.
pub(crate) fn try_dispatch_model_tools(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_ANALYSIS_CONTACT => contact::analyse_contact(doc, eval, json),
        METHOD_FREEFORM_CHECK_CAGES => cage_check::check_cages(doc, eval, json),
        METHOD_LOCATORS_ADD => locator_requests::add_requested_locator(doc, eval, json),
        METHOD_LOCATORS_DELETE => locator_requests::delete_requested_locators(doc, json),
        METHOD_LOCATORS_EDIT => locator_requests::edit_requested_locator(doc, eval, json),
        METHOD_LOCATORS_LIST => locator_requests::list_locators(doc, eval, json),
        METHOD_SURFACES_GET_PATCH_PRECISION => precision::read_precision(doc, eval, json),
        METHOD_SURFACES_SET_PATCH_PRECISION => precision::set_precision(doc, eval, json),
        _ => return None,
    })
}
