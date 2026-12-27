// SPDX-License-Identifier: GPL-2.0-only
//! Authored sheet annotations and the placement of their labels.
use super::{DrawingError, DrawingRevisionRow, validation::require_label};
use serde::{Deserialize, Serialize};

/// A supported annotation definition in the Go drawing-recipe shape.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", deny_unknown_fields)]
pub enum DrawingAnnotationDefinition {
    #[serde(rename = "centerline")]
    Centerlines {
        name: String,
        #[serde(rename = "viewName")]
        view_name: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        characteristic: Option<String>,
        #[serde(
            rename = "materialRemoval",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        material_removal: Option<String>,
    },
    #[serde(rename = "featureControlFrame")]
    FeatureControlFrame {
        name: String,
        #[serde(rename = "xmm", default)]
        x_mm: f64,
        #[serde(rename = "ymm", default)]
        y_mm: f64,
        #[serde(with = "super::spelling::geometric_characteristic")]
        characteristic: oblikovati_api::types::GeometricCharacteristic,
        tolerance: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        datums: Vec<String>,
        #[serde(
            rename = "materialRemoval",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        material_removal: Option<String>,
    },
    #[serde(rename = "surfaceTexture")]
    SurfaceTexture {
        name: String,
        #[serde(rename = "xmm", default)]
        x_mm: f64,
        #[serde(rename = "ymm", default)]
        y_mm: f64,
        #[serde(rename = "tag", default, skip_serializing_if = "String::is_empty")]
        roughness: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        characteristic: Option<String>,
        #[serde(
            rename = "materialRemoval",
            default,
            with = "super::spelling::material_removal"
        )]
        removal: oblikovati_api::types::MaterialRemoval,
    },
    #[serde(rename = "datumFeature")]
    DatumFeature {
        name: String,
        #[serde(rename = "xmm", default)]
        x_mm: f64,
        #[serde(rename = "ymm", default)]
        y_mm: f64,
        #[serde(rename = "tag")]
        letter: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        characteristic: Option<String>,
        #[serde(
            rename = "materialRemoval",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        material_removal: Option<String>,
    },
    /// A parts list whose rows must be resolved from the referenced model's BOM.
    #[serde(rename = "partsList")]
    PartsList {
        name: String,
        #[serde(rename = "xmm", default)]
        x_mm: f64,
        #[serde(rename = "ymm", default)]
        y_mm: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        characteristic: Option<String>,
        #[serde(
            rename = "materialRemoval",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        material_removal: Option<String>,
    },
    #[serde(rename = "drawingNote")]
    Note {
        name: String,
        #[serde(rename = "xmm", default)]
        x_mm: f64,
        #[serde(rename = "ymm", default)]
        y_mm: f64,
        #[serde(rename = "widthMm", default)]
        leader_x_mm: f64,
        #[serde(rename = "heightMm", default)]
        leader_y_mm: f64,
        #[serde(rename = "tag")]
        text: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        characteristic: Option<String>,
        #[serde(
            rename = "materialRemoval",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        material_removal: Option<String>,
    },
    #[serde(rename = "customTable")]
    CustomTable {
        name: String,
        #[serde(rename = "xmm", default)]
        x_mm: f64,
        #[serde(rename = "ymm", default)]
        y_mm: f64,
        headers: Vec<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        rows: Vec<Option<Vec<String>>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        characteristic: Option<String>,
        #[serde(
            rename = "materialRemoval",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        material_removal: Option<String>,
    },
    #[serde(rename = "revisionTable")]
    RevisionTable {
        name: String,
        #[serde(rename = "xmm", default)]
        x_mm: f64,
        #[serde(rename = "ymm", default)]
        y_mm: f64,
        revisions: Vec<DrawingRevisionRow>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        characteristic: Option<String>,
        #[serde(
            rename = "materialRemoval",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        material_removal: Option<String>,
    },
    #[serde(rename = "revisionTag")]
    RevisionTag {
        name: String,
        #[serde(rename = "xmm", default)]
        x_mm: f64,
        #[serde(rename = "ymm", default)]
        y_mm: f64,
        #[serde(rename = "tag")]
        revision: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        characteristic: Option<String>,
        #[serde(
            rename = "materialRemoval",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        material_removal: Option<String>,
    },
    #[serde(rename = "revisionCloud")]
    RevisionCloud {
        name: String,
        #[serde(rename = "xmm", default)]
        x_mm: f64,
        #[serde(rename = "ymm", default)]
        y_mm: f64,
        #[serde(rename = "widthMm")]
        width_mm: f64,
        #[serde(rename = "heightMm")]
        height_mm: f64,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        tag: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        characteristic: Option<String>,
        #[serde(
            rename = "materialRemoval",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        material_removal: Option<String>,
    },
    #[serde(rename = "generalDimension")]
    Dimension(Box<super::DrawingDimensionDefinition>),
    #[serde(rename = "ordinateOrigin")]
    OrdinateOrigin(Box<super::DrawingOrdinateOrigin>),
    #[serde(rename = "ordinateDimension")]
    OrdinateDimension(Box<super::DrawingOrdinateDimension>),
    #[serde(rename = "leaderText")]
    LeaderText(Box<super::DrawingLeaderTextDefinition>),
    #[serde(rename = "generalTable")]
    GeneralTable(Box<super::DrawingGeneralTableDefinition>),
    #[serde(rename = "textNote")]
    TextNote(Box<super::DrawingTextNoteDefinition>),
    #[serde(rename = "markup")]
    Markup(Box<super::DrawingMarkupAnnotation>),
}
impl DrawingAnnotationDefinition {
    /// Define a parts list without inventing BOM rows; example: `DrawingAnnotationDefinition::parts_list("Parts", [40., 200.])?`.
    pub fn parts_list(name: &str, position: [f64; 2]) -> Result<Self, DrawingError> {
        let value = Self::PartsList {
            name: name.into(),
            x_mm: position[0],
            y_mm: position[1],
            characteristic: None,
            material_removal: None,
        };
        value.validate()?;
        Ok(value)
    }
    /// Read the annotation name; example: `definition.name()` returns `"Parts"`.
    pub fn name(&self) -> &str {
        match self {
            Self::PartsList { name, .. }
            | Self::Note { name, .. }
            | Self::CustomTable { name, .. }
            | Self::RevisionTable { name, .. }
            | Self::RevisionTag { name, .. }
            | Self::DatumFeature { name, .. }
            | Self::RevisionCloud { name, .. }
            | Self::SurfaceTexture { name, .. }
            | Self::FeatureControlFrame { name, .. }
            | Self::Centerlines { name, .. } => name,
            _ => self.structured_name(),
        }
    }

