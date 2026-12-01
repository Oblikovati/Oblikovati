// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner actions for 2D Sketch Insert -> Points (`Open`, `Import`, `Cancel`).
use super::super::*;
use crate::sketch_points_xlsx::parse_2d_point_file;
use oblikovati_api::types::SPLINE_FIT_SMOOTH;
use oblikovati_gui::{GuiSketchPointImportMode, GuiSketchPointsImportAction};
use oblikovati_model::{
    quantity::Dimension,
    sketch::{SketchPointInput, SketchPrimitiveCreation, SketchSplineKind},
    units::convert_value,
};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in super::super) fn apply_gui_sketch_points_import(
        &mut self,
        action: &GuiSketchPointsImportAction,
    ) -> Result<bool, String> {
        self.synchronize_sketch_edit();
        let Some(edit) = self.active_sketch_edit() else {
            return Ok(false);
        };
        match action {
            GuiSketchPointsImportAction::Open => {
                let _ = self.retire_sketch_tool();
                Ok(true)
            }
            GuiSketchPointsImportAction::Cancel => {
                self.command_notice = Some(DesktopCommandNotice::Ready);
                Ok(true)
            }
            GuiSketchPointsImportAction::Import { path, mode } => {
                self.commit_imported_2d_points(edit, path, *mode)
            }
        }
    }

    fn commit_imported_2d_points(
        &mut self,
        edit: crate::HeadSketchEdit,
        path: &str,
        mode: GuiSketchPointImportMode,
    ) -> Result<bool, String> {
        let raw_coords = parse_2d_point_file(path)?;
        if raw_coords.is_empty() {
            return Err(format!("import points: no XY coordinates found in {path}"));
        }
        let length_unit = self.document_length_unit_name(edit.document);
        let coords_cm = convert_coords_to_cm(&raw_coords, &length_unit)?;
        let creation_format = self.active_creation_format();
        self.files
            .commands(edit.document)
            .map_err(|cause| cause.to_string())?
            .run("Import Points", |snapshot, ids| {
                let mut format_targets = Vec::new();
                match mode {
                    GuiSketchPointImportMode::CreatePoints => {
                        for position in coords_cm {
                            let input = SketchPrimitiveCreation::Point { position };
                            snapshot
                                .create_sketch_primitive(edit.sketch, &input, ids)
                                .map_err(|cause| format!("{cause:?}"))?;
                        }
                    }
                    GuiSketchPointImportMode::CreateLines => {
                        if coords_cm.len() < 2 {
                            return Err(
                                "import points: Create lines requires at least 2 rows".to_owned()
                            );
                        }
                        let mut prev_end = None;
                        for window in coords_cm.windows(2) {
                            let start = match prev_end {
                                Some(id) => SketchPointInput::Owned(id),
                                None => SketchPointInput::New(window[0]),
                            };
                            let input = SketchPrimitiveCreation::Line {
                                endpoints: [start, SketchPointInput::New(window[1])],
                                construction: false,
                                centerline: false,
                            };
                            let report = snapshot
                                .create_sketch_primitive(edit.sketch, &input, ids)
                                .map_err(|cause| format!("{cause:?}"))?;
                            prev_end = report.points.get(1).copied();
                            format_targets.push(report.entity);
                        }
                    }
                    GuiSketchPointImportMode::CreateSpline => {
                        if coords_cm.len() < 2 {
                            return Err(
                                "import points: Create spline requires at least 2 rows".to_owned()
                            );
                        }
                        let input = SketchPrimitiveCreation::Spline {
                            points: coords_cm.into_iter().map(SketchPointInput::New).collect(),
                            kind: SketchSplineKind::Fit {
                                method: SPLINE_FIT_SMOOTH,
                            },
                            closed: false,
                            construction: false,
                        };
                        let report = snapshot
                            .create_sketch_primitive(edit.sketch, &input, ids)
                            .map_err(|cause| format!("{cause:?}"))?;
                        format_targets.push(report.entity);
                    }
                }
                if let Some(format) = creation_format {
                    for entity in format_targets {
                        snapshot
                            .sketches
                            .set_entity_format(edit.sketch, entity, format.clone())
                            .map_err(|cause| cause.to_string())?;
                    }
                }
                Ok::<(), String>(())
            })
            .map_err(|cause| cause.to_string())?;
        self.command_notice = Some(DesktopCommandNotice::Ready);
        Ok(true)
    }

    fn document_length_unit_name(&self, document: u64) -> String {
        self.files
            .workspace()
            .session(document)
            .ok()
            .map(|session| {
                session
                    .snapshot()
                    .parameters
                    .units()
                    .preferred_name(Dimension::Length)
                    .to_owned()
            })
            .unwrap_or_else(|| "mm".to_owned())
    }
}

fn convert_coords_to_cm(coords: &[[f64; 2]], unit: &str) -> Result<Vec<[f64; 2]>, String> {
    let scale = convert_value(1.0, unit, "cm")
        .map_err(|cause| format!("import points: unsupported length unit {unit:?}: {cause}"))?;
    Ok(coords
        .iter()
        .map(|&[x, y]| [x * scale, y * scale])
        .collect())
}
