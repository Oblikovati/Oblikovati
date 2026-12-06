// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive registration and enums for all 27 2D sketch tools and 11 sketch constraints.

mod constraint_meta;
mod constraint_slice;
mod tool_eval;
mod tool_meta;
mod tool_panel;
mod tool_session;
mod tool_slice;

pub use constraint_slice::{SketchConstraintRecipe, SketchConstraintSlice};
pub use tool_eval::{SketchEvalContext, SketchEvalOutput, SketchToolRecipe};
pub use tool_slice::SketchToolSlice;

use oblikovati_command_core::{
    BindingError, CommandCatalog, CommandError, CommandRepl, CommandSlice, KeyboardRouter,
    ToolLaunchMode,
};
use serde::{Deserialize, Serialize};

/// Every user-facing 2D sketch geometry, modify, block, pattern, and project tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SketchToolKind {
    Line,
    MidpointLine,
    Rectangle,
    CenterRectangle,
    ThreePointRectangle,
    ThreePointCenterRectangle,
    Circle,
    ThreePointCircle,
    ThreePointArc,
    CenterPointArc,
    Point,
    Ellipse,
    Fillet,
    Chamfer,
    Split,
    Offset,
    Polygon,
    StraightSlot,
    ArcSlot,
    Spline,
    Text,
    ProjectGeometry,
    CreateBlock,
    PlaceBlock,
    ExplodeBlock,
    RectangularPattern,
    Move,
}

impl SketchToolKind {
    /// Complete ordered catalog of all 27 sketch tools.
    pub const ALL: &'static [Self] = &[
        Self::Line,
        Self::MidpointLine,
        Self::Rectangle,
        Self::CenterRectangle,
        Self::ThreePointRectangle,
        Self::ThreePointCenterRectangle,
        Self::Circle,
        Self::ThreePointCircle,
        Self::ThreePointArc,
        Self::CenterPointArc,
        Self::Point,
        Self::Ellipse,
        Self::Fillet,
        Self::Chamfer,
        Self::Split,
        Self::Offset,
        Self::Polygon,
        Self::StraightSlot,
        Self::ArcSlot,
        Self::Spline,
        Self::Text,
        Self::ProjectGeometry,
        Self::CreateBlock,
        Self::PlaceBlock,
        Self::ExplodeBlock,
        Self::RectangularPattern,
        Self::Move,
    ];
}

/// Every geometric and dimensional sketch constraint vertical slice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SketchConstraintKind {
    Coincident,
    Collinear,
    Concentric,
    Equal,
    Fix,
    Horizontal,
    Vertical,
    Parallel,
    Perpendicular,
    Tangent,
    GeneralDimension,
}

impl SketchConstraintKind {
    /// Complete ordered catalog of all 11 sketch constraints and `GeneralDimension`.
    pub const ALL: &'static [Self] = &[
        Self::Coincident,
        Self::Collinear,
        Self::Concentric,
        Self::Equal,
        Self::Fix,
        Self::Horizontal,
        Self::Vertical,
        Self::Parallel,
        Self::Perpendicular,
        Self::Tangent,
        Self::GeneralDimension,
    ];
}

/// Register all 27 sketch tool slices and 11 constraint slices into `catalog` and `repl`.
pub fn register_sketch_slices(
    catalog: &mut CommandCatalog,
    repl: &mut CommandRepl,
) -> Result<(), CommandError> {
    for &kind in SketchToolKind::ALL {
        let slice = SketchToolSlice::new(kind);
        register_one_slice(&slice, catalog, repl)?;
    }
    for &kind in SketchConstraintKind::ALL {
        let slice = SketchConstraintSlice::new(kind);
        register_one_slice(&slice, catalog, repl)?;
    }
    Ok(())
}

/// Register all sketch tool and constraint bindable keyboard operations into `router`.
pub fn register_sketch_bindings(router: &mut KeyboardRouter) -> Result<(), BindingError> {
    for &kind in SketchToolKind::ALL {
        router.register_slice(&SketchToolSlice::new(kind))?;
    }
    for &kind in SketchConstraintKind::ALL {
        router.register_slice(&SketchConstraintSlice::new(kind))?;
    }
    Ok(())
}

fn register_one_slice<S: CommandSlice + Copy + 'static>(
    slice: &S,
    catalog: &mut CommandCatalog,
    repl: &mut CommandRepl,
) -> Result<(), CommandError> {
    catalog.register_slice(slice)?;
    repl.catalog_mut().register_slice(slice)?;
    if let Some(desc) = slice.command_descriptor().into_option() {
        let owned = *slice;
        repl.register_tool_factory(desc.id, move || {
            owned
                .start_tool(ToolLaunchMode::Create)
                .into_option()
                .expect("sketch slice provides an InteractiveTool")
        });
    }
    Ok(())
}
