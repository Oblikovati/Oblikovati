// SPDX-License-Identifier: GPL-2.0-only
//! Commit helper for edited Fillet features.
use super::*;

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn commit_edited_fillet(
        &mut self,
        request: &oblikovati_gui::GuiFilletEditRequest,
    ) -> Result<bool, String> {
        self.require_blend_edit(request)?;
        let edit = crate::owner::owner_extrusion_preview::feature_distance_request(
            request.feature.0,
            &request.radius,
        );
        oblikovati_api::client::Client::new(self.document_host())
            .features()
            .edit(&edit)
            .map_err(|cause| cause.to_string())?;
        self.clear_extrusion_preview();
        Ok(true)
    }
}
