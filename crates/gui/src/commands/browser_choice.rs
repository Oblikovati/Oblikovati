// SPDX-License-Identifier: GPL-2.0-only
/// What a press on a browser row other than a feature or sketch asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiBrowserChoice {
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
    /// Store the current camera in the active part view.
    SavePartViewCamera(u64),
    /// Restore a view's saved camera to the viewport.
    RestorePartViewCamera(u64),
    /// Change automatic camera capture for a part view.
    PartViewAutosave {
        id: u64,
        enabled: bool,
    },
    /// Set whether a part view is published.
    PublishPartView {
        id: u64,
        published: bool,
    },
    /// Set the active view's annotation ratio; zero numerator selects Auto.
    PartViewAnnotationScale {
        id: u64,
        numerator: u32,
        denominator: u32,
        custom: bool,
    },
    /// Show or hide every resolved body in the active part view.
    PartViewBodyVisibility {
        id: u64,
        visible: bool,
    },
    /// Create and activate a new model-state member.
    CreateModelState,
    /// Copy a member without activating the copy.
    CopyModelState(u64),
    /// Rename one document-owned member.
    RenameModelState {
        id: u64,
        name: String,
    },
    /// Activate a document-owned model state.
    ActivateModelState(u64),
    /// Activate a member row from the document's iPart Table.
    ActivateIpartMember(u64),
    /// Change whether a feature edit affects one member or all members.
    ToggleModelStateEditScope,
    /// No row stays chosen, as after a click on empty space.
    Nothing,
    /// Show this feature's dimensions in the view, or none.
    ShowFeatureDimensions(Option<oblikovati_foundation::DatumFeatureId>),
    /// Whether a sketch shows its dimensions while it is visible.
    SketchDimensionsShown {
        sketch: oblikovati_foundation::DocumentSketchId,
        shown: bool,
    },
    Root,
    /// Choose a plane, an axis, or the center point of the origin.
    Origin(oblikovati_command_core::OriginItem),
    /// Choose a placed component by its generation-scoped owner path.
    Occurrence(crate::GuiOccurrencePath),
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
    /// Open Select Other for the overlapping assembly occurrences at the last viewport pick.
    SelectOtherOpen,
    /// Toggle the dropdown candidate list in the assembly Select Other control.
    SelectOtherToggleList,
    /// Choose a specific occurrence from the assembly Select Other candidate list.
    SelectOtherChoose(crate::GuiOccurrencePath),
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
