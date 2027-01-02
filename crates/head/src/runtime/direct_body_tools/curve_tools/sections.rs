// SPDX-License-Identifier: GPL-2.0-only
//! Sort Sections: each section curve goes on the layer of the axis that is normal to its plane
//! (#4405). The history of the part does not change.
use super::{BodyInfo, CurveWork, DesktopRuntime, WireRequest, counted, edges_of, evaluated_front};
use oblikovati_api::wire::{
    CollectionsAssignBodiesArgs, CollectionsCreateArgs, METHOD_COLLECTIONS_ASSIGN_BODIES,
    METHOD_COLLECTIONS_CREATE,
};
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeMap;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The reply tells the number of sorted curves and of curves that are in no plane.
    pub(super) fn sort_sections(&mut self, picked: &[BodyInfo]) -> Result<String, String> {
        let part = evaluated_front!(self)?;
        let mut layers: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        for body in picked {
            if let Some(layer) = part.section_layer(edges_of(body)) {
                layers.entry(layer).or_default().push(body.key.clone());
            }
        }
        let sorted: usize = layers.values().map(Vec::len).sum();
        if sorted > 0 {
            self.in_one_step(CurveWork::SortSections.name(), |rt| {
                let mut layers = layers.into_iter();
                layers.try_for_each(|(name, bodies)| rt.put_on_layer(name, bodies))
            })?;
        }
        let skipped = picked.len() - sorted;
        let sorted = counted(sorted, "curve");
        Ok(format!("{sorted} sorted, {skipped} skipped"))
    }

    /// Put the bodies on the layer with this name. A new layer is made when there is none.
    fn put_on_layer(&mut self, name: &str, bodies: Vec<String>) -> Result<(), String> {
        let layers = self.listed_layers()?;
        let known = layers.into_iter().find(|layer| layer.name == name);
        let body_keys = Some(bodies);
        let request = if let Some(layer) = known {
            let mode = "add".into();
            let id = layer.id;
            let args = CollectionsAssignBodiesArgs {
                id,
                body_keys,
                mode,
            };
            WireRequest::new(METHOD_COLLECTIONS_ASSIGN_BODIES, &args)
        } else {
            let mut args = CollectionsCreateArgs::default();
            (args.name, args.body_keys) = (name.into(), body_keys);
            WireRequest::new(METHOD_COLLECTIONS_CREATE, &args)
        };
        self.request_reply(&request?).map(drop)
    }
}
