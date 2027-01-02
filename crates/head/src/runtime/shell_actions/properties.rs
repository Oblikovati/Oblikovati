// SPDX-License-Identifier: GPL-2.0-only
//! Properties that the user changes on a feature, on a body, and on the part (#4308).

use super::{WireRequest, unavailable};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::*;
use oblikovati_foundation::{DocumentId, DocumentKind, FeatureId};
use oblikovati_gui::{
    GuiBodyPhysical, GuiFeatureEdit, GuiModelBrowser, GuiPartAssetKind, GuiShellAction,
};
use oblikovati_workspace::DocumentFiles;

/// The physical values of one body. They are correct only for the generation that gave them.
pub(in crate::runtime) struct BodyMeasurement {
    document: DocumentId,
    generation: u64,
    body: i64,
    values: GuiBodyPhysical,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The actions of the property dialogs; `None` for each other action.
    pub(super) fn property_action(
        &mut self,
        action: &GuiShellAction,
    ) -> Option<Result<(), String>> {
        use GuiShellAction as A;
        Some(match action {
            A::OpenFeatureEdit(feature) => self.open_feature_row(feature.0),
            A::EditFeature { document, edit } => self.edit_feature(*document, edit),
            A::UpdateBodyProperties { document, body } => self.measure_body(*document, *body),
            A::AssignPartAsset { document, kind, id } => {
                self.assign_part_asset(*document, *kind, id)
            }
            _ => return self.body_appearance_action(action),
        })
    }

    fn body_appearance_action(&mut self, action: &GuiShellAction) -> Option<Result<(), String>> {
        use GuiShellAction as A;
        Some(match action {
            A::SetBodyAppearance {
                document,
                key,
                appearance,
            } => self.set_body_appearance(*document, key, appearance),
            A::OpenClearBodyAppearance { .. } => Err(no_clear(action)),
            _ => return None,
        })
    }

    fn open_feature_row(&mut self, feature: u64) -> Result<(), String> {
        if self.try_edit_analysis_browser_item(feature) {
            return Ok(());
        }
        let id = FeatureId::new(feature).map_err(|cause| cause.to_string())?;
        self.open_feature_edit(id)
    }

    /// The name and the suppression are one change for the user, thus one undo step.
    fn edit_feature(&mut self, document: u64, edit: &GuiFeatureEdit) -> Result<(), String> {
        self.require_active(document)?;
        refuse_unsupported(edit)?;
        let requests = self.feature_requests(edit)?;
        if requests.is_empty() {
            return Ok(());
        }
        self.run_as_one_step("Feature Properties", &requests)
    }

    fn feature_requests(&self, edit: &GuiFeatureEdit) -> Result<Vec<WireRequest>, String> {
        let id = edit.feature.0;
        let row = self.part_feature_row(id)?;
        let mut requests = Vec::new();
        if row.name != edit.name {
            let args = RenameFeatureArgs {
                id,
                name: edit.name.clone(),
            };
            requests.push(WireRequest::new(METHOD_FEATURES_RENAME, &args)?);
        }
        if row.suppressed != edit.always_suppressed {
            let args = SetFeatureSuppressedArgs {
                id,
                suppressed: edit.always_suppressed,
            };
            requests.push(WireRequest::new(METHOD_FEATURES_SET_SUPPRESSED, &args)?);
        }
        Ok(requests)
    }

    fn part_feature_row(&self, id: u64) -> Result<&oblikovati_gui::BrowserFeatureRow, String> {
        self.frame
            .browser_rows
            .iter()
            .find(|row| row.id.raw() == id)
            .ok_or_else(|| format!("feature {id}: expected a feature of the part"))
    }

    fn measure_body(&mut self, document: u64, body: i64) -> Result<(), String> {
        self.require_active(document)?;
        let args = BodyPhysicalPropertiesArgs {
            body_index: body,
            ..Default::default()
        };
        let reply = self.request_reply(&WireRequest::new(METHOD_BODY_PHYSICAL_PROPS, &args)?)?;
        let result = serde_json::from_slice(&reply)
            .map_err(|cause| format!("{METHOD_BODY_PHYSICAL_PROPS} reply: {cause}"))?;
        let active = self.workspace.active_document();
        self.frame.body_measurement = active.map(|active| BodyMeasurement {
            document: active.id(),
            generation: active.generation(),
            body,
            values: physical_text(&result),
        });
        Ok(())
    }

