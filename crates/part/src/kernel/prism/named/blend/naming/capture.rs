// SPDX-License-Identifier: GPL-2.0-only
//! Preserve exact blend names across an accepted edit.
use super::*;

pub(in crate::kernel::prism::named) struct CapturedBlendTopology {
    data: std::sync::Arc<BlendNamedData>,
    entries: std::sync::Arc<BTreeMap<Vec<u8>, Shape>>,
}

impl CapturedBlendTopology {
    pub(in crate::kernel::prism::named) fn prepare(
        self,
        candidate: &crate::history::PreparedPrivateEdit<'_>,
        dependent: Option<&crate::history::PreparedDependentRefresh<'_>>,
        document: DocumentGuid,
    ) -> Result<
        (
            crate::history::PreparedValue<Self>,
            crate::identity::PreparedExactReferenceBindings<Shape>,
        ),
        String,
    > {
        let entries: Vec<(Vec<u8>, Shape)> = self
            .entries
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        let bindings = crate::kernel::prism::named::captured::prepare_index(
            candidate, dependent, document, entries,
        )?;
        Ok((
            crate::history::PreparedValue::new(candidate, self),
            bindings,
        ))
    }

    pub(in crate::kernel::prism::named) fn assemble(
        self,
        bindings: ExactReferenceBindings<Shape>,
    ) -> BlendNamedTopology {
        BlendNamedTopology {
            data: self.data,
            bindings,
        }
    }

    pub(in crate::kernel::prism::named) fn restore(
        self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<BlendNamedTopology, String> {
        let bindings = ExactReferenceBindings::restore_shared(
            document,
            history.evaluation_scope(),
            std::sync::Arc::clone(&self.entries),
        )?;
        Ok(self.assemble(bindings))
    }
}

impl BlendNamedTopology {
    pub(in crate::kernel::prism::named) fn capture_detached(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<CapturedBlendTopology, String> {
        Ok(CapturedBlendTopology {
            data: std::sync::Arc::clone(&self.data),
            entries: self.bindings.capture_shared(history, document)?,
        })
    }
}
