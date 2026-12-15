// SPDX-License-Identifier: GPL-2.0-only
//! Drawing base view and annotation view-model snapshots (#4308).

use super::{
    GuiDatumFeaturePresentation, GuiDrawingBreakOutSpec, GuiDrawingBreakSpec, GuiDrawingCropSpec,
    GuiDrawingDetailSpec, GuiDrawingDimensionDefinition, GuiDrawingGeneralTableDefinition,
    GuiDrawingLeaderTextDefinition, GuiDrawingOrdinateDimension, GuiDrawingOrdinateOrigin,
    GuiDrawingOverlaySpec, GuiDrawingSectionSpec, GuiDrawingSliceSpec, GuiDrawingTablePresentation,
    GuiDrawingTextNoteDefinition, GuiDrawingViewSketchSpec, GuiNotePresentation,
    GuiRevisionCloudPresentation, GuiRevisionTagPresentation, GuiSurfaceTexturePresentation,
    format_scale,
};
use oblikovati_api::types::{
    BaseViewOrientation, DRAWING_VIEW_BASE, DRAWING_VIEW_DETAIL, DRAWING_VIEW_PROJECTED,
    DRAWING_VIEW_SECTION, DrawingViewStyle, DrawingViewType, FROM_BASE_VIEW_STYLE,
    HIDDEN_LINE_VIEW_STYLE,
};

#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingBaseViewDefinition {
    pub name: String,
    pub kind: DrawingViewType,
    pub orientation: BaseViewOrientation,
    pub scale: f64,
    pub style: DrawingViewStyle,
    pub center_x_mm: f64,
    pub center_y_mm: f64,
    pub rotation_deg: f64,
    pub label_text: String,
    pub hide_label: bool,
    pub hide_name: bool,
    pub hide_scale: bool,
    pub label_x_mm: f64,
    pub label_y_mm: f64,
    pub parent_view: Option<String>,
    pub independent_scale: bool,
    pub model_reference: Option<String>,
    pub detail: Option<GuiDrawingDetailSpec>,
    pub section: Option<GuiDrawingSectionSpec>,
    pub source_model: Option<String>,
    pub alignment_broken: bool,
    pub alignment_callout: Option<String>,
    pub breaks: Vec<GuiDrawingBreakSpec>,
    pub break_outs: Vec<GuiDrawingBreakOutSpec>,
    pub slices: Vec<GuiDrawingSliceSpec>,
    pub overlays: Vec<GuiDrawingOverlaySpec>,
    pub crop: Option<GuiDrawingCropSpec>,
    pub sketches: Vec<GuiDrawingViewSketchSpec>,
    pub display_tangent_edges: bool,
    pub projected_direction: Option<String>,
    pub fold_angle_deg: f64,
    pub section_type: Option<String>,
    pub aligned_to: Option<String>,
    pub alignment: Option<String>,
    pub justification: Option<String>,
    pub draft_size_mm: Option<[f64; 2]>,
}

impl GuiDrawingBaseViewDefinition {
    pub fn new(
        name: &str,
        orientation: BaseViewOrientation,
        scale: f64,
        center_mm: [f64; 2],
    ) -> Result<Self, String> {
        Ok(Self {
            name: name.into(),
            kind: DRAWING_VIEW_BASE,
            orientation,
            scale,
            style: HIDDEN_LINE_VIEW_STYLE,
            center_x_mm: center_mm[0],
            center_y_mm: center_mm[1],
            rotation_deg: 0.0,
            label_text: String::new(),
            hide_label: false,
            hide_name: false,
            hide_scale: false,
            label_x_mm: 0.0,
            label_y_mm: 0.0,
            parent_view: None,
            independent_scale: false,
            model_reference: None,
            detail: None,
            section: None,
            source_model: None,
            alignment_broken: false,
            alignment_callout: None,
            breaks: Vec::new(),
            break_outs: Vec::new(),
            slices: Vec::new(),
            overlays: Vec::new(),
            crop: None,
            sketches: Vec::new(),
            display_tangent_edges: false,
            projected_direction: None,
            fold_angle_deg: 0.0,
            section_type: None,
            aligned_to: None,
            alignment: None,
            justification: None,
            draft_size_mm: None,
        })
    }

    pub fn display_identifier(&self) -> &str {
        self.detail
            .as_ref()
            .map(|s| s.identifier.as_str())
            .or_else(|| self.section.as_ref().map(|s| s.identifier.as_str()))
            .unwrap_or(self.name.as_str())
    }

    pub fn scale_from_base(&self) -> bool {
        if let Some(d) = &self.detail {
            return d.scale_from_base;
        }
        if let Some(s) = &self.section {
            return s.scale_from_base;
        }
        self.parent_view.is_some() && !self.independent_scale
    }

