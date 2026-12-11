// SPDX-License-Identifier: GPL-2.0-only
//! Bidirectional conversions for Drawing documents, sheets, views, and annotations (#4308).

use crate::runtime::gui_dto_bridge::ToGui;
use oblikovati_gui::declarative::view_models::drawing as gui;
use oblikovati_model::drawing as model;

impl ToGui<gui::GuiDrawingSheetSketch> for model::DrawingSheetSketch {
    fn to_gui(self) -> gui::GuiDrawingSheetSketch {
        gui::GuiDrawingSheetSketch {
            name: self.name,
            entities: self
                .entities
                .into_iter()
                .map(|e| match e {
                    model::DrawingSheetSketchEntity::Line { start, end } => {
                        gui::GuiDrawingSheetSketchEntity::Line { start, end }
                    }
                    model::DrawingSheetSketchEntity::Circle { center, radius_mm } => {
                        gui::GuiDrawingSheetSketchEntity::Circle { center, radius_mm }
                    }
                    model::DrawingSheetSketchEntity::Rectangle { corner_a, corner_b } => {
                        gui::GuiDrawingSheetSketchEntity::Rectangle { corner_a, corner_b }
                    }
                    model::DrawingSheetSketchEntity::HatchRegion {
                        x_mm,
                        y_mm,
                        width_mm,
                        height_mm,
                        pattern,
                        scale_mm,
                    } => gui::GuiDrawingSheetSketchEntity::HatchRegion {
                        x_mm,
                        y_mm,
                        width_mm,
                        height_mm,
                        pattern,
                        scale_mm,
                    },
                })
                .collect(),
        }
    }
}

impl ToGui<gui::GuiDrawingBaseViewDefinition> for model::DrawingBaseViewDefinition {
    fn to_gui(self) -> gui::GuiDrawingBaseViewDefinition {
        let show_label = self.show_label();
        let show_name = self.show_name();
        let show_scale = self.show_scale();
        let label_pos = self.label_position_mm();
        let custom_label = if show_label {
            let rendered = self.label();
            // Preserve authored override text; default labels compute identically from fields.
            let mut copy = gui::GuiDrawingBaseViewDefinition {
                name: self.name.clone(),
                kind: self.kind,
                orientation: self.orientation,
                scale: self.scale,
                style: self.style,
                center_x_mm: self.center_x_mm,
                center_y_mm: self.center_y_mm,
                rotation_deg: self.rotation_deg,
                label_text: String::new(),
                hide_label: !show_label,
                hide_name: !show_name,
                hide_scale: !show_scale,
                label_x_mm: label_pos[0],
                label_y_mm: label_pos[1],
                parent_view: self.parent_view.clone(),
                independent_scale: self.independent_scale,
                model_reference: self.model_reference.clone(),
                detail: self.detail.clone().to_gui(),
                section: self.section.clone().to_gui(),
                source_model: self.source_model.clone(),
                alignment_broken: self.alignment_broken,
                alignment_callout: self.alignment_callout.clone(),
                breaks: Vec::new(),
                break_outs: Vec::new(),
                slices: Vec::new(),
                overlays: Vec::new(),
                crop: None,
                sketches: Vec::new(),
                display_tangent_edges: self.display_tangent_edges,
                projected_direction: self.projected_direction.clone(),
                fold_angle_deg: self.fold_angle_deg,
                section_type: self.section_type.clone(),
                aligned_to: self.aligned_to.clone(),
                alignment: self.alignment.clone(),
                justification: self.justification.clone(),
                draft_size_mm: self.draft_size_mm,
            };
            if copy.label() != rendered {
                copy.label_text = rendered;
            }
            copy.breaks = self.breaks.to_gui();
            copy.break_outs = self.break_outs.to_gui();
            copy.slices = self.slices.to_gui();
            copy.overlays = self.overlays.to_gui();
            copy.crop = self.crop.to_gui();
            copy.sketches = self.sketches.to_gui();
            return copy;
        } else {
            String::new()
        };
        gui::GuiDrawingBaseViewDefinition {
            name: self.name,
            kind: self.kind,
            orientation: self.orientation,
            scale: self.scale,
            style: self.style,
            center_x_mm: self.center_x_mm,
            center_y_mm: self.center_y_mm,
            rotation_deg: self.rotation_deg,
            label_text: custom_label,
            hide_label: !show_label,
            hide_name: !show_name,
            hide_scale: !show_scale,
            label_x_mm: label_pos[0],
            label_y_mm: label_pos[1],
            parent_view: self.parent_view,
            independent_scale: self.independent_scale,
            model_reference: self.model_reference,
            detail: self.detail.to_gui(),
            section: self.section.to_gui(),
            source_model: self.source_model,
            alignment_broken: self.alignment_broken,
            alignment_callout: self.alignment_callout,
            breaks: self.breaks.to_gui(),
            break_outs: self.break_outs.to_gui(),
            slices: self.slices.to_gui(),
            overlays: self.overlays.to_gui(),
            crop: self.crop.to_gui(),
            sketches: self.sketches.to_gui(),
            display_tangent_edges: self.display_tangent_edges,
            projected_direction: self.projected_direction,
            fold_angle_deg: self.fold_angle_deg,
            section_type: self.section_type,
            aligned_to: self.aligned_to,
            alignment: self.alignment,
            justification: self.justification,
            draft_size_mm: self.draft_size_mm,
        }
    }
}

