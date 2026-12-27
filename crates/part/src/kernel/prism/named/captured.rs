// SPDX-License-Identifier: GPL-2.0-only
//! Carry the exact names of an unchanged body into a newer generation of its history.
use super::*;

impl NamedSolid {
    /// Rebind an unchanged body's reference scope to a newer generation of the same owning history (#4210).
    pub fn rebind_scope(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<Self, String> {
        match self {
            Self::Prism(body) => Ok(Self::Prism(Box::new(rebind_prism(
                body, history, document,
            )?))),
            Self::Derived(body) => {
                let mut rebound = (**body).clone();
                rebound.bindings = rebound.bindings.rebind_scope(history, document)?;
                Ok(Self::Derived(Box::new(rebound)))
            }
        }
    }
}

fn rebind_prism(
    body: &NamedPrismSnapshot,
    history: &DocumentEditHistory,
    document: DocumentGuid,
) -> Result<NamedPrismSnapshot, String> {
    Ok(NamedPrismSnapshot {
        snapshot: body.snapshot.clone(),
        bindings: body.bindings.rebind_scope(history, document)?,
        subentity_bindings: body
            .subentity_bindings
            .as_ref()
            .map(|b| b.rebind_scope(history, document))
            .transpose()?,
        certification: body.certification.clone(),
    })
}
