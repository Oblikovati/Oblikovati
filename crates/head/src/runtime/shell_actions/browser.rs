// SPDX-License-Identifier: GPL-2.0-only
//! Choices in the Model browser: visibility, choice, and deletion.

use super::{WireRequest, representations::model_state_request, unavailable};
use crate::runtime::{DesktopRuntime, model_selection::ClickMode};
use oblikovati_api::{
    types::{
        WORK_REF_CENTER, WORK_REF_X_AXIS, WORK_REF_XY_PLANE, WORK_REF_XZ_PLANE, WORK_REF_Y_AXIS,
        WORK_REF_YZ_PLANE, WORK_REF_Z_AXIS,
    },
    wire::*,
};
use oblikovati_command_core::OriginItem;
use oblikovati_foundation::{DatumFeatureId, DocumentSketchId};
use oblikovati_gui::{GuiBrowserChoice, GuiOccurrencePath};
use oblikovati_workspace::DocumentFiles;

type Request = Result<WireRequest, String>;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn run_browser_choice(
        &mut self,
        document: u64,
        choice: &GuiBrowserChoice,
    ) -> Result<(), String> {
        self.require_active(document)?;
        let request = model_state_request(choice)
            .or_else(|| visibility_request(choice))
            .or_else(|| scan_request(choice));
        if let Some(request) = request {
            return self.run_request(&request?);
        }
        if let Some(done) = self.run_component_choice(document, choice) {
            return done;
        }
        if let Some((path, request)) = occurrence_request(choice) {
            let id = self.occurrence_id(path)?;
            return self.run_request(&request(id)?);
        }
        if let Some(done) = self.run_design_view_choice(choice) {
            return done;
        }
        match choice {
            GuiBrowserChoice::DatumVisible { feature, visible } => {
                self.show_datum(*feature, *visible)
            }
            GuiBrowserChoice::ActivateIpartMember(member) => self.activate_ipart_member(*member),
            GuiBrowserChoice::BodyVisible { key, visible } => self.show_body(key, *visible),
            GuiBrowserChoice::DeleteItems { sketches, features } => {
                self.delete_browser_items(sketches, features)
            }
            GuiBrowserChoice::Body { key, toggle, .. } => self.choose_body(document, key, *toggle),
            GuiBrowserChoice::Origin(item) => {
                self.click_row(document, origin_reference(*item).into(), ClickMode::Replace)
            }
            GuiBrowserChoice::ToggleFeatureSelection(feature) => self.click_row(
                document,
                format!("feature:{}", feature.0),
                ClickMode::Toggle,
            ),
            GuiBrowserChoice::Root => {
                self.select_whole_document();
                Ok(())
            }
            GuiBrowserChoice::Occurrence(path) => {
                let item = format!("occurrence/{}", self.occurrence_id(path)?);
                self.click_row(document, item, ClickMode::Replace)
            }
            GuiBrowserChoice::OccurrenceOrigin { path, item } => {
                let component = self.occurrence_id(path)?;
                let item = format!("occurrence/{component}/{}", origin_reference(*item));
                self.click_row(document, item, ClickMode::Replace)
            }
            GuiBrowserChoice::Relationship { id, choice } => self.relationship_choice(*id, *choice),
            GuiBrowserChoice::AssemblyFeature { id, choice } => {
                self.assembly_feature_choice(*id, *choice)
            }
            GuiBrowserChoice::ComponentPattern { id, choice } => self.pattern_choice(*id, *choice),
            GuiBrowserChoice::Nothing => {
                self.clear_model_items();
                Ok(())
            }
            // Each right click asks to hide the dimensions, and none are shown.
            GuiBrowserChoice::ShowFeatureDimensions(None) => Ok(()),
            // The pointer crosses a row; there is no command to refuse.
            GuiBrowserChoice::HoverDatumFeature(_) => Ok(()),
            other => Err(unavailable(other)),
        }
    }

    fn show_datum(&mut self, feature: DatumFeatureId, visible: bool) -> Result<(), String> {
        let ref_ = self.datum_reference(feature)?;
        let args = SetWorkFeatureVisibleArgs { ref_, visible };
        self.run_request(&WireRequest::new(METHOD_WORK_FEATURES_SET_VISIBLE, &args)?)
    }

    /// The API text of a work feature, such as `plane/4`.
    fn datum_reference(&self, feature: DatumFeatureId) -> Result<String, String> {
        let rows = self.frame.projection.browser_features();
        let row = rows.iter().find(|row| row.id == feature);
        let kind = row.map(|row| row.kind);
        let prefix = match kind {
            Some("Work Plane") => "plane",
            Some("Work Axis") => "axis",
            Some("Work Point") => "point",
            other => {
                return Err(format!(
                    "feature {} of kind {other:?}: expected a work plane, axis, or point",
                    feature.0
                ));
            }
        };
        Ok(format!("{prefix}/{}", feature.0))
    }

    /// An assembly has only work features in the rows that can be deleted (#4428).
    fn feature_deletion(&self, feature: DatumFeatureId) -> Request {
        if self.is_active_part() {
            let args = FeatureRefArgs { id: feature.0 };
            return WireRequest::new(METHOD_FEATURES_DELETE, &args);
        }
        let args = DeleteWorkFeatureArgs {
            ref_: self.datum_reference(feature)?,
            retain_dependents: false,
        };
        WireRequest::new(METHOD_WORK_FEATURES_DELETE, &args)
    }

    /// Panels and the selection know a body by its number.
    fn choose_body(&mut self, document: u64, key: &str, toggle: bool) -> Result<(), String> {
        let index = self.body_index(key)?;
        let mode = if toggle {
            ClickMode::Toggle
        } else {
            ClickMode::Replace
        };
        self.click_row(document, format!("body/{index}"), mode)
    }

    fn body_index(&mut self, key: &str) -> Result<i64, String> {
        let bodies = self.active_body_rows()?;
        let body = bodies.iter().find(|body| body.key == key);
        let body = body.ok_or_else(|| format!("body {key:?}: expected a body of this part"))?;
        Ok(body.index)
    }

    fn show_body(&mut self, key: &str, visible: bool) -> Result<(), String> {
        let args = BodySetVisibleArgs {
            body_index: self.body_index(key)?,
            visible,
        };
        self.run_request(&WireRequest::new(METHOD_BODY_SET_VISIBLE, &args)?)
    }

    /// The path holds the ordinal of the component at each level.
    pub(super) fn occurrence_id(&mut self, path: &GuiOccurrencePath) -> Result<u64, String> {
        let list = WireRequest::without_arguments(METHOD_ASSEMBLY_OCCURRENCES);
        let reply = self.request_reply(&list)?;
        let reply: OccurrencesResult = decode(METHOD_ASSEMBLY_OCCURRENCES, &reply)?;
        let placed = reply.occurrences.unwrap_or_default();
        match path.as_slice() {
            [(_, _, ordinal)] => placed
                .get(*ordinal)
                .map(|row| row.id)
                .ok_or_else(|| format!("component {path:?}: expected one of {}", placed.len())),
            _ => Err(format!(
                "component {path:?}: expected a component of the open assembly; \
                 open its own assembly to change it"
            )),
        }
    }

    /// One deletion is one undo step.
    fn delete_browser_items(
        &mut self,
        sketches: &[DocumentSketchId],
        features: &[DatumFeatureId],
    ) -> Result<(), String> {
        let features: Vec<Request> = features
            .iter()
            .map(|id| self.feature_deletion(*id))
            .collect();
        let sketches = self.sketch_deletions(sketches);
        // A sketch can be deleted only after the features that use it.
        let requests = features
            .into_iter()
            .chain(sketches)
            .collect::<Result<Vec<_>, _>>()?;
        self.run_as_one_step("Delete", &requests)
    }
}