impl ToGui<gui::GuiDrawingAnnotationDefinition> for model::DrawingAnnotationDefinition {
    fn to_gui(self) -> gui::GuiDrawingAnnotationDefinition {
        let table_presentation = self.authored_table_presentation().to_gui();
        let surf_pres =
            self.surface_texture_presentation()
                .map(|p| gui::GuiSurfaceTexturePresentation {
                    roughness: p.roughness.to_owned(),
                    text_center_mm: p.text_center_mm,
                    segments_mm: p.segments_mm,
                });
        let datum_pres =
            self.datum_feature_presentation()
                .map(|p| gui::GuiDatumFeaturePresentation {
                    letter: p.letter.to_owned(),
                    text_center_mm: p.text_center_mm,
                    frame_and_stem_mm: p.frame_and_stem_mm,
                    triangle_mm: p.triangle_mm,
                });
        let note_pres = self.note_presentation().map(|p| gui::GuiNotePresentation {
            text: p.text.to_owned(),
            anchor_mm: p.anchor_mm,
            leader_segments_mm: p.leader_segments_mm,
        });
        let tag_pres = self
            .revision_tag_presentation()
            .map(|p| gui::GuiRevisionTagPresentation {
                text: p.text.to_owned(),
                text_center_mm: p.text_center_mm,
                segments_mm: p.segments_mm,
            });
        match self {
            Self::Centerlines {
                name, view_name, ..
            } => gui::GuiDrawingAnnotationDefinition::Centerlines { name, view_name },
            Self::FeatureControlFrame { name, .. } => {
                gui::GuiDrawingAnnotationDefinition::FeatureControlFrame {
                    name,
                    table_presentation,
                }
            }
            Self::SurfaceTexture { name, .. } => {
                gui::GuiDrawingAnnotationDefinition::SurfaceTexture {
                    name,
                    table_presentation,
                    presentation: surf_pres,
                }
            }
            Self::DatumFeature { name, .. } => gui::GuiDrawingAnnotationDefinition::DatumFeature {
                name,
                table_presentation,
                presentation: datum_pres,
            },
            Self::PartsList {
                name, x_mm, y_mm, ..
            } => gui::GuiDrawingAnnotationDefinition::PartsList { name, x_mm, y_mm },
            Self::Note { name, .. } => gui::GuiDrawingAnnotationDefinition::Note {
                name,
                presentation: note_pres,
            },
            Self::CustomTable {
                name, x_mm, y_mm, ..
            } => gui::GuiDrawingAnnotationDefinition::CustomTable {
                name,
                x_mm,
                y_mm,
                table_presentation,
            },
            Self::RevisionTable {
                name, x_mm, y_mm, ..
            } => gui::GuiDrawingAnnotationDefinition::RevisionTable {
                name,
                x_mm,
                y_mm,
                table_presentation,
            },
            Self::RevisionTag { name, .. } => gui::GuiDrawingAnnotationDefinition::RevisionTag {
                name,
                presentation: tag_pres,
            },
            Self::RevisionCloud {
                name,
                x_mm,
                y_mm,
                width_mm,
                height_mm,
                tag,
                ..
            } => gui::GuiDrawingAnnotationDefinition::RevisionCloud {
                name,
                presentation: Some(gui::GuiRevisionCloudPresentation {
                    origin_mm: [x_mm, y_mm],
                    size_mm: [width_mm, height_mm],
                    tag,
                }),
            },
            Self::Dimension(d) => {
                gui::GuiDrawingAnnotationDefinition::Dimension(Box::new((*d).to_gui()))
            }
            Self::OrdinateOrigin(o) => {
                gui::GuiDrawingAnnotationDefinition::OrdinateOrigin(Box::new((*o).to_gui()))
            }
            Self::OrdinateDimension(d) => {
                gui::GuiDrawingAnnotationDefinition::OrdinateDimension(Box::new((*d).to_gui()))
            }
            Self::LeaderText(l) => {
                gui::GuiDrawingAnnotationDefinition::LeaderText(Box::new((*l).to_gui()))
            }
            Self::GeneralTable(t) => {
                gui::GuiDrawingAnnotationDefinition::GeneralTable(Box::new((*t).to_gui()))
            }
            Self::TextNote(n) => {
                gui::GuiDrawingAnnotationDefinition::TextNote(Box::new((*n).to_gui()))
            }
            Self::Markup(m) => gui::GuiDrawingAnnotationDefinition::Markup { name: m.name },
        }
    }
}

impl ToGui<gui::GuiDrawingSheetRecipe> for model::DrawingSheetRecipe {
    fn to_gui(self) -> gui::GuiDrawingSheetRecipe {
        gui::GuiDrawingSheetRecipe {
            name: self.name,
            size: self.size,
            orientation: self.orientation,
            width_mm: self.width_mm,
            height_mm: self.height_mm,
            border: self.border,
            border_h_zones: self.border_h_zones,
            border_v_zones: self.border_v_zones,
            border_h_label: self.border_h_label,
            border_v_label: self.border_v_label,
            title_block: self.title_block,
            title_block_at: self.title_block_at,
            revision: self.revision,
            size_preset: self.size_preset,
            exclude_from_count: self.exclude_from_count,
            exclude_from_printing: self.exclude_from_printing,
            views: self.views.to_gui(),
            annotations: self.annotations.to_gui(),
            sketches: self.sketches.to_gui(),
        }
    }
}

impl ToGui<gui::GuiDrawingDocument> for &model::DrawingDocument {
    fn to_gui(self) -> gui::GuiDrawingDocument {
        let recipe = self.recipe().clone();
        gui::GuiDrawingDocument {
            model_reference: recipe.model_reference,
            standard: recipe.standard,
            active_sheet: recipe.active_sheet,
            sheets: recipe.sheets.to_gui(),
            dimension_styles: recipe.dimension_styles.to_gui(),
        }
    }
}
