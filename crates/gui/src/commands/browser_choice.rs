// SPDX-License-Identifier: GPL-2.0-only
use oblikovati_api::types::{
    PART_ANNOTATION_SCALE_AUTO, PART_ANNOTATION_SCALE_CUSTOM, PART_ANNOTATION_SCALE_FIXED,
    PartAnnotationScale,
};

/// The size of annotations in a part view: automatic, or a ratio of whole numbers.
///
/// ```
/// use oblikovati_gui::GuiAnnotationScale;
/// let scale = oblikovati_api::types::PartAnnotationScale::from(GuiAnnotationScale::Custom([3, 2]));
/// assert_eq!([scale.numerator, scale.denominator], [3, 2]);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiAnnotationScale {
    Auto,
    /// A ratio that has its own row in the menu.
    Fixed([u32; 2]),
    Custom([u32; 2]),
}

impl From<GuiAnnotationScale> for PartAnnotationScale {
    fn from(scale: GuiAnnotationScale) -> Self {
        let (mode, [numerator, denominator]) = match scale {
            GuiAnnotationScale::Auto => (PART_ANNOTATION_SCALE_AUTO, [0, 0]),
            GuiAnnotationScale::Fixed(ratio) => (PART_ANNOTATION_SCALE_FIXED, ratio),
            GuiAnnotationScale::Custom(ratio) => (PART_ANNOTATION_SCALE_CUSTOM, ratio),
        };
        Self {
            mode,
            numerator,
            denominator,
        }
    }
}

/// A stored option of a part design view, with its new value.
///
/// ```
/// use oblikovati_gui::{GuiBrowserChoice, GuiPartViewOption};
/// let option = GuiPartViewOption::Published(false);
/// let choice = GuiBrowserChoice::SetPartViewOption { id: 3, option };
/// assert!(matches!(choice, GuiBrowserChoice::SetPartViewOption { id: 3, .. }));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiPartViewOption {
    /// An assembly that places the part can use the view.
    Published(bool),
    /// The active view keeps each change of the camera.
    AutosaveCamera(bool),
    AnnotationScale(GuiAnnotationScale),
}

/// The sketch block that a change of the line properties is for.
///
/// ```
/// use oblikovati_gui::GuiBlockTarget;
/// assert_ne!(GuiBlockTarget::Definition("Rib".into()), GuiBlockTarget::Definition("Lug".into()));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiBlockTarget {
    /// All the placed blocks with this name.
    Definition(String),
    /// One placed block of the open sketch.
    Instance(oblikovati_foundation::SketchLocalEntityId),
}

/// A choice on the row of a layer or of a folder of layers, by its identity.
///
/// ```
/// use oblikovati_gui::{GuiBrowserChoice, GuiLayerChoice};
/// let choice = GuiBrowserChoice::Layers(GuiLayerChoice::TakeOut("c1".into()));
/// assert!(matches!(choice, GuiBrowserChoice::Layers(_)));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiLayerChoice {
    Select {
        id: String,
        /// Keep the other selected rows.
        toggle: bool,
    },
    /// Move the selected rows into this folder.
    TakeSelected(String),
    /// Move the row out of its folder.
    TakeOut(String),
    /// Delete the folder; its layers stay.
    DeleteFolder(String),
}

