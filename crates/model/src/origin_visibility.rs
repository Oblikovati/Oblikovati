// SPDX-License-Identifier: GPL-2.0-only
//! Document-owned visibility for the seven built-in origin items.

/// A built-in origin item whose visibility belongs to one document.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum OriginItem {
    YzPlane,
    XzPlane,
    XyPlane,
    XAxis,
    YAxis,
    ZAxis,
    CenterPoint,
}

impl OriginItem {
    /// All origin items in model-browser order; example: `OriginItem::ALL[0]`.
    pub const ALL: [Self; 7] = [
        Self::YzPlane,
        Self::XzPlane,
        Self::XyPlane,
        Self::XAxis,
        Self::YAxis,
        Self::ZAxis,
        Self::CenterPoint,
    ];

    /// Return the model-browser label; example: `OriginItem::XAxis.label()` is `"X Axis"`.
    pub const fn label(self) -> &'static str {
        match self {
            Self::YzPlane => "YZ Plane",
            Self::XzPlane => "XZ Plane",
            Self::XyPlane => "XY Plane",
            Self::XAxis => "X Axis",
            Self::YAxis => "Y Axis",
            Self::ZAxis => "Z Axis",
            Self::CenterPoint => "Center Point",
        }
    }
}

/// Visibility overrides for built-in origin items; defaults are all hidden.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OriginVisibility(std::collections::BTreeSet<OriginItem>);

impl OriginVisibility {
    /// Read one item's state; example: `visibility.is_visible(OriginItem::XyPlane)`.
    pub fn is_visible(&self, item: OriginItem) -> bool {
        self.0.contains(&item)
    }

    /// Change one item and return whether it changed; example: `visibility.set(OriginItem::XAxis, true)`.
    pub fn set(&mut self, item: OriginItem, visible: bool) -> bool {
        if visible {
            self.0.insert(item)
        } else {
            self.0.remove(&item)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origin_items_are_independent_and_changes_are_idempotent() {
        let mut state = OriginVisibility::default();
        for item in OriginItem::ALL {
            assert!(!state.is_visible(item));
            assert!(state.set(item, true));
            assert!(!state.set(item, true));
        }
        assert!(state.set(OriginItem::XAxis, false));
        assert!(!state.is_visible(OriginItem::XAxis));
        assert!(state.is_visible(OriginItem::YAxis));
        assert!(!state.set(OriginItem::XAxis, false));
    }

    #[test]
    fn every_origin_item_has_a_distinct_label() {
        let labels: std::collections::BTreeSet<_> =
            OriginItem::ALL.into_iter().map(OriginItem::label).collect();
        assert_eq!(labels.len(), OriginItem::ALL.len());
        assert_eq!(OriginItem::XAxis.label(), "X Axis");
    }

    #[test]
    fn origin_visibility_is_document_history_and_reverses() {
        use crate::{
            history::{DocumentEditHistory, DocumentSnapshot},
            identity::RecipeIdAllocator,
            parameter::ParameterCollection,
            units::UnitsOfMeasure,
        };
        let mut history = DocumentEditHistory::new(
            DocumentSnapshot {
                assembly: None,
                drawing: None,
                model_states: None,
                ipart_factory: None,
                body_names: Default::default(),
                origin_visibility: Default::default(),
                export_objects: Default::default(),
                design_views: Default::default(),
                part_design_views: None,
                sketch_settings: None,
                parameters: ParameterCollection::new(UnitsOfMeasure::default()),
                properties: Default::default(),
                assets: Default::default(),
                work_geometry: Default::default(),
                sketches: Default::default(),
                attachments: Default::default(),
                resources: Default::default(),
                interests: Default::default(),
                attributes: Default::default(),
            },
            RecipeIdAllocator::default(),
        )
        .unwrap();
        let before = history.snapshot().clone();
        let transaction = history.begin("Show origin plane").unwrap();
        history
            .edit(&transaction, |snapshot, _| -> Result<(), ()> {
                snapshot.origin_visibility.set(OriginItem::XyPlane, true);
                Ok(())
            })
            .unwrap();
        history.commit(&transaction, true).unwrap();
        assert!(!before.same_metadata_recipe(history.snapshot()));
        assert!(
            history
                .snapshot()
                .origin_visibility
                .is_visible(OriginItem::XyPlane)
        );
        history.undo().unwrap();
        assert!(
            !history
                .snapshot()
                .origin_visibility
                .is_visible(OriginItem::XyPlane)
        );
        history.redo().unwrap();
        assert!(
            history
                .snapshot()
                .origin_visibility
                .is_visible(OriginItem::XyPlane)
        );
    }
}
