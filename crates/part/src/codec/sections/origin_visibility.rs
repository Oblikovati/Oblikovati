// SPDX-License-Identifier: GPL-2.0-only
//! Persist origin visibility without changing other document sections.
use super::*;
use crate::origin_visibility::{OriginItem, OriginVisibility};

impl DocumentPackage {
    /// Restore origin display state; example: `package.restore_origin_visibility()?`.
    pub fn restore_origin_visibility(&self) -> Result<OriginVisibility, PackageCodecError> {
        let mut visibility = OriginVisibility::default();
        let Some(section) = self.root().get("originVisibility") else {
            return Ok(visibility);
        };
        if section.is_null() {
            return Ok(visibility);
        }
        let entries = section
            .as_mapping()
            .ok_or_else(|| invalid("originVisibility", section))?;
        for (key, value) in entries {
            let item = parse_item(key)?;
            let visible = value
                .as_bool()
                .ok_or_else(|| invalid("origin visibility", value))?;
            visibility.set(item, visible);
        }
        Ok(visibility)
    }

    /// Capture origin display state; example: `package.with_origin_visibility(&visibility)?`.
    pub fn with_origin_visibility(
        &self,
        visibility: &OriginVisibility,
    ) -> Result<Self, PackageCodecError> {
        if &self.restore_origin_visibility()? == visibility {
            return Ok(self.clone());
        }
        let mut candidate = self.clone();
        let mut entries = Mapping::new();
        for item in OriginItem::ALL {
            entries.insert(item_name(item).into(), visibility.is_visible(item).into());
        }
        candidate
            .root_mut()
            .insert("originVisibility".into(), Value::Mapping(entries));
        Ok(candidate)
    }
}

pub(super) fn item_name(item: OriginItem) -> &'static str {
    match item {
        OriginItem::YzPlane => "yzPlane",
        OriginItem::XzPlane => "xzPlane",
        OriginItem::XyPlane => "xyPlane",
        OriginItem::XAxis => "xAxis",
        OriginItem::YAxis => "yAxis",
        OriginItem::ZAxis => "zAxis",
        OriginItem::CenterPoint => "centerPoint",
    }
}
pub(super) fn parse_item(key: &Value) -> Result<OriginItem, PackageCodecError> {
    OriginItem::ALL
        .into_iter()
        .find(|item| key.as_str() == Some(item_name(*item)))
        .ok_or_else(|| invalid("origin visibility key", key))
}
fn invalid(field: &str, value: &Value) -> PackageCodecError {
    PackageCodecError(format!(
        "{field} {value:?}: expected a known origin item with a boolean visibility"
    ))
}
