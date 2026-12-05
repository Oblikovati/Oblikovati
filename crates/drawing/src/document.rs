// SPDX-License-Identifier: GPL-2.0-only
//! Encapsulated `DrawingDocument` Aggregate Root, sheets, views, annotations, styles, and `.opd` codec.

use oblikovati_assets::DocumentAssets;
use oblikovati_foundation::{
    Document, DocumentBase, DocumentId, DocumentKind, DomainError, ParameterId, RawPackageSections,
};
use oblikovati_parameters::ParameterSheet;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Standard ISO or custom drawing sheet dimensions (in millimeters).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum SheetSize {
    A4,
    A3,
    A2,
    A1,
    A0,
    Custom { width_mm: f64, height_mm: f64 },
}

impl SheetSize {
    pub fn dimensions_mm(self) -> (f64, f64) {
        match self {
            Self::A4 => (297.0, 210.0),
            Self::A3 => (420.0, 297.0),
            Self::A2 => (594.0, 420.0),
            Self::A1 => (841.0, 594.0),
            Self::A0 => (1189.0, 841.0),
            Self::Custom {
                width_mm,
                height_mm,
            } => (width_mm, height_mm),
        }
    }
}

/// Title block fields rendered in the corner of a drawing sheet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TitleBlock {
    pub title: String,
    pub drawn_by: String,
    pub revision: String,
    pub scale_label: String,
}

impl Default for TitleBlock {
    fn default() -> Self {
        Self {
            title: "Untitled Drawing".into(),
            drawn_by: "Engineer".into(),
            revision: "A".into(),
            scale_label: "1:1".into(),
        }
    }
}

/// Reusable sheet format template pairing paper size and title block layout.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SheetFormat {
    pub name: String,
    pub size: SheetSize,
    pub margin_mm: f64,
    pub title_block: TitleBlock,
}

impl Default for SheetFormat {
    fn default() -> Self {
        Self {
            name: "ISO A3".into(),
            size: SheetSize::A3,
            margin_mm: 10.0,
            title_block: TitleBlock::default(),
        }
    }
}

/// Drawing view recipe classification.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ViewKind {
    Base,
    Projected,
    Section,
    Detail,
}

/// Standard orthographic and isometric projection orientations.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum ViewOrientation {
    #[default]
    Front,
    Back,
    Top,
    Bottom,
    Left,
    Right,
    IsoTopRight,
}

impl ViewOrientation {
    pub fn frame_axes(self) -> ([f64; 3], [f64; 3]) {
        match self {
            Self::Front => ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
            Self::Back => ([0.0, 0.0, -1.0], [-1.0, 0.0, 0.0]),
            Self::Top => ([0.0, 1.0, 0.0], [1.0, 0.0, 0.0]),
            Self::Bottom => ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0]),
            Self::Left => ([-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            Self::Right => ([1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
            Self::IsoTopRight => ([1.0, 1.0, 1.0], [1.0, -1.0, 0.0]),
        }
    }
}

/// Display rendering style of a drawing view.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum ViewStyle {
    #[default]
    HiddenLine,
    HiddenLineRemoved,
    Shaded,
}

/// Parametric drawing view recipe anchored on a sheet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DrawingViewRecipe {
    pub id: u64,
    pub name: String,
    pub kind: ViewKind,
    pub source_doc_id: DocumentId,
    pub parent_view_id: Option<u64>,
    pub orientation: ViewOrientation,
    pub style: ViewStyle,
    pub scale: f64,
    pub origin_mm: [f64; 2],
    pub section_depth_cm: Option<f64>,
    pub detail_radius_mm: Option<f64>,
}

/// Exhaustive drawing annotation kinds (notes, dimensions, GD&T, BOM, clouds).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum AnnotationKind {
    Note {
        text: String,
    },
    Centerline {
        start_mm: [f64; 2],
        end_mm: [f64; 2],
    },
    LinearDimension {
        start_mm: [f64; 2],
        end_mm: [f64; 2],
        value_mm: f64,
    },
    FeatureControlFrame {
        symbol: String,
        tolerance_mm: f64,
        datum: String,
    },
    SurfaceTexture {
        roughness_um: f64,
        process: String,
    },
    RevisionCloud {
        vertices_mm: Vec<[f64; 2]>,
        revision: String,
    },
    PartsList {
        columns: Vec<String>,
        rows: Vec<Vec<String>>,
    },
}

