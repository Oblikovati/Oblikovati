// SPDX-License-Identifier: GPL-2.0-only
//! Transitional Strangler-Fig delegation to `oblikovati-part`.
use super::{DocumentPackage, PackageCodecError};

impl DocumentPackage {
    pub fn body_display_metadata(
        &self,
        key: &str,
    ) -> Result<(Option<&str>, Option<&str>), PackageCodecError> {
        let root = self.root();
        Ok((
            body_text(root, "bodyNames", key)?,
            body_text(root, "bodyColorStyles", key)?,
        ))
    }
}

fn body_text<'a>(
    root: &'a serde_yaml_ng::Mapping,
    section: &str,
    key: &str,
) -> Result<Option<&'a str>, PackageCodecError> {
    let Some(value) = root.get(section).and_then(|section| section.get(key)) else {
        return Ok(None);
    };
    if value.is_null() {
        return Ok(None);
    }
    let text = value.as_str().ok_or_else(|| {
        PackageCodecError(format!(
            "{section} reference {key:?}, value {value:?}: expected body display text"
        ))
    })?;
    Ok((!text.is_empty()).then_some(text))
}
