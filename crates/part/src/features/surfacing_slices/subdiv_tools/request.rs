// SPDX-License-Identifier: GPL-2.0-only
//! The features that the panel of a subdivision tool makes (#4405).
use super::{
    super::freeform_edits::parts::CagePart,
    KIND,
    panel::{PLANES, SMOOTH_MODES, WELDS, fields as f},
    table::{SUBDIV_TOOLS, chosen_tool},
    wire_add::{keys as k, tool_of},
};
use crate::{
    feature::{
        FeatureId,
        surfacing_feature::{CagePick, CageTool, CageToolUse, SurfacingGeometryRef, source_cage},
    },
    features::{
        panel_input::{PanelInput, PanelRequest},
        spec::prelude::*,
        wire_surfacing_refs::live_snapshot,
    },
    surfacing::subd::SubdCage,
};
use serde_json::{Value, json};

/// The text after the number of a piece whose source stays in the part.
pub(super) const KEEPS_SOURCE: &str = "keep";

/// The arguments of one feature, and the bodies that the picks of the panel name.
struct ToolArgs {
    args: Value,
    bodies: Vec<u64>,
}

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let name = input.choice_as(f::OPERATION, SUBDIV_TOOLS)?;
    let made = ToolArgs::read(input, name)?;
    if let Some(piece) = input.note(f::PIECE)? {
        return one_piece(input, (made.args, &piece));
    }
    match name {
        "thicken" => Ok(one_for_each_body(made)),
        "extract" => extracted(input, made),
        "unweld" => unwelded(input, made),
        _ => Ok(PanelRequest::feature(KIND, made.args)),
    }
}

impl ToolArgs {
    /// The fields that the tool `name` shows.
    fn read(input: &mut PanelInput<'_>, name: &str) -> Result<Self, DomainError> {
        let tool = chosen_tool(input.values());
        input.not_applicable(f::SETTINGS);
        let mut made = Self {
            args: json!({ k::OPERATION: name }),
            bodies: Vec::new(),
        };
        for field in tool.fields {
            if super::is_shown(field, input.values()) {
                made.add(field, input)?;
            }
        }
        made.args[k::BODIES] = json!(made.names());
        Ok(made)
    }

    fn names(&self) -> Vec<String> {
        self.bodies.iter().map(|id| format!("#{id}")).collect()
    }

    fn add(&mut self, field: &'static str, input: &mut PanelInput<'_>) -> Result<(), DomainError> {
        let part = match field {
            f::EDGES | f::OTHER_EDGES => CagePart::Edge,
            f::FACES | f::OTHER_FACES => CagePart::Face,
            f::VERTICES => CagePart::Vertex,
            f::BODIES => {
                self.bodies = CagePart::bodies(input, field)?;
                return Ok(());
            }
            _ => return self.add_setting(field, input),
        };
        let key = match field {
            f::OTHER_EDGES | f::OTHER_FACES => k::OTHER_PICKS,
            _ => k::PICKS,
        };
        self.args[key] = json!(part.picked_of(input, field, &mut self.bodies)?);
        Ok(())
    }

    fn add_setting(
        &mut self,
        field: &'static str,
        input: &mut PanelInput<'_>,
    ) -> Result<(), DomainError> {
        let (key, value) = match field {
            f::PLANE_TYPE => return self.add_plane(input),
            f::BEVEL_SHARE | f::PARAMETER => (k::SHARE, json!(input.number(field)?)),
            f::BEVEL_WIDTH | f::EXTRUDE_DISTANCE | f::PARAMETER_DISTANCE | f::THICKNESS => {
                (k::DISTANCE, json!(input.expression(field)?))
            }
            f::DIVISIONS => (k::DIVISIONS, json!(input.count(field)?)),
            f::CROWN | f::SHARPNESS | f::STRENGTH => (field, json!(input.number(field)?)),
            f::SMOOTH_MODE => (k::MODE, json!(input.choice_as(field, SMOOTH_MODES)?)),
            f::WELD_TYPE | f::WELD_TOLERANCE => return self.add_weld(field, input),
            _ => return self.add_switch(field, input),
        };
        self.args[key] = value;
        Ok(())
    }

