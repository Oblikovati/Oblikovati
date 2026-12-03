// SPDX-License-Identifier: GPL-2.0-only
//! Surface & NURBS pick filter modes for Advanced Surfacing (M49, #4248).

use super::{SelectionFilter, SelectionKind};
use std::collections::BTreeSet;

/// The six foundational surfacing & NURBS pick categories (`#4248`).
pub const SURFACING_PICK_KINDS: [SelectionKind; 6] = [
    SelectionKind::Curve,
    SelectionKind::Surface,
    SelectionKind::ControlVertex,
    SelectionKind::Hull,
    SelectionKind::TrimEdge,
    SelectionKind::Construction,
];

/// Active pick filter preset for Advanced Surfacing tools and viewport selection (`#4248`).
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SurfacePickFilter {
    #[default]
    All,
    Curve,
    Surface,
    Cv,
    Hull,
    TrimEdge,
    Construction,
    Custom(BTreeSet<SelectionKind>),
}

impl SurfacePickFilter {
    /// Parse a canonical wire/CLI filter name; example: `SurfacePickFilter::parse("trim-edge")?`.
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "all" | "object" => Ok(Self::All),
            "curve" => Ok(Self::Curve),
            "surface" => Ok(Self::Surface),
            "cv" | "control-vertex" => Ok(Self::Cv),
            "hull" => Ok(Self::Hull),
            "trim-edge" | "trim_edge" | "edge" => Ok(Self::TrimEdge),
            "construction" => Ok(Self::Construction),
            other => Err(format!(
                "surface pick filter {other:?}: expected all, curve, surface, cv, hull, trim-edge, or construction"
            )),
        }
    }

    /// Return the canonical identifier string for this filter mode.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Curve => "curve",
            Self::Surface => "surface",
            Self::Cv => "cv",
            Self::Hull => "hull",
            Self::TrimEdge => "trim-edge",
            Self::Construction => "construction",
            Self::Custom(_) => "custom",
        }
    }

    /// Convert this surfacing filter mode into the shared `SelectionFilter` contract.
    /// Example: `SurfacePickFilter::Cv.selection_filter().accepts(SelectionKind::ControlVertex)`.
    pub fn selection_filter(&self) -> SelectionFilter {
        use SelectionKind::*;
        match self {
            Self::All => SelectionFilter::All,
            Self::Curve => SelectionFilter::only([Curve]),
            Self::Surface => SelectionFilter::only([Surface, Face]),
            Self::Cv => SelectionFilter::only([ControlVertex]),
            Self::Hull => SelectionFilter::only([Hull]),
            Self::TrimEdge => SelectionFilter::only([TrimEdge, Edge]),
            Self::Construction => {
                SelectionFilter::only([Construction, WorkPlane, WorkAxis, WorkPoint])
            }
            Self::Custom(kinds) if kinds.is_empty() => SelectionFilter::None,
            Self::Custom(kinds) => SelectionFilter::only(kinds.iter().copied()),
        }
    }

    /// Check whether a candidate `SelectionKind` passes this surfacing pick filter.
    pub fn accepts(&self, kind: SelectionKind) -> bool {
        self.selection_filter().accepts(kind)
    }

    /// Toggle a single `SelectionKind` in this filter, promoting presets to `Custom` as needed.
    pub fn toggle_kind(&mut self, kind: SelectionKind) {
        let mut set: BTreeSet<SelectionKind> = match self.selection_filter() {
            SelectionFilter::All => SURFACING_PICK_KINDS.into_iter().collect(),
            SelectionFilter::None => BTreeSet::new(),
            SelectionFilter::Only(existing) => existing,
        };
        if !set.remove(&kind) {
            set.insert(kind);
        }
        *self = Self::Custom(set);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_surface_pick_mode_filters_its_target_kinds() {
        assert!(SurfacePickFilter::All.accepts(SelectionKind::ControlVertex));
        assert!(SurfacePickFilter::Curve.accepts(SelectionKind::Curve));
        assert!(!SurfacePickFilter::Curve.accepts(SelectionKind::Surface));

        assert!(SurfacePickFilter::Surface.accepts(SelectionKind::Surface));
        assert!(SurfacePickFilter::Surface.accepts(SelectionKind::Face));
        assert!(!SurfacePickFilter::Surface.accepts(SelectionKind::ControlVertex));

        assert!(SurfacePickFilter::Cv.accepts(SelectionKind::ControlVertex));
        assert!(!SurfacePickFilter::Cv.accepts(SelectionKind::Hull));

        assert!(SurfacePickFilter::Hull.accepts(SelectionKind::Hull));
        assert!(!SurfacePickFilter::Hull.accepts(SelectionKind::ControlVertex));

        assert!(SurfacePickFilter::TrimEdge.accepts(SelectionKind::TrimEdge));
        assert!(SurfacePickFilter::TrimEdge.accepts(SelectionKind::Edge));
        assert!(!SurfacePickFilter::TrimEdge.accepts(SelectionKind::Curve));

        assert!(SurfacePickFilter::Construction.accepts(SelectionKind::Construction));
        assert!(SurfacePickFilter::Construction.accepts(SelectionKind::WorkPlane));
        assert!(!SurfacePickFilter::Construction.accepts(SelectionKind::Surface));
    }

    #[test]
    fn parse_and_toggle_work_predictably() {
        assert_eq!(
            SurfacePickFilter::parse("cv").unwrap(),
            SurfacePickFilter::Cv
        );
        assert_eq!(
            SurfacePickFilter::parse("trim-edge").unwrap(),
            SurfacePickFilter::TrimEdge
        );
        assert!(SurfacePickFilter::parse("bogus").is_err());

        let mut filter = SurfacePickFilter::Cv;
        filter.toggle_kind(SelectionKind::Hull);
        assert!(filter.accepts(SelectionKind::ControlVertex));
        assert!(filter.accepts(SelectionKind::Hull));
        assert!(!filter.accepts(SelectionKind::Surface));
        assert_eq!(filter.as_str(), "custom");
    }
}
