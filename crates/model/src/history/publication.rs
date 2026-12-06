// SPDX-License-Identifier: GPL-2.0-only
//! Compatibility re-exports of atomic prepared publication primitives from `oblikovati-foundation`.

use super::{EvaluationTransition, PreparedPrivateEdit};
pub use oblikovati_foundation::{
    PreparedChoice, PreparedMapped, PreparedPublication, PreparedValue, PublicationToken,
};

/// Validate every component before publishing a source edit and its consequences.
/// Example: `publish_prepared(edit, (names, dependent))?`.
pub fn publish_prepared<P: PreparedPublication>(
    edit: PreparedPrivateEdit<'_>,
    publication: P,
) -> Result<(P::Output, EvaluationTransition), String> {
    publication.validate(&edit)?;
    publication.validate_target(&edit.source().evaluation_scope())?;
    let transition = edit.publish();
    let token = PublicationToken::for_scope(transition.target_scope());
    Ok((publication.install(&token), transition))
}
