// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI state and action types for Place feature from Content Center.
use crate::{GuiAuthoringContext, GuiCommandState};
use oblikovati_api::types::DOCUMENT_PART;

/// One category in the active project's Content Center library catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiContentCenterCategory {
    pub id: String,
    pub name: String,
}

/// One feature family in the active project's Content Center library catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiContentCenterFamily {
    pub id: String,
    pub name: String,
    pub category_id: String,
}

/// Active project's Content Center catalog snapshot passed to the placement dialog.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiContentCenterCatalog {
    pub libraries: Vec<String>,
    pub categories: Vec<GuiContentCenterCategory>,
    pub families: Vec<GuiContentCenterFamily>,
}

impl GuiContentCenterCatalog {
    /// True when no Content Center libraries, categories, or feature families are available.
    /// Example: `assert!(GuiContentCenterCatalog::default().is_empty());`.
    pub fn is_empty(&self) -> bool {
        self.libraries.is_empty() && self.categories.is_empty() && self.families.is_empty()
    }

    /// Return the number of categories available in the catalog.
    /// Example: `assert_eq!(GuiContentCenterCatalog::default().category_count(), 0);`.
    pub fn category_count(&self) -> usize {
        self.categories.len()
    }

    /// Filter catalog families by query text and optional category selection.
    /// Example: `catalog.matching_families(GuiContentCenterLookFor::Families, "", &[])`.
    pub fn matching_families<'a>(
        &'a self,
        look_for: GuiContentCenterLookFor,
        query: &str,
        selected_categories: &[String],
    ) -> Vec<&'a GuiContentCenterFamily> {
        let needle = query.trim().to_ascii_lowercase();
        self.families
            .iter()
            .filter(|family| {
                selected_categories.is_empty()
                    || selected_categories
                        .iter()
                        .any(|id| id == &family.category_id)
            })
            .filter(|family| matches_query(self, family, look_for, &needle))
            .collect()
    }
}

fn matches_query(
    catalog: &GuiContentCenterCatalog,
    family: &GuiContentCenterFamily,
    look_for: GuiContentCenterLookFor,
    needle: &str,
) -> bool {
    if needle.is_empty() {
        return true;
    }
    let family_match = family.name.to_ascii_lowercase().contains(needle);
    let category_match = catalog
        .categories
        .iter()
        .find(|category| category.id == family.category_id)
        .is_some_and(|category| category.name.to_ascii_lowercase().contains(needle));
    match look_for {
        GuiContentCenterLookFor::Families => family_match,
        GuiContentCenterLookFor::Categories => category_match,
        GuiContentCenterLookFor::All => family_match || category_match,
    }
}

/// Target scope selector for Content Center Quick Search and Advanced Search.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiContentCenterLookFor {
    #[default]
    Families,
    Categories,
    All,
}

impl GuiContentCenterLookFor {
    pub const ALL: [Self; 3] = [Self::Families, Self::Categories, Self::All];

    /// Display label for the Look For combo box.
    /// Example: `assert_eq!(GuiContentCenterLookFor::Families.label(), "Families");`.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Families => "Families",
            Self::Categories => "Categories",
            Self::All => "All",
        }
    }
}

/// Shell actions dispatched by the Manage > Insert > Feature Content Center command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiContentCenterAction {
    Open,
    Clear,
}

impl GuiContentCenterAction {
    /// True when the active part document can open the Content Center Feature placement window.
    pub(crate) fn enabled(&self, state: &GuiCommandState) -> bool {
        match self {
            Self::Clear => true,
            Self::Open => {
                !state.transaction_open
                    && state.authoring == GuiAuthoringContext::Part
                    && state.document_type == Some(DOCUMENT_PART)
                    && state.document.is_some()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_catalog_reports_zero_categories_and_no_matches() {
        let catalog = GuiContentCenterCatalog::default();
        assert!(catalog.is_empty());
        assert_eq!(catalog.category_count(), 0);
        assert!(
            catalog
                .matching_families(GuiContentCenterLookFor::Families, "", &[])
                .is_empty()
        );
    }

    #[test]
    fn open_action_requires_part_document_outside_transaction() {
        let mut state = GuiCommandState::default();
        assert!(!GuiContentCenterAction::Open.enabled(&state));
        assert!(GuiContentCenterAction::Clear.enabled(&state));

        state.document = Some(1);
        state.document_type = Some(DOCUMENT_PART);
        state.authoring = GuiAuthoringContext::Part;
        assert!(GuiContentCenterAction::Open.enabled(&state));

        state.transaction_open = true;
        assert!(!GuiContentCenterAction::Open.enabled(&state));
    }
}