    pub fn resolved_model_reference<'a>(
        &'a self,
        views: &'a [Self],
        default_ref: &'a str,
    ) -> &'a str {
        let own = self
            .model_reference
            .as_deref()
            .or(self.source_model.as_deref())
            .filter(|r| !r.is_empty());
        if let Some(r) = own {
            return r;
        }
        self.parent_view
            .as_deref()
            .and_then(|p| views.iter().find(|v| v.name == p))
            .and_then(|p| p.model_reference.as_deref().or(p.source_model.as_deref()))
            .filter(|r| !r.is_empty())
            .unwrap_or(default_ref)
    }

    pub fn resolved_style(&self, views: &[Self]) -> DrawingViewStyle {
        if self.style != FROM_BASE_VIEW_STYLE {
            return self.style;
        }
        self.parent_view
            .as_deref()
            .and_then(|p| views.iter().find(|v| v.name == p))
            .map(|p| p.style)
            .filter(|s| *s != FROM_BASE_VIEW_STYLE)
            .unwrap_or(HIDDEN_LINE_VIEW_STYLE)
    }

    pub fn label(&self) -> String {
        if self.hide_label {
            return String::new();
        }
        if !self.label_text.is_empty() {
            return self.label_text.clone();
        }
        let title = match self.kind {
            k if k == DRAWING_VIEW_DETAIL => format!("DETAIL {}", self.display_identifier()),
            k if k == DRAWING_VIEW_SECTION => {
                let id = self.display_identifier();
                format!("SECTION {id}-{id}")
            }
            k if k == DRAWING_VIEW_PROJECTED && self.alignment_broken => {
                let callout = self.alignment_callout.as_deref().unwrap_or("A");
                format!("VIEW {callout}-{callout}")
            }
            _ => self.name.clone(),
        };
        let scale_text = format!("SCALE {}", format_scale(self.scale));
        match (self.show_name(), self.show_scale()) {
            (true, true) => format!("{title}  {scale_text}"),
            (true, false) => title,
            (false, true) => scale_text,
            (false, false) => String::new(),
        }
    }

    pub fn show_label(&self) -> bool {
        !self.hide_label
    }
    pub fn show_name(&self) -> bool {
        !self.hide_name
    }
    pub fn show_scale(&self) -> bool {
        !self.hide_scale
    }
    pub fn label_position_mm(&self) -> [f64; 2] {
        [self.label_x_mm, self.label_y_mm]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GuiDrawingAnnotationDefinition {
    Centerlines {
        name: String,
        view_name: String,
    },
    FeatureControlFrame {
        name: String,
        table_presentation: Option<GuiDrawingTablePresentation>,
    },
    SurfaceTexture {
        name: String,
        table_presentation: Option<GuiDrawingTablePresentation>,
        presentation: Option<GuiSurfaceTexturePresentation>,
    },
    DatumFeature {
        name: String,
        table_presentation: Option<GuiDrawingTablePresentation>,
        presentation: Option<GuiDatumFeaturePresentation>,
    },
    PartsList {
        name: String,
        x_mm: f64,
        y_mm: f64,
    },
    Note {
        name: String,
        presentation: Option<GuiNotePresentation>,
    },
    CustomTable {
        name: String,
        x_mm: f64,
        y_mm: f64,
        table_presentation: Option<GuiDrawingTablePresentation>,
    },
    RevisionTable {
        name: String,
        x_mm: f64,
        y_mm: f64,
        table_presentation: Option<GuiDrawingTablePresentation>,
    },
    RevisionTag {
        name: String,
        presentation: Option<GuiRevisionTagPresentation>,
    },
    RevisionCloud {
        name: String,
        presentation: Option<GuiRevisionCloudPresentation>,
    },
    Dimension(Box<GuiDrawingDimensionDefinition>),
    OrdinateOrigin(Box<GuiDrawingOrdinateOrigin>),
    OrdinateDimension(Box<GuiDrawingOrdinateDimension>),
    LeaderText(Box<GuiDrawingLeaderTextDefinition>),
    GeneralTable(Box<GuiDrawingGeneralTableDefinition>),
    TextNote(Box<GuiDrawingTextNoteDefinition>),
    Markup {
        name: String,
    },
}

impl GuiDrawingAnnotationDefinition {
    pub fn name(&self) -> &str {
        match self {
            Self::Centerlines { name, .. }
            | Self::FeatureControlFrame { name, .. }
            | Self::SurfaceTexture { name, .. }
            | Self::DatumFeature { name, .. }
            | Self::PartsList { name, .. }
            | Self::Note { name, .. }
            | Self::CustomTable { name, .. }
            | Self::RevisionTable { name, .. }
            | Self::RevisionTag { name, .. }
            | Self::RevisionCloud { name, .. }
            | Self::Markup { name } => name,
            Self::Dimension(d) => &d.name,
            Self::OrdinateOrigin(o) => &o.name,
            Self::OrdinateDimension(d) => &d.name,
            Self::LeaderText(l) => &l.name,
            Self::GeneralTable(t) => &t.name,
            Self::TextNote(n) => &n.name,
        }
    }

    pub fn authored_table_presentation(&self) -> Option<GuiDrawingTablePresentation> {
        match self {
            Self::FeatureControlFrame {
                table_presentation, ..
            }
            | Self::SurfaceTexture {
                table_presentation, ..
            }
            | Self::DatumFeature {
                table_presentation, ..
            }
            | Self::CustomTable {
                table_presentation, ..
            }
            | Self::RevisionTable {
                table_presentation, ..
            } => table_presentation.clone(),
            _ => None,
        }
    }

    pub fn surface_texture_presentation(&self) -> Option<&GuiSurfaceTexturePresentation> {
        match self {
            Self::SurfaceTexture { presentation, .. } => presentation.as_ref(),
            _ => None,
        }
    }

    pub fn datum_feature_presentation(&self) -> Option<&GuiDatumFeaturePresentation> {
        match self {
            Self::DatumFeature { presentation, .. } => presentation.as_ref(),
            _ => None,
        }
    }

    pub fn note_presentation(&self) -> Option<&GuiNotePresentation> {
        match self {
            Self::Note { presentation, .. } => presentation.as_ref(),
            _ => None,
        }
    }

    pub fn revision_tag_presentation(&self) -> Option<&GuiRevisionTagPresentation> {
        match self {
            Self::RevisionTag { presentation, .. } => presentation.as_ref(),
            _ => None,
        }
    }

    pub fn revision_cloud_presentation(&self) -> Option<&GuiRevisionCloudPresentation> {
        match self {
            Self::RevisionCloud { presentation, .. } => presentation.as_ref(),
            _ => None,
        }
    }
}
