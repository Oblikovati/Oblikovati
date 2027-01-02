// SPDX-License-Identifier: GPL-2.0-only
//! The surfaces of a rolled edge as the bodies of one feature (#4405).
//!
//! The first roll is the first body. Each other surface has a role, and a trimmed panel takes the
//! place of the panel that the user selected.
use super::{
    SurfacingFeatureDefinition, SurfacingOperation, resolve::ResolveCtx,
    resolve_pieces::surface_and_parts,
};
use crate::{
    feature::FeatureId,
    history::DocumentSnapshot,
    surfacing::fillets_blends::edge_roll::{RollPiece, RollStart, RolledEdgeSpec},
};

impl RollPiece {
    /// Each surface that can be an additional body.
    pub(super) const OTHERS: [Self; 7] = [
        Self::FirstFlange,
        Self::SecondRoll,
        Self::SecondFlange,
        Self::Closeout,
        Self::Wall,
        Self::FirstPanel,
        Self::SecondPanel,
    ];

    /// The name of the surface in reference keys. Saved files contain it, thus it must not change.
    pub(super) const fn tag(self) -> &'static str {
        match self {
            Self::FirstRoll => "rolled-edge",
            Self::FirstFlange => "rolled-flange",
            Self::SecondRoll => "rolled-second-edge",
            Self::SecondFlange => "rolled-second-flange",
            Self::Closeout => "rolled-closeout",
            Self::Wall => "rolled-wall",
            Self::FirstPanel => "rolled-first-panel",
            Self::SecondPanel => "rolled-second-panel",
        }
    }

    /// The number of the body in its feature.
    pub(super) const fn output(self) -> u32 {
        match self {
            Self::FirstRoll => 0,
            Self::FirstFlange => 1,
            Self::SecondRoll => 2,
            Self::SecondFlange => 3,
            Self::Closeout => 4,
            Self::Wall => 5,
            Self::FirstPanel => 6,
            Self::SecondPanel => 7,
        }
    }

    /// The position of the panel that this body replaces.
    pub(super) const fn source(self) -> Option<usize> {
        match self {
            Self::FirstPanel => Some(0),
            Self::SecondPanel => Some(1),
            _ => None,
        }
    }
}

impl SurfacingFeatureDefinition {
    /// The operation that makes one surface from the current sources, before `self_id`.
    pub(super) fn rolled_piece(
        &self,
        piece: RollPiece,
        snapshot: &DocumentSnapshot,
        self_id: Option<FeatureId>,
    ) -> Result<SurfacingOperation, String> {
        let (operation, _) = self.refreshed_operation(snapshot, self_id)?;
        match operation {
            SurfacingOperation::RolledEdge { mut spec } => {
                spec.piece = piece;
                Ok(SurfacingOperation::RolledEdge { spec })
            }
            other => Err(format!(
                "{piece:?} of {}: expected a rolled edge",
                other.browser_kind_name()
            )),
        }
    }
}

/// Read the panels and the curves again. The references have the curves of the first side before
/// those of the second side. The two sides of one divided panel have the same references.
pub(super) fn refresh_rolled_edge(
    spec: &mut RolledEdgeSpec,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    let mut curves = ctx.resolve_curves()?.into_iter();
    let has_two_panels = spec.has_two_panels();
    let expected: usize = match has_two_panels {
        true => spec.sides.iter().map(|side| side.curves.len()).sum(),
        false => spec.sides.first().map_or(0, |side| side.curves.len()),
    };
    if curves.len() != expected {
        return Err(format!(
            "{} contact curves: expected {expected}",
            curves.len()
        ));
    }
    let panels = if has_two_panels { 2 } else { 1 };
    for (side, source) in spec.sides.iter_mut().take(panels).zip(&ctx.refs.body_refs) {
        let (panel, parts) = surface_and_parts(ctx.snapshot, source, ctx.self_id, 0)?;
        side.panel = panel;
        side.panel_body = parts.map(|(body, _)| Box::new(body));
        side.curves = curves.by_ref().take(side.curves.len()).collect();
    }
    if let ([first, second], false) = (&mut spec.sides[..], has_two_panels) {
        second.panel.clone_from(&first.panel);
        second.panel_body.clone_from(&first.panel_body);
        second.curves.clone_from(&first.curves);
    }
    Ok(())
}

/// The feature name and the browser name of the tool that makes this rolled edge.
pub(super) fn rolled_edge_labels(spec: &RolledEdgeSpec) -> (&'static str, &'static str) {
    let has_wall = |side: &_| matches!(side, RollStart::Wall(_));
    match spec.sides.first() {
        _ if spec.gap.is_some() => ("PanelGap", "Panel Gap"),
        Some(side) if has_wall(&side.start) => ("FilletFlange", "Fillet Flange"),
        _ => ("TubeFlange", "Tube Flange"),
    }
}

#[cfg(test)]
#[path = "rolled_edge_tests.rs"]
mod tests;
