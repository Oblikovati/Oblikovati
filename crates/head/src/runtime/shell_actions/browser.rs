// SPDX-License-Identifier: GPL-2.0-only
//! Choices in the Model browser: design views, model states, visibility, and deletion.

use super::{WireRequest, requests, unavailable};
use crate::runtime::{DesktopRuntime, model_selection::ClickMode};
use oblikovati_api::{
    types::{
        PART_ANNOTATION_SCALE_AUTO, PART_ANNOTATION_SCALE_CUSTOM, PartAnnotationScale,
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
        let request = design_view_request(choice)
            .or_else(|| model_state_request(choice))
            .or_else(|| visibility_request(choice));
        if let Some(request) = request {
            return self.run_request(&request?);
        }
        if let Some((path, request)) = occurrence_request(choice) {
            let id = self.occurrence_id(path)?;
            return self.run_request(&request(id)?);
        }
        match choice {
            GuiBrowserChoice::DatumVisible { feature, visible } => {
                self.show_datum(*feature, *visible)
            }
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
                self.select_component(path);
                Ok(())
            }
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
        let ref_ = format!("{prefix}/{}", feature.0);
        let args = SetWorkFeatureVisibleArgs { ref_, visible };
        self.run_request(&WireRequest::new(METHOD_WORK_FEATURES_SET_VISIBLE, &args)?)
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
        let list = WireRequest::without_arguments(METHOD_BODY_LIST);
        let reply: BodyListResult = decode(METHOD_BODY_LIST, &self.request_reply(&list)?)?;
        let bodies = reply.bodies.unwrap_or_default();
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
    fn occurrence_id(&mut self, path: &GuiOccurrencePath) -> Result<u64, String> {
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
        let features = features
            .iter()
            .map(|id| WireRequest::new(METHOD_FEATURES_DELETE, &FeatureRefArgs { id: id.0 }));
        let sketches = sketches.iter().map(|id| {
            let sketch_index = requests::wire_index(id.0);
            WireRequest::new(METHOD_SKETCH_DELETE, &SketchArgs { sketch_index })
        });
        // A sketch can be deleted only after the features that use it.
        let requests = features.chain(sketches).collect::<Result<Vec<_>, _>>()?;
        self.run_as_one_step("Delete", &requests)
    }
}

fn decode<T: serde::de::DeserializeOwned>(method: &str, reply: &[u8]) -> Result<T, String> {
    serde_json::from_slice(reply)
        .map_err(|cause| format!("{method} reply: expected its API result: {cause}"))
}

fn design_view_request(choice: &GuiBrowserChoice) -> Option<Request> {
    Some(match choice {
        GuiBrowserChoice::CopyPartView(source_id) => WireRequest::new(
            METHOD_PART_DESIGN_VIEWS_COPY,
            &CopyPartDesignViewArgs {
                source_id: *source_id,
                ..Default::default()
            },
        ),
        GuiBrowserChoice::RenamePartView { id, name } => WireRequest::new(
            METHOD_PART_DESIGN_VIEWS_RENAME,
            &RenamePartDesignViewArgs {
                id: *id,
                name: name.clone(),
            },
        ),
        GuiBrowserChoice::ActivatePartView(id) => WireRequest::new(
            METHOD_PART_DESIGN_VIEWS_ACTIVATE,
            &PartDesignViewRef { id: *id },
        ),
        other => WireRequest::new(
            METHOD_PART_DESIGN_VIEWS_SET_OPTIONS,
            &design_view_options(other)?,
        ),
    })
}

fn design_view_options(choice: &GuiBrowserChoice) -> Option<SetPartDesignViewOptionsArgs> {
    let options = SetPartDesignViewOptionsArgs::default();
    Some(match choice {
        GuiBrowserChoice::LockPartView { id, locked } => SetPartDesignViewOptionsArgs {
            id: *id,
            locked: Some(Box::new(*locked)),
            ..options
        },
        GuiBrowserChoice::PublishPartView { id, published } => SetPartDesignViewOptionsArgs {
            id: *id,
            published: Some(Box::new(*published)),
            ..options
        },
        GuiBrowserChoice::PartViewAutosave { id, enabled } => SetPartDesignViewOptionsArgs {
            id: *id,
            autosave_camera: Some(Box::new(*enabled)),
            ..options
        },
        GuiBrowserChoice::PartViewAnnotationScale {
            id,
            numerator,
            denominator,
            custom,
        } => SetPartDesignViewOptionsArgs {
            id: *id,
            annotation_scale: Some(Box::new(PartAnnotationScale {
                mode: if *custom {
                    PART_ANNOTATION_SCALE_CUSTOM
                } else {
                    PART_ANNOTATION_SCALE_AUTO
                },
                numerator: *numerator,
                denominator: *denominator,
            })),
            ..options
        },
        _ => return None,
    })
}

fn model_state_request(choice: &GuiBrowserChoice) -> Option<Request> {
    Some(match choice {
        GuiBrowserChoice::CopyModelState(id) => WireRequest::new(
            METHOD_MODEL_STATES_COPY,
            &ModelStateNameArgs {
                id: *id,
                ..Default::default()
            },
        ),
        GuiBrowserChoice::RenameModelState { id, name } => WireRequest::new(
            METHOD_MODEL_STATES_RENAME,
            &ModelStateNameArgs {
                id: *id,
                name: name.clone(),
            },
        ),
        GuiBrowserChoice::ActivateModelState(id) => {
            WireRequest::new(METHOD_MODEL_STATES_ACTIVATE, &RepRef { id: *id })
        }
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

fn origin_reference(item: OriginItem) -> &'static str {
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
        GuiBrowserChoice::SetOccurrenceSuppressed { path, suppressed } => {
            let suppressed = *suppressed;
            Some((
                path,
                Box::new(move |id| {
                    let args = SuppressOccurrenceArgs { id, suppressed };
                    WireRequest::new(METHOD_ASSEMBLY_SUPPRESS, &args)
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