fn decode<T: serde::de::DeserializeOwned>(method: &str, reply: &[u8]) -> Result<T, String> {
    serde_json::from_slice(reply)
        .map_err(|cause| format!("{method} reply: expected its API result: {cause}"))
}

fn scan_request(choice: &GuiBrowserChoice) -> Option<Request> {
    Some(match choice {
        GuiBrowserChoice::ScanVisible { name, visible } => {
            let args = SetPointCloudVisibleArgs {
                name: name.clone(),
                visible: *visible,
            };
            WireRequest::new(METHOD_POINT_CLOUDS_SET_VISIBLE, &args)
        }
        GuiBrowserChoice::DeleteScan(name) => WireRequest::new(
            METHOD_POINT_CLOUDS_DELETE,
            &PointCloudNameArgs { name: name.clone() },
        ),
        _ => return None,
    })
}

fn visibility_request(choice: &GuiBrowserChoice) -> Option<Request> {
    let (ref_, visible) = match choice {
        GuiBrowserChoice::OriginVisible { item, visible } => {
            (origin_reference(*item).to_owned(), *visible)
        }
        _ => return None,
    };
    let args = SetWorkFeatureVisibleArgs { ref_, visible };
    Some(WireRequest::new(METHOD_WORK_FEATURES_SET_VISIBLE, &args))
}