/// Placed annotation on a drawing sheet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DrawingAnnotation {
    pub id: u64,
    pub sheet_id: u64,
    pub position_mm: [f64; 2],
    pub kind: AnnotationKind,
}

/// Active drafting standard and stroke/text styling for a drawing document.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DrawingStyles {
    pub standard: String,
    pub text_height_mm: f64,
    pub visible_line_weight_mm: f64,
    pub hidden_line_weight_mm: f64,
}

impl Default for DrawingStyles {
    fn default() -> Self {
        Self {
            standard: "ISO".into(),
            text_height_mm: 3.5,
            visible_line_weight_mm: 0.35,
            hidden_line_weight_mm: 0.18,
        }
    }
}

/// One sheet inside a `DrawingDocument`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DrawingSheet {
    pub id: u64,
    pub name: String,
    pub format: SheetFormat,
    pub views: Vec<DrawingViewRecipe>,
    pub annotations: Vec<DrawingAnnotation>,
}

/// Encapsulated `DrawingDocument` Aggregate Root with ZERO `pub` mutable fields (T08 #4271).
#[derive(Clone, Debug, PartialEq)]
pub struct DrawingDocument {
    base: DocumentBase,
    parameters: ParameterSheet,
    assets: DocumentAssets,
    styles: DrawingStyles,
    sheets: BTreeMap<u64, DrawingSheet>,
    sheet_order: Vec<u64>,
    active_sheet_id: u64,
    next_id: u64,
}

impl DrawingDocument {
    pub fn new(id: DocumentId, display_name: impl Into<String>) -> Self {
        let mut sheets = BTreeMap::new();
        sheets.insert(
            1,
            DrawingSheet {
                id: 1,
                name: "Sheet:1".into(),
                format: SheetFormat::default(),
                views: Vec::new(),
                annotations: Vec::new(),
            },
        );
        Self {
            base: DocumentBase::new(id, display_name),
            parameters: ParameterSheet::new(),
            assets: DocumentAssets::default(),
            styles: DrawingStyles::default(),
            sheets,
            sheet_order: vec![1],
            active_sheet_id: 1,
            next_id: 2,
        }
    }

    pub fn styles(&self) -> &DrawingStyles {
        &self.styles
    }

    pub fn set_styles(&mut self, styles: DrawingStyles) {
        self.styles = styles;
        self.base.mark_dirty();
    }

    pub fn active_sheet_id(&self) -> u64 {
        self.active_sheet_id
    }

    pub fn sheet(&self, id: u64) -> Option<&DrawingSheet> {
        self.sheets.get(&id)
    }

    pub fn sheets(&self) -> Vec<&DrawingSheet> {
        self.sheet_order
            .iter()
            .filter_map(|id| self.sheets.get(id))
            .collect()
    }

    pub fn add_sheet(&mut self, name: Option<String>, format: SheetFormat) -> u64 {
        let id = self.alloc_id();
        self.sheets.insert(
            id,
            DrawingSheet {
                id,
                name: name.unwrap_or_else(|| format!("Sheet:{id}")),
                format,
                views: Vec::new(),
                annotations: Vec::new(),
            },
        );
        self.sheet_order.push(id);
        self.active_sheet_id = id;
        self.base.mark_dirty();
        id
    }

    pub fn set_title_block(&mut self, sheet_id: u64, block: TitleBlock) -> Result<(), DomainError> {
        let sheet = self.sheet_mut(sheet_id)?;
        sheet.format.title_block = block;
        self.base.mark_dirty();
        Ok(())
    }

