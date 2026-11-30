// SPDX-License-Identifier: GPL-2.0-only
//! One undoable display command shared by datum clients and tools.
use crate::{DocumentSession, TransactionObserver, sketch_recompute::SketchUpdateMode};
use oblikovati_model::feature::FeatureId;

impl<O: TransactionObserver> DocumentSession<O> {
    /// Change one built-in origin item; example: `session.set_origin_visibility(item, true)?`.
    pub fn set_origin_visibility(
        &mut self,
        item: oblikovati_model::origin_visibility::OriginItem,
        visible: bool,
    ) -> Result<bool, String> {
        if self.snapshot().origin_visibility.is_visible(item) == visible {
            return Ok(false);
        }
        self.run("Set origin visibility", |snapshot, _| {
            snapshot.origin_visibility.set(item, visible);
            Ok::<_, std::convert::Infallible>(())
        })
        .map_err(|cause| cause.to_string())?;
        Ok(true)
    }
    /// Change an authored datum display flag; example: `session.set_datum_visibility(id, false)?`.
    pub fn set_datum_visibility(&mut self, id: FeatureId, visible: bool) -> Result<bool, String> {
        let datum = self
            .snapshot()
            .work_geometry
            .get(id)
            .map_err(|cause| cause.to_string())?;
        if !datum.definition().is_authored_datum() {
            return Err(format!(
                "feature {id:?}: expected an authored work point, axis, or plane"
            ));
        }
        if datum.is_visible() == visible {
            return Ok(false);
        }
        self.run_with_recompute(
            "Set datum visibility",
            |snapshot, _| snapshot.work_geometry.set_datum_visible(id, visible),
            SketchUpdateMode::Explicit,
        )
        .map_err(|cause| cause.to_string())?;
        Ok(true)
    }
}
