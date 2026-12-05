// SPDX-License-Identifier: GPL-2.0-only
//! `oblikovati-drawing` Bounded Context: `DrawingDocument` Aggregate Root,
//! sheets/views/annotations/styles, direct Martensite HLR projection, and FeatureSlices.

mod document;
mod hlr;
mod slices;
mod wire;

pub use document::{
    AnnotationKind, DrawingAnnotation, DrawingDocument, DrawingSheet, DrawingStyles,
    DrawingViewRecipe, SheetFormat, SheetSize, TitleBlock, ViewKind, ViewOrientation, ViewStyle,
};
pub use hlr::{DrawingProjectionService, ProjectedEdgeKind, ProjectedSegment2D, ProjectedView};
pub use slices::{
    DrawingCommandKind, DrawingCommandSlice, drawing_command_slice, register_drawing_commands,
};
pub use wire::{dispatch_drawing_wire, drawing_wire_methods};