/// The text of an origin item in a selection and in a request.
pub(in crate::runtime) fn origin_reference(item: OriginItem) -> &'static str {
    match item {
        OriginItem::YzPlane => WORK_REF_YZ_PLANE,
        OriginItem::XzPlane => WORK_REF_XZ_PLANE,
        OriginItem::XyPlane => WORK_REF_XY_PLANE,
        OriginItem::XAxis => WORK_REF_X_AXIS,
        OriginItem::YAxis => WORK_REF_Y_AXIS,
        OriginItem::ZAxis => WORK_REF_Z_AXIS,
        OriginItem::CenterPoint => WORK_REF_CENTER,
    }
}

type OccurrenceRequest = Box<dyn FnOnce(u64) -> Request>;

fn occurrence_request(
    choice: &GuiBrowserChoice,
) -> Option<(&GuiOccurrencePath, OccurrenceRequest)> {
    match choice {
        GuiBrowserChoice::SetOccurrenceStructure { path, structure } => {
            let structure = structure.clone();
            Some((
                path,
                Box::new(move |occurrence| {
                    let args = SetBOMStructureArgs {
                        occurrence,
                        structure,
                    };
                    WireRequest::new(METHOD_ASSEMBLY_SET_BOM_STRUCTURE, &args)
                }),
            ))
        }
        GuiBrowserChoice::SetOccurrenceVisible { path, visible } => {
            let visible = *visible;
            Some((
                path,
                Box::new(move |id| {
                    let args = SetVisibleOccurrenceArgs { id, visible };
                    WireRequest::new(METHOD_ASSEMBLY_SET_VISIBLE, &args)
                }),
            ))
        }
        _ => occurrence_state_request(choice),
    }
}

fn occurrence_state_request(
    choice: &GuiBrowserChoice,
) -> Option<(&GuiOccurrencePath, OccurrenceRequest)> {
    match choice {
        GuiBrowserChoice::SetOccurrenceEnabled { path, enabled } => {
            let enabled = Some(Box::new(*enabled));
            Some((
                path,
                Box::new(move |id| {
                    let args = SetOccurrenceStateArgs {
                        id,
                        enabled,
                        ..Default::default()
                    };
                    WireRequest::new(METHOD_ASSEMBLY_SET_OCCURRENCE_STATE, &args)
                }),
            ))
        }
        GuiBrowserChoice::SetOccurrenceGrounded { path, grounded } => {
            let grounded = *grounded;
            Some((
                path,
                Box::new(move |id| {
                    let args = GroundOccurrenceArgs { id, grounded };
                    WireRequest::new(METHOD_ASSEMBLY_GROUND, &args)
                }),
            ))
        }
        _ => None,
    }
}
