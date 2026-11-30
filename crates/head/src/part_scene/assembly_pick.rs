// SPDX-License-Identifier: GPL-2.0-only
//! Pick assembly occurrences against component B-reps, not display meshes.
use super::pick_candidates::{PickCandidates, PickCoverage, PickTarget};
use super::*;
use oblikovati_gui::GuiOccurrencePath;

impl DesktopPartScenes {
    pub(crate) fn occurrence_on_line<
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Option<GuiOccurrencePath>, String> {
        let mut candidates = PickCandidates::new(PickCoverage::NearestFacePerOccurrenceBody);
        self.pick_occurrences(files, document, line, &[], &mut candidates)?;
        match candidates.nearest()? {
            Some(PickTarget::Occurrence(path)) => Ok(Some(path)),
            None => Ok(None),
            Some(other) => Err(format!("assembly hit {other:?}: expected an occurrence")),
        }
    }

    /// Return all visible assembly occurrences hit by `line`, ordered by depth then assembly order.
    pub(crate) fn occurrences_on_line<
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Vec<GuiOccurrencePath>, String> {
        let mut candidates = PickCandidates::new(PickCoverage::NearestFacePerOccurrenceBody);
        self.pick_occurrences(files, document, line, &[], &mut candidates)?;
        let mut ordered = Vec::new();
        for target in candidates.into_sorted_targets() {
            if let PickTarget::Occurrence(path) = target
                && !ordered.contains(&path)
            {
                ordered.push(path);
            }
        }
        Ok(ordered)
    }

    fn pick_occurrences<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        owner: u64,
        line: [[f64; 3]; 2],
        parent: &[(u64, u64, usize)],
        nearest: &mut PickCandidates,
    ) -> Result<(), String> {
        if parent.len() > super::assembly::MAX_ASSEMBLY_DEPTH {
            return Err(format!(
                "assembly document {owner}: expected at most 128 nested levels"
            ));
        }
        let session = files
            .workspace()
            .session(owner)
            .map_err(|error| error.to_string())?;
        let generation = session.generation();
        let rows = session
            .snapshot()
            .assembly
            .clone()
            .ok_or_else(|| format!("document {owner}: expected an assembly"))?;
        for (ordinal, row) in rows
            .iter()
            .enumerate()
            .filter(|(_, row)| !row.suppressed && !row.hidden && !row.virtual_)
        {
            let Some(component) = files.document_reference(owner, &row.component) else {
                continue;
            };
            let mut path = parent.to_vec();
            path.push((owner, generation, ordinal));
            let local = oblikovati_martensite::line_in_occurrence(&row.placement()?, line)
                .map_err(|error| format!("occurrence {:?}: {error}", row.name))?;
            self.pick_component(files, component, local, &path, nearest)?;
        }
        Ok(())
    }

    fn pick_component<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
        line: [[f64; 3]; 2],
        path: &[(u64, u64, usize)],
        nearest: &mut PickCandidates,
    ) -> Result<(), String> {
        let nested = files
            .workspace()
            .session(document)
            .map_err(|error| error.to_string())?
            .snapshot()
            .assembly
            .is_some();
        if nested {
            return self.pick_occurrences(files, document, line, path, nearest);
        }
        self.ensure_current(files, document)?;
        self.pick_part(files, document, line, path, nearest)
    }

    fn pick_part<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &self,
        files: &FileWorkspace<O, W, F>,
        document: u64,
        line: [[f64; 3]; 2],
        path: &[(u64, u64, usize)],
        nearest: &mut PickCandidates,
    ) -> Result<(), String> {
        let session = files
            .workspace()
            .session(document)
            .map_err(|error| error.to_string())?;
        let guid = files
            .workspace()
            .identity(document)
            .map_err(|error| error.to_string())?
            .internal_name;
        let evaluated = self.current(session)?;
        let scale = line[1][0].hypot(line[1][1]).hypot(line[1][2]);
        for body in evaluated.ordered_bodies() {
            let key =
                bodies::body_reference_text(body.body_reference_key(session.history(), guid)?);
            if !session.body_visible(&key) {
                continue;
            }
            if let Some((_, reach)) = body.face_key_on_line(session.history(), guid, line)? {
                let distance = reach / scale;
                if !distance.is_finite() {
                    return Err(format!(
                        "occurrence {path:?} hit {distance}: expected a finite line parameter"
                    ));
                }
                nearest.push(PickTarget::Occurrence(path.to_vec()), distance)?;
            }
        }
        Ok(())
    }
}
