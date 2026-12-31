// SPDX-License-Identifier: GPL-2.0-only
//! The origin planes and axes that keep a constant size in the view (#4432).
//!
//! An item follows the model by default, and a file without the section has only such items.
use super::origin_visibility::{item_name, parse_item};
use super::*;
use crate::origin_visibility::OriginItem;
use std::collections::BTreeSet;

const SECTION: &str = "originFixedSize";

impl DocumentPackage {
    /// Read the origin planes and axes with a constant size; example: `package.restore_origin_sizes()?`.
    pub fn restore_origin_sizes(&self) -> Result<BTreeSet<OriginItem>, PackageCodecError> {
        let section = self.root().get(SECTION).filter(|it| !it.is_null());
        let Some(section) = section else {
            return Ok(BTreeSet::new());
        };
        let rows = section.as_sequence().ok_or_else(|| {
            PackageCodecError(format!(
                "{SECTION} {section:?}: expected a list of origin items"
            ))
        })?;
        rows.iter().map(parse_item).collect()
    }

    /// Write the origin planes and axes with a constant size; example: `package.with_origin_sizes(&fixed)?`.
    pub fn with_origin_sizes(
        &self,
        fixed: &BTreeSet<OriginItem>,
    ) -> Result<Self, PackageCodecError> {
        if &self.restore_origin_sizes()? == fixed {
            return Ok(self.clone());
        }
        let mut candidate = self.clone();
        let names = fixed.iter().map(|item| Value::from(item_name(*item)));
        let names = Value::Sequence(names.collect());
        candidate.root_mut().insert(SECTION.into(), names);
        Ok(candidate)
    }
}