    fn structured_name(&self) -> &str {
        match self {
            Self::Dimension(dim) => &dim.name,
            Self::OrdinateOrigin(origin) => &origin.name,
            Self::OrdinateDimension(dim) => &dim.name,
            Self::LeaderText(leader) => &leader.name,
            Self::GeneralTable(table) => &table.name,
            Self::TextNote(note) => &note.name,
            Self::Markup(markup) => &markup.name,
            _ => "",
        }
    }
    /// Check whether a definition requires a model, as a parts list does.
    pub fn requires_model(&self) -> bool {
        matches!(self, Self::PartsList { .. })
    }
    pub(super) fn validate(&self) -> Result<(), DrawingError> {
        self.validate_content()?;
        require_label("annotation name", self.name())?;
        let (point, leader) = self.anchor_points();
        let (characteristic, material_removal) = self.recipe_defaults();
        validate_recipe_defaults(characteristic, material_removal)?;
        if point
            .into_iter()
            .chain(leader)
            .any(|value| !value.is_finite())
        {
            return Err(DrawingError(format!(
                "annotation {:?} point {point:?}, leader {leader:?}: expected finite sheet coordinates",
                self.name()
            )));
        }
        Ok(())
    }

    fn anchor_points(&self) -> ([f64; 2], [f64; 2]) {
        match self {
            Self::Centerlines { .. } => ([0., 0.], [0., 0.]),
            Self::FeatureControlFrame { x_mm, y_mm, .. }
            | Self::SurfaceTexture { x_mm, y_mm, .. }
            | Self::CustomTable { x_mm, y_mm, .. }
            | Self::PartsList { x_mm, y_mm, .. }
            | Self::RevisionTable { x_mm, y_mm, .. }
            | Self::RevisionTag { x_mm, y_mm, .. }
            | Self::RevisionCloud { x_mm, y_mm, .. }
            | Self::DatumFeature { x_mm, y_mm, .. } => ([*x_mm, *y_mm], [0., 0.]),
            _ => self.structured_anchor_points(),
        }
    }

    fn structured_anchor_points(&self) -> ([f64; 2], [f64; 2]) {
        match self {
            Self::Note {
                x_mm,
                y_mm,
                leader_x_mm,
                leader_y_mm,
                ..
            } => ([*x_mm, *y_mm], [*leader_x_mm, *leader_y_mm]),
            Self::Dimension(d) => (d.text_position_mm, d.anchor_start_mm),
            Self::OrdinateOrigin(o) => (o.origin_mm, [0., 0.]),
            Self::OrdinateDimension(d) => (d.text_position_mm, d.target_mm),
            Self::LeaderText(l) => (l.text_anchor_mm(), l.arrow_tip_mm()),
            Self::GeneralTable(t) => (t.origin_mm, [0., 0.]),
            Self::TextNote(n) => (n.position_mm, [0., 0.]),
            Self::Markup(m) => (m.position_mm, m.leader_mm),
            _ => ([0., 0.], [0., 0.]),
        }
    }

    fn recipe_defaults(&self) -> (Option<&str>, Option<&str>) {
        match self {
            Self::FeatureControlFrame {
                material_removal, ..
            } => (None, material_removal.as_deref()),
            Self::SurfaceTexture { characteristic, .. } => (characteristic.as_deref(), None),
            _ => self.shared_recipe_defaults(),
        }
    }