    /// Only the weld to a tolerance has one.
    fn add_weld(
        &mut self,
        field: &'static str,
        input: &mut PanelInput<'_>,
    ) -> Result<(), DomainError> {
        if field == f::WELD_TYPE {
            self.args[k::MODE] = json!(input.choice_as(field, WELDS)?);
        } else if self.args[k::MODE] == "tolerance" {
            self.args[k::TOLERANCE] = json!(input.expression(field)?);
        }
        Ok(())
    }

    /// A setting with two values. A field that only selects another field has no argument.
    fn add_switch(
        &mut self,
        field: &'static str,
        input: &mut PanelInput<'_>,
    ) -> Result<(), DomainError> {
        let (key, is_on) = match field {
            f::PICK_TYPE => (k::BRIDGES_FACES, input.choice(field)? == "Faces"),
            f::FILL_MODE => (k::SINGLE_FACE, input.choice(field)? == "Single Face"),
            f::INSERT_MODE => (k::CROSSES, input.choice(field)? == "Perpendicular"),
            f::SIDES_MODE => (k::BOTH_SIDES, input.choice(field)? == "Both"),
            f::PROJECTION => (k::ADAPTIVE, input.choice(field)? == "Adaptive"),
            f::EDGE_LOOP | f::PLANAR_LOOP => (k::EDGE_LOOP, input.toggle(field)?),
            f::PICK_LOOP => (k::ONE_FACE, !input.toggle(field)?),
            f::KEEP_ORIGINAL => (k::KEEP_ORIGINAL, input.toggle(field)?),
            f::EDGE_FLOW | f::LOCK_ENDS | f::CREASE_EDGES => (field, input.toggle(field)?),
            _ => return Ok(()),
        };
        self.args[key] = json!(is_on);
        Ok(())
    }

    fn add_plane(&mut self, input: &mut PanelInput<'_>) -> Result<(), DomainError> {
        let normal = match input.choice_as(f::PLANE_TYPE, PLANES)? {
            "x" => [1.0, 0.0, 0.0],
            "y" => [0.0, 1.0, 0.0],
            "z" => [0.0, 0.0, 1.0],
            "view" => view_direction(input)?,
            _ => return Ok(()),
        };
        self.args[k::NORMAL] = json!(normal);
        Ok(())
    }
}

fn view_direction(input: &mut PanelInput<'_>) -> Result<[f64; 3], DomainError> {
    let text = input.note(f::VIEW)?.unwrap_or_default();
    let parts = text.split(',').map(|part| part.trim().parse());
    let parts = parts.collect::<Result<Vec<f64>, _>>().ok();
    let direction = parts.and_then(|parts| parts.try_into().ok());
    direction.ok_or_else(|| input.refuse(f::PLANE_TYPE, "a view with a direction"))
}

/// The feature that an edit makes again: its piece, and `keep` when the source stays.
fn one_piece(
    input: &PanelInput<'_>,
    (mut args, piece): (Value, &str),
) -> Result<PanelRequest, DomainError> {
    let (number, source) = piece.split_once(' ').unwrap_or((piece, ""));
    let number: usize = number
        .parse()
        .map_err(|cause| input.refuse(f::PIECE, cause))?;
    args[k::PIECE] = json!(number);
    args[k::KEEP_ORIGINAL] = json!(source == KEEPS_SOURCE);
    Ok(PanelRequest::feature(KIND, args))
}

fn one_for_each_body(made: ToolArgs) -> PanelRequest {
    let features = made.names().into_iter().map(|name| {
        let mut args = made.args.clone();
        args[k::BODIES] = json!([name]);
        PanelRequest::feature(KIND, args)
    });
    in_one_commit(features.collect())
}