    /// Show the values of the last Update until the model changes.
    pub(in crate::runtime) fn apply_body_measurement(&self, browser: &mut GuiModelBrowser) {
        let active = self.workspace.active_document();
        let current = active.map(|document| (document.id(), document.generation()));
        let measured = self.frame.body_measurement.as_ref();
        let Some(measured) = measured.filter(|it| current == Some((it.document, it.generation)))
        else {
            return;
        };
        let bodies = browser.bodies.iter_mut();
        for body in bodies.chain(&mut browser.surface_bodies) {
            if body.index == measured.body {
                body.physical = Some(measured.values.clone());
            }
        }
    }

    fn assign_part_asset(
        &mut self,
        document: u64,
        kind: GuiPartAssetKind,
        id: &str,
    ) -> Result<(), String> {
        self.require_active(document)?;
        let request = match kind {
            GuiPartAssetKind::Material => {
                let args = AssignMaterialArgs {
                    body_key: String::new(),
                    material_id: id.into(),
                };
                WireRequest::new(METHOD_MODEL_ASSIGN_MATERIAL, &args)
            }
            GuiPartAssetKind::Appearance => appearance_request("part", "", id),
        };
        self.run_request(&request?)
    }

    /// The selected bodies get the appearance; without one, the full part gets it (#4429).
    pub(in crate::runtime) fn assign_document_appearance(
        &mut self,
        id: &str,
    ) -> Result<(), String> {
        let document = self.workspace.active_document();
        let kind = document.map(|document| document.kind());
        if kind != Some(DocumentKind::Part) {
            return Err(format!("Assign: expected a part, got {kind:?}"));
        }
        let bodies = self.build_frame_commands().selected_body_keys;
        if bodies.is_empty() {
            return self.run_request(&appearance_request("part", "", id)?);
        }
        let requests = bodies.iter().map(|key| appearance_request("body", key, id));
        let requests = requests.collect::<Result<Vec<_>, _>>()?;
        self.run_as_one_step("Assign Appearance", &requests)
    }

    fn set_body_appearance(
        &mut self,
        document: u64,
        key: &str,
        appearance: &str,
    ) -> Result<(), String> {
        self.require_active(document)?;
        if appearance.is_empty() {
            self.workspace.clear_body_appearance(key)?;
            return self.sync_display_from_workspace().map(|_| ());
        }
        self.run_request(&appearance_request("body", key, appearance)?)
    }
}

pub(super) fn appearance_request(scope: &str, key: &str, id: &str) -> Result<WireRequest, String> {
    let args = AssignAppearanceArgs {
        scope: scope.into(),
        key: key.into(),
        appearance_id: id.into(),
    };
    WireRequest::new(METHOD_MODEL_ASSIGN_APPEARANCE, &args)
}

/// The API assigns an appearance, and has no call that removes one.
fn no_clear(action: &impl std::fmt::Debug) -> String {
    let refusal = unavailable(action);
    format!("{refusal}: use Undo to remove an appearance")
}

/// A choice without a store must not look accepted.
fn refuse_unsupported(edit: &GuiFeatureEdit) -> Result<(), String> {
    let refused = [
        (edit.condition.is_some(), "Suppress If"),
        (edit.adaptive, "Adaptive"),
        (edit.appearance.is_some(), "Feature Appearance"),
    ];
    match refused.into_iter().find(|(chosen, _)| *chosen) {
        Some((_, name)) => Err(format!("{name} is not available in this version")),
        None => Ok(()),
    }
}

fn physical_text(result: &MassPropertiesResult) -> GuiBodyPhysical {
    let center = [
        result.centroid_x_mm,
        result.centroid_y_mm,
        result.centroid_z_mm,
    ];
    GuiBodyPhysical {
        mass: format!("{:.3} g", result.mass_g),
        area: format!("{:.3} mm^2", result.surface_area_mm2),
        volume: format!("{:.3} mm^3", result.volume_mm3),
        center: center.map(|value| format!("{value:.3} mm")),
    }
}