    fn shared_recipe_defaults(&self) -> (Option<&str>, Option<&str>) {
        match self {
            Self::Centerlines {
                characteristic,
                material_removal,
                ..
            }
            | Self::CustomTable {
                characteristic,
                material_removal,
                ..
            }
            | Self::PartsList {
                characteristic,
                material_removal,
                ..
            } => (characteristic.as_deref(), material_removal.as_deref()),
            _ => self.revision_recipe_defaults(),
        }
    }

    fn revision_recipe_defaults(&self) -> (Option<&str>, Option<&str>) {
        match self {
            Self::RevisionTable {
                characteristic,
                material_removal,
                ..
            }
            | Self::RevisionTag {
                characteristic,
                material_removal,
                ..
            }
            | Self::RevisionCloud {
                characteristic,
                material_removal,
                ..
            } => (characteristic.as_deref(), material_removal.as_deref()),
            _ => self.note_recipe_defaults(),
        }
    }

    fn note_recipe_defaults(&self) -> (Option<&str>, Option<&str>) {
        match self {
            Self::DatumFeature {
                characteristic,
                material_removal,
                ..
            }
            | Self::Note {
                characteristic,
                material_removal,
                ..
            } => (characteristic.as_deref(), material_removal.as_deref()),
            _ => (None, None),
        }
    }

    fn validate_content(&self) -> Result<(), DrawingError> {
        match self {
            Self::Centerlines { view_name, .. } => require_label("centerline view name", view_name),
            Self::FeatureControlFrame {
                characteristic,
                tolerance,
                datums,
                ..
            } => super::feature_control_frame::validate_frame(*characteristic, tolerance, datums),
            Self::DatumFeature { letter, .. } => require_label("datum letter", letter),
            Self::PartsList { .. } => Ok(()),
            Self::Note { text, .. } => require_label("note text", text),
            Self::CustomTable { headers, rows, .. } => super::table::validate_cells(headers, rows),
            Self::RevisionTable { revisions, .. } => super::revision::validate_rows(revisions),
            Self::RevisionTag { revision, .. } => require_label("revision tag", revision),
            _ => self.validate_symbol_or_structured(),
        }
    }

    fn validate_symbol_or_structured(&self) -> Result<(), DrawingError> {
        match self {
            Self::SurfaceTexture {
                roughness, removal, ..
            } => super::surface_texture::validate_texture(roughness, *removal),
            Self::RevisionCloud {
                x_mm,
                y_mm,
                width_mm,
                height_mm,
                tag,
                ..
            } => {
                super::revision_cloud::validate_cloud([*x_mm, *y_mm], [*width_mm, *height_mm], tag)
            }
            _ => self.validate_structured_content(),
        }
    }

    fn validate_structured_content(&self) -> Result<(), DrawingError> {
        match self {
            Self::Dimension(d) => {
                validate_dim_value("dimension", &d.name, &d.view_name, d.model_value_mm)
            }
            Self::OrdinateOrigin(o) => require_label("ordinate origin view name", &o.view_name),
            Self::OrdinateDimension(d) => validate_ordinate_dim(d),
            Self::LeaderText(l) => l.validate(),
            Self::GeneralTable(t) => t.validate(),
            Self::TextNote(n) => n.validate(),
            Self::Markup(m) => m.validate(),
            _ => Ok(()),
        }
    }
}

fn validate_ordinate_dim(d: &super::DrawingOrdinateDimension) -> Result<(), DrawingError> {
    require_label("ordinate origin name", &d.origin_name)?;
    validate_dim_value(
        "ordinate dimension",
        &d.name,
        &d.view_name,
        d.model_value_mm,
    )
}

fn validate_dim_value(
    kind: &str,
    name: &str,
    view_name: &str,
    value_mm: f64,
) -> Result<(), DrawingError> {
    require_label(&format!("{kind} view name"), view_name)?;
    if !value_mm.is_finite() || value_mm < 0.0 {
        return Err(DrawingError(format!(
            "{kind} {name:?} model value {value_mm}: expected finite non-negative mm"
        )));
    }
    Ok(())
}

pub(super) fn unique_name(requested: &str, annotations: &[DrawingAnnotationDefinition]) -> String {
    let exists = |name: &str| {
        annotations
            .iter()
            .any(|annotation| annotation.name() == name)
    };
    if !requested.is_empty() && !exists(requested) {
        return requested.into();
    }
    let mut number = annotations.len() + 1;
    loop {
        let name = format!("NOTE:{number}");
        if !exists(&name) {
            return name;
        }
        number += 1;
    }
}

fn validate_recipe_defaults(
    characteristic: Option<&str>,
    material_removal: Option<&str>,
) -> Result<(), DrawingError> {
    if characteristic.is_some_and(|value| value != "enum(?)")
        || material_removal.is_some_and(|value| value != "any")
    {
        return Err(DrawingError(format!(
            "annotation characteristic {characteristic:?}, material removal {material_removal:?}: expected the Go default values"
        )));
    }
    Ok(())
}
