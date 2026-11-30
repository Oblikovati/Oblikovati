// SPDX-License-Identifier: GPL-2.0-only
//! Automation handler for `sketch.autoDimension` (#4213).
use super::{active_sketch, api_error};
use oblikovati_api::{
    Error,
    wire::{AutoDimensionResult, SketchArgs},
};
use oblikovati_model::{
    history::SketchDimensionCreation,
    sketch::{AutoDimensionOptions, plan_auto_dimension},
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

pub(crate) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: SketchArgs,
) -> Result<Vec<u8>, Error> {
    let (document, sketch) = active_sketch(files, args.sketch_index)?;
    let plan = {
        let session = files.workspace().session(document).map_err(api_error)?;
        let initial_dof = session
            .analyze_sketch(sketch)
            .map_err(api_error)?
            .degrees_of_freedom as i64;
        if initial_dof == 0 {
            return crate::encode(&AutoDimensionResult { added: 0, dof: 0 });
        }
        let snapshot = session.snapshot();
        let geometry = snapshot.sketches.get(sketch).map_err(api_error)?.geometry();
        plan_auto_dimension(
            geometry,
            &AutoDimensionOptions {
                curves: Vec::new(),
                dimensions: true,
                constraints: true,
            },
            snapshot.parameters.units(),
        )
        .map_err(api_error)?
    };
    let mut added: i64 = 0;
    if !plan.is_empty() {
        files
            .commands(document)
            .map_err(api_error)?
            .run("Auto Dimension", |snapshot, ids| {
                for constraint in &plan.constraints {
                    if snapshot
                        .create_sketch_geometric_constraint(
                            sketch,
                            constraint,
                            Default::default(),
                            ids,
                        )
                        .is_ok()
                    {
                        added += 1;
                    }
                }
                for entry in &plan.dimensions {
                    let input = SketchDimensionCreation {
                        operands: entry.operands.clone(),
                        expression: entry.expression.clone(),
                        reference: false,
                        text_point: Some(entry.text_point),
                    };
                    if snapshot
                        .create_sketch_dimension(sketch, &input, Default::default(), ids)
                        .is_ok()
                    {
                        added += 1;
                    }
                }
                Ok::<(), String>(())
            })
            .map_err(api_error)?;
    }
    let dof = files
        .workspace()
        .session(document)
        .map_err(api_error)?
        .analyze_sketch(sketch)
        .map_err(api_error)?
        .degrees_of_freedom as i64;
    crate::encode(&AutoDimensionResult { added, dof })
}