/// What a press on a browser row other than a feature or sketch asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiBrowserChoice {
    /// Select a placed block of the open sketch.
    Block(oblikovati_foundation::SketchLocalEntityId),
    /// Change the geometry of the definition of a placed block with the sketch tools.
    EditBlock(oblikovati_foundation::SketchLocalEntityId),
    /// The same for the row of a definition. The end of this edit also closes the sketch.
    EditBlockDefinition(String),
    /// Put more instances of a definition in the open sketch.
    PlaceBlock(String),
    /// Replace a placed block of the open sketch with its curves.
    ExplodeBlock(oblikovati_foundation::SketchLocalEntityId),
    /// Change a circular or rectangular pattern of the open sketch.
    EditSketchPattern(oblikovati_foundation::SketchLocalEntityId),
    /// Change the equations of an equation curve of the open sketch.
    EditEquationCurve(oblikovati_foundation::SketchLocalEntityId),
    /// Select a curve of the open 3D sketch.
    SpatialCurve(oblikovati_foundation::SketchLocalEntityId),
    /// Edit or suppress a feature of the open assembly.
    AssemblyFeature {
        id: u64,
        choice: crate::GuiAssemblyFeatureChoice,
    },
    /// Edit a component pattern, or change one of its elements.
    ComponentPattern {
        id: u64,
        choice: crate::GuiPatternChoice,
    },
    /// Copy a stored part design view.
    CopyPartView(u64),
    /// Rename an authored part design view.
    RenamePartView {
        id: u64,
        name: String,
    },
    /// Apply a part view to the active display.
    ActivatePartView(u64),
    /// Change the lock state of a part view.
    LockPartView {
        id: u64,
        locked: bool,
    },
    /// Change one stored option of a part view.
    SetPartViewOption {
        id: u64,
        option: GuiPartViewOption,
    },
    /// Store the current camera in the active part view.
    SavePartViewCamera(u64),
    /// Copy a member without activating the copy.
    CopyModelState(u64),
    /// Rename one document-owned member.
    RenameModelState {
        id: u64,
        name: String,
    },
    /// Activate a document-owned model state.
    ActivateModelState(u64),
    /// Drive the part with the values of another row of the iPart table.
    ActivateIpartMember(u64),
    /// No row stays chosen, as after a click on empty space.
    Nothing,
    /// Show this feature's dimensions in the view, or none.
    ShowFeatureDimensions(Option<oblikovati_foundation::DatumFeatureId>),
    /// Whether a sketch shows its dimensions while it is visible.
    SketchDimensionsShown {
        sketch: oblikovati_foundation::DocumentSketchId,
        shown: bool,
    },
    /// Give a sketch that a feature uses a row at the top level, or remove that row.
    ShareSketch {
        sketch: oblikovati_foundation::DocumentSketchId,
        shared: bool,
    },
    RenameSketch {
        sketch: oblikovati_foundation::DocumentSketchId,
        name: String,
    },
    /// Show or hide an attached point cloud.
    ScanVisible {
        name: String,
        visible: bool,
    },
    /// Remove an attached point cloud from the part.
    DeleteScan(String),
    /// Show or hide a locator in the view.
    LocatorVisible {
        id: u64,
        visible: bool,
    },
    RenameLocator {
        id: u64,
        name: String,
    },
    DeleteLocator(u64),
    /// Open the options of a locator.
    EditLocator(u64),
    /// Give the window in front the view of the camera with this name.
    ShowCamera(String),
    DeleteCamera(String),
    /// Pick the members of the group with this name.
    Group(String),
    /// Show or hide the bodies of a collection.
    LayerVisible {
        id: String,
        visible: bool,
    },
    /// Keep the bodies of a collection only as a reference.
    LayerLocked {
        id: String,
        locked: bool,
    },
    /// Remove a collection; its bodies stay.
    DeleteLayer(String),
    /// Select the row of a layer, or change the folders of the layers.
    Layers(GuiLayerChoice),
    Root,
    /// Choose a plane, an axis, or the center point of the origin.
    Origin(oblikovati_command_core::OriginItem),
    /// Choose a placed component by its generation-scoped owner path.
    Occurrence(crate::GuiOccurrencePath),
    /// Choose a plane, an axis, or the center point of the origin of a component.
    OccurrenceOrigin {
        path: crate::GuiOccurrencePath,
        item: oblikovati_command_core::OriginItem,
    },
    /// Choose a User Coordinate System owned by a placed component (#4433).
    OccurrenceUcs {
        path: crate::GuiOccurrencePath,
        id: oblikovati_foundation::DatumFeatureId,
    },
    /// A command on a constraint or a joint of the assembly.
    Relationship {
        id: crate::GuiRelationshipId,
        choice: crate::GuiRelationshipChoice,
    },
    /// Edit a component in its assembly; the path can go through subassemblies.
    EditOccurrence(crate::GuiOccurrencePath),
    /// Show the document of a component by itself.
    OpenOccurrence(crate::GuiOccurrencePath),
    /// Start Copy Components with this component.
    CopyOccurrence(crate::GuiOccurrencePath),
    /// Open the Properties window of a component.
    OccurrenceProperties(crate::GuiOccurrencePath),
    /// Change how the bill of materials counts a component.
    SetOccurrenceStructure {
        path: crate::GuiOccurrencePath,
        structure: oblikovati_api::types::BOMStructure,
    },
    /// Show the folder of the document of a component.
    OccurrenceFolder(crate::GuiOccurrencePath),
    /// Select a component and start Free Move with it.
    FreeMoveOccurrence(crate::GuiOccurrencePath),
    /// Remove a component from the open assembly.
    DeleteOccurrence(crate::GuiOccurrencePath),
    /// Change the suppression state of an assembly-owned occurrence.
    SetOccurrenceSuppressed {
        path: crate::GuiOccurrencePath,
        suppressed: bool,
    },
    /// Change the display visibility of an assembly-owned occurrence.
    SetOccurrenceVisible {
        path: crate::GuiOccurrencePath,
        visible: bool,
    },
    /// Change the enabled state of an assembly-owned occurrence.
    SetOccurrenceEnabled {
        path: crate::GuiOccurrencePath,
        enabled: bool,
    },
    /// Change the grounded state of an assembly-owned occurrence.
    SetOccurrenceGrounded {
        path: crate::GuiOccurrencePath,
        grounded: bool,
    },
    /// Create a Rigid relationship between two top-level assembly occurrences.
    AddRigidRelationship {
        first: crate::GuiOccurrencePath,
        second: crate::GuiOccurrencePath,
    },
    /// Choose a specific hit entity from the part Precision Selection ("Select Other") popup (#4364).
    PartSelectOtherChoose(usize),
    /// Dismiss the part Precision Selection ("Select Other") popup (#4364).
    PartSelectOtherDismiss,
    Body {
        key: String,
        feature: oblikovati_foundation::DatumFeatureId,
        toggle: bool,
    },
    BodyVisible {
        key: String,
        visible: bool,
    },
    /// Toggle visibility of an authored datum feature (Work Plane / Axis / Point).
    DatumVisible {
        feature: oblikovati_foundation::DatumFeatureId,
        visible: bool,
    },
    /// Let a work plane follow the size of the model, or keep its own size (#4432).
    PlaneAutoResize {
        feature: oblikovati_foundation::DatumFeatureId,
        automatic: bool,
    },
    /// Keep a work plane in its place, or let it follow its sources again (#4432).
    PlaneGrounded {
        feature: oblikovati_foundation::DatumFeatureId,
        grounded: bool,
    },
    /// Let an origin plane follow the size of the model, or keep a constant size (#4432).
    OriginAutoResize {
        item: oblikovati_command_core::OriginItem,
        automatic: bool,
    },
    /// Choose a plane, an axis, or the center point of a coordinate system of the part (#4432).
    UcsItem {
        feature: oblikovati_foundation::DatumFeatureId,
        item: oblikovati_command_core::OriginItem,
    },
    /// Track the hovered Work Plane / Work Axis / Work Point row for viewport highlighting (#4194).
    HoverDatumFeature(Option<oblikovati_foundation::DatumFeatureId>),
    /// Change one built-in origin item's document-owned visibility.
    OriginVisible {
        item: oblikovati_command_core::OriginItem,
        visible: bool,
    },
    /// Toggle a feature row in the browser's multi-selection without clearing sketches.
    ToggleFeatureSelection(oblikovati_foundation::DatumFeatureId),
    /// Delete one or more browser-selected sketches and/or features in one undoable step.
    DeleteItems {
        sketches: Vec<oblikovati_foundation::DocumentSketchId>,
        features: Vec<oblikovati_foundation::DatumFeatureId>,
    },
}