    pub fn add_view(
        &mut self,
        sheet_id: u64,
        mut recipe: DrawingViewRecipe,
    ) -> Result<u64, DomainError> {
        if !recipe.scale.is_finite() || recipe.scale <= 0.0 {
            return Err(DomainError::InvalidQuantity {
                operation: "DrawingView",
                detail: "view scale must be strictly positive and finite".into(),
            });
        }
        let id = self.alloc_id();
        recipe.id = id;
        let sheet = self.sheet_mut(sheet_id)?;
        if recipe.name.is_empty() {
            recipe.name = format!("View{id}");
        }
        sheet.views.push(recipe);
        self.base.mark_dirty();
        Ok(id)
    }

    pub fn add_annotation(
        &mut self,
        sheet_id: u64,
        position_mm: [f64; 2],
        kind: AnnotationKind,
    ) -> Result<u64, DomainError> {
        let id = self.alloc_id();
        let sheet = self.sheet_mut(sheet_id)?;
        sheet.annotations.push(DrawingAnnotation {
            id,
            sheet_id,
            position_mm,
            kind,
        });
        self.base.mark_dirty();
        Ok(id)
    }

    pub fn find_view(&self, view_id: u64) -> Option<&DrawingViewRecipe> {
        self.sheets
            .values()
            .flat_map(|s| s.views.iter())
            .find(|v| v.id == view_id)
    }

    fn alloc_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        id
    }

    fn sheet_mut(&mut self, id: u64) -> Result<&mut DrawingSheet, DomainError> {
        self.sheets
            .get_mut(&id)
            .ok_or_else(|| DomainError::NotFound {
                kind: "DrawingSheet",
                key: id.to_string(),
            })
    }
}

#[derive(Serialize, Deserialize)]
struct DrawingSectionYaml {
    styles: DrawingStyles,
    active_sheet_id: u64,
    sheets: Vec<DrawingSheet>,
}

impl Document for DrawingDocument {
    fn kind(&self) -> DocumentKind {
        DocumentKind::Drawing
    }

    fn base(&self) -> &DocumentBase {
        &self.base
    }

    fn base_mut(&mut self) -> &mut DocumentBase {
        &mut self.base
    }

    fn on_parameters_changed(&mut self, _changed: &[ParameterId]) -> Result<(), DomainError> {
        self.base.mark_dirty();
        Ok(())
    }

    fn encode_package(&self) -> Result<RawPackageSections, DomainError> {
        let mut raw = RawPackageSections::new(3, DocumentKind::Drawing, self.base.display_name());
        self.parameters.encode_section(&mut raw)?;
        self.assets.encode_section(&mut raw)?;
        let yaml = serde_yaml_ng::to_string(&DrawingSectionYaml {
            styles: self.styles.clone(),
            active_sheet_id: self.active_sheet_id,
            sheets: self.sheets().into_iter().cloned().collect(),
        })
        .map_err(|e| DomainError::codec("drawing", format!("YAML encode failed: {e}")))?;
        raw.sections.insert("drawing".into(), yaml);
        Ok(raw)
    }

    fn decode_package(id: DocumentId, raw: &RawPackageSections) -> Result<Self, DomainError> {
        let parameters = ParameterSheet::decode_section(raw)?;
        let assets = DocumentAssets::decode_section(raw)?;
        let mut doc = Self::new(id, raw.display_name.clone());
        doc.parameters = parameters;
        doc.assets = assets;
        if let Some(yaml) = raw.sections.get("drawing") {
            let parsed: DrawingSectionYaml = serde_yaml_ng::from_str(yaml)
                .map_err(|e| DomainError::codec("drawing", format!("YAML decode failed: {e}")))?;
            doc.styles = parsed.styles;
            doc.sheets.clear();
            doc.sheet_order.clear();
            let mut max_id = 1u64;
            for sheet in parsed.sheets {
                max_id = max_id.max(sheet.id);
                for v in &sheet.views {
                    max_id = max_id.max(v.id);
                }
                for a in &sheet.annotations {
                    max_id = max_id.max(a.id);
                }
                doc.sheet_order.push(sheet.id);
                doc.sheets.insert(sheet.id, sheet);
            }
            doc.active_sheet_id = parsed.active_sheet_id;
            doc.next_id = max_id.saturating_add(1);
        }
        Ok(doc)
    }
}
