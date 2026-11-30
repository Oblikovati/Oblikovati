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
            Self::Dimension(dim) => &dim.name,
            Self::OrdinateOrigin(origin) => &origin.name,
            Self::OrdinateDimension(dim) => &dim.name,
            Self::LeaderText(leader) => &leader.name,
            Self::GeneralTable(table) => &table.name,
            Self::TextNote(note) => &note.name,
            Self::Markup(markup) => &markup.name,
        }
    }
    /// Check whether a definition requires a model, as a parts list does.
    pub fn requires_model(&self) -> bool {
        matches!(self, Self::PartsList { .. })
    }
    pub(super) fn validate(&self) -> Result<(), DrawingError> {
        self.validate_content()?;
        require_label("annotation name", self.name())?;
        let (point, leader, characteristic, material_removal) = match self {
            Self::Centerlines {
                characteristic,
                material_removal,
                ..
            } => (
                [0., 0.],
                [0., 0.],
                characteristic.as_deref(),
                material_removal.as_deref(),
            ),
            Self::FeatureControlFrame {
                x_mm,
                y_mm,
                material_removal,
                ..
            } => ([*x_mm, *y_mm], [0., 0.], None, material_removal.as_deref()),
            Self::SurfaceTexture {
                x_mm,
                y_mm,
                characteristic,
                ..
            } => ([*x_mm, *y_mm], [0., 0.], characteristic.as_deref(), None),
            Self::CustomTable {
                x_mm,
                y_mm,
                characteristic,
                material_removal,
                ..
            }
            | Self::PartsList {
                x_mm,
                y_mm,
                characteristic,
                material_removal,
                ..
            }
            | Self::RevisionTable {
                x_mm,
                y_mm,
                characteristic,
                material_removal,
                ..
            }
            | Self::RevisionTag {
                x_mm,
                y_mm,
                characteristic,
                material_removal,
                ..
            }
            | Self::RevisionCloud {
                x_mm,
                y_mm,
                characteristic,
                material_removal,
                ..
            }
            | Self::DatumFeature {
                x_mm,
                y_mm,
                characteristic,
                material_removal,
                ..
            } => (
                [*x_mm, *y_mm],
                [0., 0.],
                characteristic.as_deref(),
                material_removal.as_deref(),
            ),
            Self::Note {
                x_mm,
                y_mm,
                leader_x_mm,
                leader_y_mm,
                characteristic,
                material_removal,
                ..
            } => (
                [*x_mm, *y_mm],
                [*leader_x_mm, *leader_y_mm],
                characteristic.as_deref(),
                material_removal.as_deref(),
            ),
            Self::Dimension(dim) => (dim.text_position_mm, dim.anchor_start_mm, None, None),
            Self::OrdinateOrigin(origin) => (origin.origin_mm, [0., 0.], None, None),
            Self::OrdinateDimension(dim) => (dim.text_position_mm, dim.target_mm, None, None),
            Self::LeaderText(leader) => {
                (leader.text_anchor_mm(), leader.arrow_tip_mm(), None, None)
            }
            Self::GeneralTable(table) => (table.origin_mm, [0., 0.], None, None),
            Self::TextNote(note) => (note.position_mm, [0., 0.], None, None),
            Self::Markup(markup) => (markup.position_mm, markup.leader_mm, None, None),
        };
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

    fn validate_content(&self) -> Result<(), DrawingError> {
        match self {
            Self::Centerlines { view_name, .. } => require_label("centerline view name", view_name),
            Self::FeatureControlFrame {
                characteristic,
                tolerance,
                datums,
                ..
            } => super::feature_control_frame::validate_frame(*characteristic, tolerance, datums),
            Self::SurfaceTexture {
                roughness, removal, ..
            } => super::surface_texture::validate_texture(roughness, *removal),
            Self::DatumFeature { letter, .. } => require_label("datum letter", letter),
            Self::PartsList { .. } => Ok(()),
            Self::Note { text, .. } => require_label("note text", text),
            Self::CustomTable { headers, rows, .. } => super::table::validate_cells(headers, rows),
            Self::RevisionTable { revisions, .. } => super::revision::validate_rows(revisions),
            Self::RevisionTag { revision, .. } => require_label("revision tag", revision),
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
            Self::Dimension(dim) => {
                require_label("dimension view name", &dim.view_name)?;
                if !dim.model_value_mm.is_finite() || dim.model_value_mm < 0.0 {
                    return Err(DrawingError(format!(
                        "dimension {:?} model value {}: expected finite non-negative mm",
                        dim.name, dim.model_value_mm
                    )));
                }
                Ok(())
            }
            Self::OrdinateOrigin(origin) => {
                require_label("ordinate origin view name", &origin.view_name)
            }
            Self::OrdinateDimension(dim) => {
                require_label("ordinate dimension view name", &dim.view_name)?;
                require_label("ordinate origin name", &dim.origin_name)?;
                if !dim.model_value_mm.is_finite() || dim.model_value_mm < 0.0 {
                    return Err(DrawingError(format!(
                        "ordinate dimension {:?} model value {}: expected finite non-negative mm",
                        dim.name, dim.model_value_mm
                    )));
                }
                Ok(())
            }
            Self::LeaderText(leader) => leader.validate(),
            Self::GeneralTable(table) => table.validate(),
            Self::TextNote(note) => note.validate(),
            Self::Markup(markup) => markup.validate(),
        }
    }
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
