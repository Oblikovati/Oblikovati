// SPDX-License-Identifier: GPL-2.0-only
//! Persist part view recipes without changing unrelated document sections (#4118).
use super::*;
use crate::design_view::PartDesignViews;
use crate::identity::RecipeIdAllocator;
use oblikovati_api::contract::PartDesignView as _;
use oblikovati_api::types::DOCUMENT_PART;

const SECTION: &str = "partDesignViews";

impl DocumentPackage {
    /// Restore part views, including names from a legacy part without view recipes.
    /// Example: `package.restore_part_design_views(&mut ids)?` before adopting the document.
    pub fn restore_part_design_views(
        &self,
        ids: &mut RecipeIdAllocator,
    ) -> Result<Option<PartDesignViews>, PackageCodecError> {
        if self.manifest().document_type != DOCUMENT_PART.0 {
            return self.reject_nonpart_view_section();
        }
        let Some(section) = self.root().get(SECTION) else {
            return self.migrate_legacy_part_view_names(ids).map(Some);
        };
        let legacy = self.restore_design_views()?;
        if !legacy.is_empty() {
            return Err(PackageCodecError(format!(
                "legacy designViews {legacy:?} with {SECTION}: expected one part view source"
            )));
        }
        decode_part_views(section).map(Some)
    }

    fn reject_nonpart_view_section(&self) -> Result<Option<PartDesignViews>, PackageCodecError> {
        if self.root().contains_key(SECTION) {
            return Err(PackageCodecError(format!(
                "document type {} with {SECTION}: expected a part document",
                self.manifest().document_type
            )));
        }
        Ok(None)
    }

    fn migrate_legacy_part_view_names(
        &self,
        ids: &mut RecipeIdAllocator,
    ) -> Result<PartDesignViews, PackageCodecError> {
        let mut views = PartDesignViews::default();
        let mut seen = std::collections::BTreeSet::new();
        for name in self.restore_design_views()? {
            if !seen.insert(name.clone()) {
                return Err(PackageCodecError(format!(
                    "legacy part view name {name:?}: expected unique names"
                )));
            }
            if !views.list().iter().any(|view| view.name() == name) {
                let id = allocate_view_id(ids)?;
                views.copy(1, id, &name).map_err(PackageCodecError)?;
            }
        }
        Ok(views)
    }

    /// Store validated part views and remove their legacy name-only section.
    /// Example: `package.with_part_design_views(Some(&views))?` when saving a part.
    pub fn with_part_design_views(
        &self,
        views: Option<&PartDesignViews>,
    ) -> Result<Self, PackageCodecError> {
        if self.manifest().document_type != DOCUMENT_PART.0 {
            return self.with_nonpart_views(views);
        }
        let Some(views) = views else {
            return self.with_absent_part_views();
        };
        self.restore_part_design_views(&mut RecipeIdAllocator::default())?;
        views.validate().map_err(PackageCodecError)?;
        let encoded = encode_part_views(views)?;
        let mut candidate = self.clone();
        candidate.root_mut().insert(SECTION.into(), encoded);
        candidate.root_mut().remove("designViews");
        Ok(candidate)
    }

    fn with_nonpart_views(
        &self,
        views: Option<&PartDesignViews>,
    ) -> Result<Self, PackageCodecError> {
        if views.is_some() {
            return Err(PackageCodecError(format!(
                "document type {} with part views: expected a part document",
                self.manifest().document_type
            )));
        }
        self.reject_nonpart_view_section()?;
        Ok(self.clone())
    }

    fn with_absent_part_views(&self) -> Result<Self, PackageCodecError> {
        if self.root().contains_key(SECTION) {
            return Err(PackageCodecError(
                "part views None: expected retained part view recipes".into(),
            ));
        }
        Ok(self.clone())
    }
}

fn decode_part_views(section: &serde_yaml_ng::Value) -> Result<PartDesignViews, PackageCodecError> {
    let views: PartDesignViews = serde_yaml_ng::from_value(section.clone()).map_err(|cause| {
        PackageCodecError(format!(
            "{SECTION} {section:?}: expected a part view recipe: {cause}"
        ))
    })?;
    views.validate().map_err(PackageCodecError)?;
    Ok(views)
}

fn encode_part_views(views: &PartDesignViews) -> Result<serde_yaml_ng::Value, PackageCodecError> {
    serde_yaml_ng::to_value(views).map_err(|cause| {
        PackageCodecError(format!(
            "part views {views:?}: expected serializable recipes: {cause}"
        ))
    })
}

fn allocate_view_id(ids: &mut RecipeIdAllocator) -> Result<u64, PackageCodecError> {
    loop {
        let id = ids
            .allocate()
            .map_err(|cause| PackageCodecError(cause.to_string()))?;
        if id > 5 {
            return Ok(id);
        }
    }
}

#[cfg(test)]
#[path = "part_design_views_tests.rs"]
mod tests;
