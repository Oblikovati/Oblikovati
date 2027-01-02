// SPDX-License-Identifier: GPL-2.0-only
//! Choices in the Model browser: visibility, choice, and deletion.

use super::{WireRequest, representations::model_state_request, unavailable};
use crate::runtime::{
    DesktopRuntime,
    document_projection::hidden_datums::datum_prefix,
    model_selection::{ClickMode, tool_clicks::ToolPick},
};
use oblikovati_api::wire::*;
use oblikovati_command_core::OriginItem;
use oblikovati_foundation::{DatumFeatureId, DocumentSketchId};
use oblikovati_gui::{GuiBrowserChoice, GuiOccurrencePath};
use oblikovati_workspace::DocumentFiles;

/// The undo step of a deletion.
pub(super) const DELETE: &str = "Delete";

type Request = Result<WireRequest, String>;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn run_browser_choice(
        &mut self,
        document: u64,
        choice: &GuiBrowserChoice,
    ) -> Result<(), String> {
        self.require_active(document)?;
        if let GuiBrowserChoice::EditSketchPattern(id) = choice {
            return self.edit_sketch_pattern(*id);
        }
        let delegated = self.curve_choice(choice);
        let delegated = delegated.or_else(|| self.take_pick_for_open_tool(ToolPick::Row(choice)));
        let delegated = delegated.or_else(|| self.locator_choice(choice));
        let delegated = delegated.or_else(|| self.camera_choice(choice));
        let delegated = delegated.or_else(|| self.block_choice(choice));
        let delegated = delegated.or_else(|| self.try_delegated_browser_choice(document, choice));
        if let Some(done) = delegated {
            return done;
        }
        self.run_direct_browser_choice(document, choice)
    }

    fn curve_choice(&mut self, choice: &GuiBrowserChoice) -> Option<Result<(), String>> {
        match choice {
            GuiBrowserChoice::EditEquationCurve(id) => Some(self.edit_equation_curve(*id)),
            GuiBrowserChoice::SpatialCurve(id) => Some(self.select_spatial_curve(*id)),
            _ => None,
        }
    }

    fn try_delegated_browser_choice(
        &mut self,
        document: u64,
        choice: &GuiBrowserChoice,
    ) -> Option<Result<(), String>> {
        if let Some(req) = simple_browser_request(choice) {
            return Some(req.and_then(|r| self.run_request(&r)));
        }
        if let Some(done) = self.run_component_choice(document, choice) {
            return Some(done);
        }
        if let Some((path, req)) = occurrence_request(choice) {
            let id = self.occurrence_id(path);
            return Some(id.and_then(|id| self.run_request(&req(id)?)));
        }
        self.run_design_view_choice(choice)
            .or_else(|| self.group_choice(choice))
            .or_else(|| self.layer_choice(choice))
    }

    fn run_direct_browser_choice(
        &mut self,
        document: u64,
        choice: &GuiBrowserChoice,
    ) -> Result<(), String> {
        use GuiBrowserChoice as C;
        match choice {
            C::DatumVisible { feature, visible } => self.show_datum(*feature, *visible),
            C::PlaneAutoResize { .. } | C::PlaneGrounded { .. } => self.run_plane_choice(choice),
            C::OriginAutoResize { item, automatic } => {
                let changed = self.workspace.set_origin_auto_resize(*item, *automatic);
                changed.map_err(|cause| cause.to_string())
            }
            C::ActivateIpartMember(m) => self.activate_ipart_member(*m),
            C::BodyVisible { key, visible } => self.show_body(key, *visible),
            C::DeleteItems { sketches, features } => self.delete_rows(sketches, features),
            _ => self.run_selection_browser_choice(document, choice),
        }
    }

    fn run_plane_choice(&mut self, choice: &GuiBrowserChoice) -> Result<(), String> {
        use GuiBrowserChoice as C;
        let resized = |automatic: bool| RedefineWorkPlaneArgs {
            auto_resize: Some(Box::new(automatic)),
            ..Default::default()
        };
        let (plane, change) = match choice {
            C::PlaneAutoResize { feature, automatic } => {
                (self.datum_reference(*feature)?, resized(*automatic))
            }
            C::PlaneGrounded { feature, grounded } => {
                (self.datum_reference(*feature)?, grounded_plane(*grounded))
            }
            _ => return Err(unavailable(choice)),
        };
        self.change_plane(&plane, change)
    }

    fn run_selection_browser_choice(
        &mut self,
        document: u64,
        choice: &GuiBrowserChoice,
    ) -> Result<(), String> {
        use GuiBrowserChoice as C;
        match choice {
            C::Body { key, toggle, .. } => self.choose_body(document, key, *toggle),
            C::Origin(it) => self.click_row(document, it.reference().into(), ClickMode::Replace),
            C::UcsItem { feature, item } => {
                self.click_row(document, ucs_item(*feature, *item), ClickMode::Replace)
            }
            C::ToggleFeatureSelection(f) => {
                self.click_row(document, format!("feature:{}", f.0), ClickMode::Toggle)
            }
            C::Root => self.select_root(),
            C::Nothing => self.clear_browser_selection(),
            _ => self.run_assembly_browser_choice(document, choice),
        }
    }

    fn select_root(&mut self) -> Result<(), String> {
        self.select_whole_document();
        Ok(())
    }

    fn clear_browser_selection(&mut self) -> Result<(), String> {
        self.clear_layer_rows();
        self.clear_model_items();
        Ok(())
    }

    fn run_assembly_browser_choice(
        &mut self,
        document: u64,
        choice: &GuiBrowserChoice,
    ) -> Result<(), String> {
        use GuiBrowserChoice as C;
        match choice {
            C::Occurrence(p) => self.click_occurrence(document, p, None),
            C::OccurrenceOrigin { path, item } => {
                self.click_occurrence(document, path, Some(item.reference()))
            }
            C::OccurrenceUcs { path, id } => {
                self.click_occurrence(document, path, Some(&format!("ucs/{}", id.0)))
            }
            C::Relationship { id, choice } => self.relationship_choice(*id, *choice),
            C::AssemblyFeature { id, choice } => self.assembly_feature_choice(*id, *choice),
            C::ComponentPattern { id, choice } => self.pattern_choice(*id, *choice),
            _ => self.run_passive_browser_choice(choice),
        }
    }

    fn run_passive_browser_choice(&mut self, choice: &GuiBrowserChoice) -> Result<(), String> {
        match choice {
            GuiBrowserChoice::SketchDimensionsShown { sketch, shown } => {
                self.show_sketch_dimensions(*sketch, *shown)
            }
            GuiBrowserChoice::ShareSketch { sketch, shared } => {
                self.set_sketch_property(*sketch, "shared", shared.to_string())
            }
            GuiBrowserChoice::RenameSketch { sketch, name } => {
                self.set_sketch_property(*sketch, "name", name.clone())
            }
            GuiBrowserChoice::ShowFeatureDimensions(feature) => {
                self.show_feature_dimensions(*feature)
            }
            GuiBrowserChoice::HoverDatumFeature(_) => Ok(()),
            other => Err(unavailable(other)),
        }
    }

    fn set_sketch_property(
        &mut self,
        sketch: DocumentSketchId,
        property: &str,
        value: String,
    ) -> Result<(), String> {
        let request = self.sketch_property_request(sketch, property, value)?;
        self.run_request(&request)
    }

    fn click_occurrence(
        &mut self,
        document: u64,
        path: &GuiOccurrencePath,
        suffix: Option<&str>,
    ) -> Result<(), String> {
        let id = self.occurrence_id(path)?;
        let item = match suffix {
            Some(s) => format!("occurrence/{id}/{s}"),
            None => format!("occurrence/{id}"),
        };
        self.click_row(document, item, ClickMode::Replace)
    }

    fn show_datum(&mut self, feature: DatumFeatureId, visible: bool) -> Result<(), String> {
        let ref_ = self.datum_reference(feature)?;
        let args = SetWorkFeatureVisibleArgs { ref_, visible };
        self.run_request(&WireRequest::new(METHOD_WORK_FEATURES_SET_VISIBLE, &args)?)
    }

    /// The API has the display settings of a plane at its place in the list.
    fn change_plane(&mut self, wanted: &str, change: RedefineWorkPlaneArgs) -> Result<(), String> {
        let list = WireRequest::new(METHOD_WORK_PLANES_LIST, &serde_json::json!({}))?;
        let reply = self.request_reply(&list)?;
        let reply: ListWorkPlanesResult = serde_json::from_slice(&reply)
            .map_err(|cause| format!("{METHOD_WORK_PLANES_LIST} reply: {cause}"))?;
        let mut planes = reply.planes.into_iter().flatten();
        let plane = planes.find(|plane| plane.ref_ == wanted);
        let plane = plane.ok_or_else(|| format!("{wanted}: expected a work plane of the part"))?;
        let args = RedefineWorkPlaneArgs {
            index: plane.index,
            ..change
        };
        self.run_request(&WireRequest::new(METHOD_WORK_PLANES_REDEFINE, &args)?)
    }

    /// The API text of a work feature, such as `plane/4`.
    pub(in crate::runtime) fn datum_reference(
        &self,
        feature: DatumFeatureId,
    ) -> Result<String, String> {
        let rows = self.frame.projection.browser_features();
        let row = rows.iter().find(|row| row.id == feature);
        let kind = row.map(|row| row.kind);
        let prefix = kind.and_then(datum_prefix).ok_or_else(|| {
            let number = feature.0;
            format!(
                "feature {number} of kind {kind:?}: expected a work plane, axis, point, or \
                 coordinate system"
            )
        })?;
        Ok(format!("{prefix}/{}", feature.0))
    }

    /// An assembly has only work features in the rows that can be deleted (#4428).
    pub(super) fn feature_deletion(&self, feature: DatumFeatureId) -> Request {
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
        let body_index = self.body_index(key)?;
        self.record_body_visibility_in_active_view(key, visible)?;
        let args = BodySetVisibleArgs {
            body_index,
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

    fn delete_rows(
        &mut self,
        sketches: &[DocumentSketchId],
        features: &[DatumFeatureId],
    ) -> Result<(), String> {
        self.delete_browser_items(DELETE, sketches, features)
    }

    /// One deletion is one undo step with the name `step`.
    pub(super) fn delete_browser_items(
        &mut self,
        step: &str,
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
        self.run_as_one_step(step, &requests)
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

fn layer_request(choice: &GuiBrowserChoice) -> Option<Request> {
    let (id, visible, locked) = match choice {
        GuiBrowserChoice::LayerVisible { id, visible } => (id, Some(*visible), None),
        GuiBrowserChoice::LayerLocked { id, locked } => (id, None, Some(*locked)),
        _ => return None,
    };
    let args = CollectionsSetPropertiesArgs {
        id: id.clone(),
        visible: visible.map(Box::new),
        color: None,
        reference_lock: locked.map(Box::new),
        ..Default::default()
    };
    Some(WireRequest::new(METHOD_COLLECTIONS_SET_PROPERTIES, &args))
}

fn visibility_request(choice: &GuiBrowserChoice) -> Option<Request> {
    let (ref_, visible) = match choice {
        GuiBrowserChoice::OriginVisible { item, visible } => {
            (item.reference().to_owned(), *visible)
        }
        _ => return None,
    };
    let args = SetWorkFeatureVisibleArgs { ref_, visible };
    Some(WireRequest::new(METHOD_WORK_FEATURES_SET_VISIBLE, &args))
}

/// The items of a coordinate system have the names of the origin items, such as
/// `ucs/3/plane/xy` for `origin/plane/xy`.
fn ucs_item(feature: DatumFeatureId, item: OriginItem) -> String {
    let own = item.reference().trim_start_matches("origin/");
    format!("ucs/{}/{own}", feature.0)
}

fn grounded_plane(grounded: bool) -> RedefineWorkPlaneArgs {
    RedefineWorkPlaneArgs {
        grounded: Some(Box::new(grounded)),
        ..Default::default()
    }
}

type OccurrenceRequest = Box<dyn FnOnce(u64) -> Request>;

fn simple_browser_request(choice: &GuiBrowserChoice) -> Option<Request> {
    model_state_request(choice)
        .or_else(|| visibility_request(choice))
        .or_else(|| scan_request(choice))
        .or_else(|| layer_request(choice))
}

fn occ_req(
    path: &GuiOccurrencePath,
    f: impl FnOnce(u64) -> Request + 'static,
) -> Option<(&GuiOccurrencePath, OccurrenceRequest)> {
    Some((path, Box::new(f)))
}

fn occurrence_request(
    choice: &GuiBrowserChoice,
) -> Option<(&GuiOccurrencePath, OccurrenceRequest)> {
    use GuiBrowserChoice as C;
    match choice {
        C::SetOccurrenceStructure { path, structure } => {
            let s = structure.clone();
            occ_req(path, move |occurrence| bom_structure_req(occurrence, s))
        }
        C::SetOccurrenceVisible { path, visible } => {
            let v = *visible;
            occ_req(path, move |id| visible_occ_req(id, v))
        }
        _ => occurrence_state_request(choice),
    }
}

fn visible_occ_req(id: u64, visible: bool) -> Request {
    WireRequest::new(
        METHOD_ASSEMBLY_SET_VISIBLE,
        &SetVisibleOccurrenceArgs { id, visible },
    )
}

fn bom_structure_req(occurrence: u64, structure: oblikovati_api::types::BOMStructure) -> Request {
    WireRequest::new(
        METHOD_ASSEMBLY_SET_BOM_STRUCTURE,
        &SetBOMStructureArgs {
            occurrence,
            structure,
        },
    )
}

fn occurrence_state_request(
    choice: &GuiBrowserChoice,
) -> Option<(&GuiOccurrencePath, OccurrenceRequest)> {
    use GuiBrowserChoice as C;
    match choice {
        C::SetOccurrenceEnabled { path, enabled } => {
            let e = *enabled;
            occ_req(path, move |id| enabled_state_req(id, e))
        }
        C::SetOccurrenceGrounded { path, grounded } => {
            let g = *grounded;
            occ_req(path, move |id| ground_occ_req(id, g))
        }
        _ => None,
    }
}

fn ground_occ_req(id: u64, grounded: bool) -> Request {
    WireRequest::new(
        METHOD_ASSEMBLY_GROUND,
        &GroundOccurrenceArgs { id, grounded },
    )
}

fn enabled_state_req(id: u64, enabled: bool) -> Request {
    let args = SetOccurrenceStateArgs {
        id,
        enabled: Some(Box::new(enabled)),
        ..Default::default()
    };
    WireRequest::new(METHOD_ASSEMBLY_SET_OCCURRENCE_STATE, &args)
}
