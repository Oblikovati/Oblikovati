// SPDX-License-Identifier: GPL-2.0-only
//! The body collections of a part in the Model Browser (#4260, #4429).

use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::BodyCollectionInfo;
use oblikovati_gui::GuiBrowserLayer;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn layer_rows(&self) -> Vec<GuiBrowserLayer> {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let collections = part.map_or(&[][..], |part| part.document().collections());
        collections.iter().map(layer_row).collect()
    }
}

fn layer_row(collection: &BodyCollectionInfo) -> GuiBrowserLayer {
    GuiBrowserLayer {
        id: collection.id.clone(),
        name: collection.name.clone(),
        visible: collection.visible,
        is_locked: collection.reference_lock,
        member_count: collection.body_keys.as_ref().map_or(0, Vec::len),
    }
}
