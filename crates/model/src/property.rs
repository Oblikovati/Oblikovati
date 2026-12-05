// SPDX-License-Identifier: GPL-2.0-only
//! Strangler re-exports of document property types moved to `oblikovati-foundation`,
//! plus parameter-exposure extension methods retained on `oblikovati-model`.

mod exposure;

pub use exposure::DocumentPropertyExposure;
pub use oblikovati_foundation::{
    DESIGN_TRACKING, DOCUMENT_SUMMARY, DocumentProperties, DocumentProperty, DocumentPropertySet,
    PropertyError, SUMMARY_INFORMATION, USER_DEFINED,
};