/// The selection is never empty, thus there is a first feature.
fn in_one_commit(mut features: Vec<PanelRequest>) -> PanelRequest {
    let first = features.remove(0);
    first.and(features)
}

/// One body for each group of selected faces, and then the source without the faces. The last
/// group takes the place of a source of which all faces are selected.
fn extracted(input: &PanelInput<'_>, made: ToolArgs) -> Result<PanelRequest, DomainError> {
    let keeps = made.args[k::KEEP_ORIGINAL] == true;
    let picks: Vec<CagePick> = serde_json::from_value(made.args[k::PICKS].clone())
        .map_err(|cause| input.refuse(f::FACES, cause))?;
    let mut features = Vec::new();
    for (body, id) in made.bodies.iter().enumerate() {
        let own = picks.iter().filter(|[of, _]| *of == body);
        let own = own.map(|[_, face]| [0, *face]).collect();
        features.extend(extracted_from(input, (*id, own), keeps)?);
    }
    Ok(in_one_commit(features))
}

/// The features for the selected `faces` of the body `id`.
fn extracted_from(
    input: &PanelInput<'_>,
    (id, faces): (u64, Vec<CagePick>),
    keeps: bool,
) -> Result<Vec<PanelRequest>, DomainError> {
    let cage = cage_of(input, id)?;
    let has_rest = faces.len() < cage.faces.len();
    let body = format!("#{id}");
    let args = |tool: &str| json!({ k::OPERATION: tool, k::BODIES: [body], k::PICKS: faces });
    let faces = faces.clone();
    let pieces = pieces_of(input, &cage, CageTool::Extract { faces })?;
    let piece = |piece: usize| {
        let mut args = args("extract");
        args[k::PIECE] = json!(piece);
        args[k::KEEP_ORIGINAL] = json!(keeps || has_rest || piece + 1 < pieces);
        PanelRequest::feature(KIND, args)
    };
    let rest = (!keeps && has_rest).then(|| PanelRequest::feature(KIND, args("delete")));
    Ok((0..pieces).map(piece).chain(rest).collect())
}

/// One body for each separate piece. The first piece takes the place of the source, thus its
/// feature is the last one.
fn unwelded(input: &PanelInput<'_>, mut made: ToolArgs) -> Result<PanelRequest, DomainError> {
    let [id] = made.bodies[..] else {
        return Err(input.refuse(f::EDGES, "edges of one body"));
    };
    let applied = tool_of((input.doc, &made.args))?;
    let pieces = pieces_of(input, &cage_of(input, id)?, applied.tool)?;
    if pieces == 1 {
        return Ok(PanelRequest::feature(KIND, made.args));
    }
    let features = (0..pieces).rev().map(|piece| {
        made.args[k::PIECE] = json!(piece);
        made.args[k::KEEP_ORIGINAL] = json!(piece > 0);
        PanelRequest::feature(KIND, made.args.clone())
    });
    Ok(in_one_commit(features.collect()))
}

fn pieces_of(
    input: &PanelInput<'_>,
    cage: &SubdCage,
    tool: CageTool,
) -> Result<usize, DomainError> {
    let applied = CageToolUse {
        tool,
        picks_loops: false,
        piece: None,
    };
    let made = applied.changed(std::slice::from_ref(cage));
    let made = made.map_err(|cause| input.refuse(f::OPERATION, cause))?;
    Ok(made.pieces().len())
}

fn cage_of(input: &PanelInput<'_>, id: u64) -> Result<SubdCage, DomainError> {
    let source = SurfacingGeometryRef::SurfaceBody {
        feature: String::new(),
        feature_id: Some(FeatureId(id)),
        face_index: 0,
        reference_key: None,
    };
    let sources = live_snapshot(input.doc, input.part, &[]);
    let read = source_cage(&sources, &source, input.doc.first_rolled_back());
    let read = read.map_err(|cause| input.refuse(f::OPERATION, cause));
    read.map(|(cage, _)| cage)
}
