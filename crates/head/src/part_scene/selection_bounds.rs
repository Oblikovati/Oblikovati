// SPDX-License-Identifier: GPL-2.0-only
//! Resolve the current selected entity before asking the kernel adapter for exact bounds.
use super::*;
use oblikovati_model::{feature::FeatureId, history::DocumentEditHistory, identity::DocumentGuid};

impl DesktopPartScenes {
    pub(crate) fn selection_center<
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
        feature: FeatureId,
        face: Option<&[u8]>,
        expected_body: Option<&str>,
    ) -> Result<[f64; 3], String> {
        self.ensure_current(files, document)?;
        let (session, guid, evaluation) = self.evaluated_document(files, document)?;
        let history = session.history();
        if let Some(key) = face {
            return evaluation.inspect_body_reference(feature, key, |body| {
                body.face_bounds_center(history, guid, key)
            });
        }
        let bodies: Vec<_> = evaluation.bodies_for_feature(feature).collect();
        body_center_for_expected(feature, &bodies, history, guid, expected_body)
    }
}

fn body_center_for_expected(
    feature: FeatureId,
    bodies: &[&NamedSolid],
    history: &DocumentEditHistory,
    guid: DocumentGuid,
    expected_body: Option<&str>,
) -> Result<[f64; 3], String> {
    let mut matches = Vec::new();
    for &body in bodies {
        let key = body.body_reference_key(history, guid)?;
        if expected_body == Some(super::bodies::body_reference_text(key).as_str()) {
            matches.push((body, key));
        }
    }
    let [(body, key)] = matches.as_slice() else {
        return Err(format!(
            "selected body {expected_body:?}, feature {feature:?}, matches {}: expected one matching current body",
            matches.len()
        ));
    };
    body.body_bounds_center(history, guid, key)
}
