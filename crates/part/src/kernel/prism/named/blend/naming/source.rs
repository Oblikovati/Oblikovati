// SPDX-License-Identifier: GPL-2.0-only
//! Collect current named input entities for detached feature operations.
use super::*;

pub(in crate::kernel::prism::named::blend) struct NamedInputSources {
    pub body: Shape,
    pub entities: Vec<(Vec<u8>, Shape)>,
    pub body_keys: Vec<Vec<u8>>,
}
type PartitionedSourceKeys = (Vec<Vec<u8>>, Vec<(Vec<u8>, Shape)>);

impl BlendNamedTopology {
    pub(in crate::kernel::prism::named::blend) fn source_topology(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<NamedInputSources, String> {
        let (body_keys, entities) = self.partition_source_keys(history, document)?;
        let first = body_keys
            .first()
            .ok_or("derived result: expected a named body")?;
        let body = self.bindings.bind(history, document, first, 4)?.clone();
        Ok(NamedInputSources {
            body,
            entities,
            body_keys,
        })
    }

    fn partition_source_keys(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<PartitionedSourceKeys, String> {
        let (mut body_keys, mut entities) = (Vec::new(), Vec::new());
        for key in self.bindings.encoded_keys(history, document)? {
            let kind = ReferenceEnvelope::decode(key)
                .map_err(|c| c.to_string())?
                .kind;
            if kind == 4 {
                body_keys.push(key.to_vec());
            } else {
                let shape = self.bindings.bind(history, document, key, kind)?.clone();
                entities.push((key.to_vec(), shape));
            }
        }
        Ok((body_keys, entities))
    }
}
