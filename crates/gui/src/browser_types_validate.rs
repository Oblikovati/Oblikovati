// SPDX-License-Identifier: GPL-2.0-only
//! Identity and label validation helpers for `GuiModelBrowser` snapshots.

use super::{GuiBrowserFeature, GuiBrowserSketch, GuiModelBrowser};
use oblikovati_foundation::DatumFeatureId as FeatureId;

impl GuiModelBrowser {
    pub(crate) fn has_solid(&self, feature: FeatureId) -> bool {
        self.bodies.iter().any(|body| body.feature == feature)
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        self.validate_labels()?;
        self.validate_identities()?;
        if let Some(states) = &self.model_states {
            states.validate()?;
        }
        if let Some(views) = &self.part_design_views {
            views.validate()?;
        }
        for id in &self.selected_sketches {
            if !self.sketches.iter().any(|row| row.id == *id) {
                return Err(format!(
                    "browser selected sketch {id:?}: expected a current sketch row"
                ));
            }
        }
        for row in &self.sketches {
            row.validate(&self.features)?;
        }
        self.validate_blocks()?;
        self.validate_patterns()?;
        Ok(())
    }

    fn validate_patterns(&self) -> Result<(), String> {
        let mut identities: std::collections::BTreeSet<_> = self
            .block_instances
            .iter()
            .map(|instance| instance.id)
            .collect();
        for row in &self.rectangular_patterns {
            if row.pattern.id.0 == 0
                || row.ordinal == 0
                || !identities.insert(row.pattern.id)
                || !self.sketches.iter().any(|sketch| sketch.id == row.sketch)
            {
                return Err(format!(
                    "browser rectangular pattern {row:?}: expected a unique identity, positive ordinal and existing sketch"
                ));
            }
            let bad_text = match &row.spacing {
                Ok(values) => values.iter().any(|value| value.contains('\0')),
                Err(cause) => cause.contains('\0'),
            };
            if bad_text {
                return Err(format!(
                    "browser rectangular pattern {:?} spacing {:?}: expected text without NUL",
                    row.pattern.id, row.spacing
                ));
            }
        }
        Ok(())
    }

    fn validate_blocks(&self) -> Result<(), String> {
        let mut identities = std::collections::BTreeSet::new();
        for instance in &self.block_instances {
            if instance.id.0 == 0
                || instance.ordinal == 0
                || !identities.insert(instance.id)
                || !self
                    .sketches
                    .iter()
                    .any(|sketch| sketch.id == instance.sketch)
                || !self.block_definitions.contains(&instance.definition)
            {
                return Err(format!(
                    "browser block instance {instance:?}: expected a unique identity, existing sketch and definition, and positive ordinal"
                ));
            }
        }
        Ok(())
    }

    fn validate_labels(&self) -> Result<(), String> {
        for text in std::iter::once(&self.name)
            .chain(self.sketches.iter().map(|row| &row.name))
            .chain(self.features.iter().map(|row| &row.name))
            .chain(self.block_definitions.iter())
            .chain(
                self.model_states
                    .iter()
                    .flat_map(|states| states.list().iter().map(|row| &row.name)),
            )
        {
            if text.contains('\0') {
                return Err(format!("browser label {text:?}: expected text without NUL"));
            }
        }
        Ok(())
    }

    fn validate_identities(&self) -> Result<(), String> {
        let sketches: std::collections::BTreeSet<_> =
            self.sketches.iter().map(|row| row.id.0).collect();
        let features: std::collections::BTreeSet<_> =
            self.features.iter().map(|row| row.id.0).collect();
        if sketches.len() != self.sketches.len()
            || features.len() != self.features.len()
            || sketches.contains(&0)
            || features.contains(&0)
        {
            return Err(format!(
                "browser identities sketches={sketches:?}, features={features:?}: expected unique nonzero IDs within each namespace"
            ));
        }
        Ok(())
    }
}

impl GuiBrowserSketch {
    fn validate(&self, features: &[GuiBrowserFeature]) -> Result<(), String> {
        self.validate_consumer(features)?;
        let tooltip = match &self.inspection {
            Ok(summary) => &summary.plane,
            Err(cause) => cause,
        };
        if tooltip.contains('\0') {
            return Err(format!(
                "browser sketch {:?} inspection {tooltip:?}: expected text without NUL",
                self.id
            ));
        }
        Ok(())
    }

    fn validate_consumer(&self, features: &[GuiBrowserFeature]) -> Result<(), String> {
        if self
            .consumed_by
            .is_some_and(|owner| !features.iter().any(|feature| feature.id == owner))
        {
            return Err(format!(
                "browser sketch {:?}, owner {:?}: expected an owner in the current feature program",
                self.id, self.consumed_by
            ));
        }
        Ok(())
    }
}
