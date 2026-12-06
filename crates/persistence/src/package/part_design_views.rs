// SPDX-License-Identifier: GPL-2.0-only
//! Transitional Strangler-Fig delegation to `oblikovati-part`.
use super::{DocumentPackage, PackageCodecError};
use oblikovati_model::{identity::RecipeIdAllocator, part_design_view::PartDesignViews};

impl DocumentPackage {
    pub fn restore_part_design_views(
        &self,
        ids: &mut RecipeIdAllocator,
    ) -> Result<Option<PartDesignViews>, PackageCodecError> {
        self.to_part_package().restore_part_design_views(ids)
    }
    pub fn with_part_design_views(
        &self,
        views: Option<&PartDesignViews>,
    ) -> Result<Self, PackageCodecError> {
        Ok(Self::from_part_package(
            self.to_part_package().with_part_design_views(views)?,
        ))
    }
}
