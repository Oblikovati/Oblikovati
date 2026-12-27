// SPDX-License-Identifier: GPL-2.0-only
//! Where an extrusion starts and ends (`extent`, `toFace`, `fromFace`, `extent2`) (#4228, #4308).
use super::boolean_target::{body_key_named, extrude_operation};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        sketch_prism::{
            ExtrudeEndCondition, SketchPrismDefinition, SketchPrismDirection, SketchPrismError,
            SketchPrismExtent, SketchPrismSelection, ThroughAllDirection,
        },
        work_geometry::{DatumAngle, DatumLength},
        work_plane::{WorkPlaneFaceReference, WorkPlaneReference},
    },
    features::{
        feature_args::{positive_length, require_unused, vector_arg},
        selection::face_at,
        wire_helpers::{dto::decode_wire_ref, plane_ref, wire_err},
    },
};
use oblikovati_api::wire::featureargs::GeomFaceSel;
use oblikovati_foundation::DomainError;
use oblikovati_sketch::DocumentSketchId;
use serde_json::Value;

const SUBJECT: &str = "extrude";
const EXTENTS: &str = "distance, through-all, through-all-both, mid-plane, to-next, to-face, \
    offset-from-surface, to-vertex, to-body, from-to, or distance-from-face";

/// The argument names of one direction; the second direction has its own set.
struct Side {
    extent: &'static str,
    distance: &'static str,
    offset: &'static str,
    reverse: &'static str,
    face: &'static str,
    face_geom: &'static str,
    vertex: &'static str,
    body: &'static str,
}

const FIRST: Side = Side {
    extent: "extent",
    distance: "distance",
    offset: "offset",
    reverse: "reverseOffset",
    face: "toFace",
    face_geom: "toFaceGeom",
    vertex: "toVertexGeom",
    body: "toBody",
};
const SECOND: Side = Side {
    extent: "extent2",
    distance: "distance2",
    offset: "offset2",
    reverse: "reverseOffset2",
    face: "toFace2",
    face_geom: "toFaceGeom2",
    vertex: "toVertexGeom2",
    body: "toBody2",
};
/// Arguments that only one end condition uses.
const FIRST_TARGETS: &[&str] = &[
    "offset",
    "reverseOffset",
    "toFace",
    "toFaceGeom",
    "toVertexGeom",
    "toBody",
];
const SECOND_KEYS: &[&str] = &[
    "extent2",
    "distance2",
    "offset2",
    "reverseOffset2",
    "toFace2",
    "toFaceGeom2",
    "toVertexGeom2",
    "toBody2",
];
const FROM_KEYS: &[&str] = &["fromFace", "fromFaceGeom"];

/// The document and the arguments of one extrusion.
pub(super) struct ExtentRequest<'a> {
    pub(super) doc: &'a mut PartDocument,
    pub(super) eval: &'a mut PartEvaluationService,
    pub(super) args: &'a Value,
}

/// The profile that all extents sweep.
pub(super) struct ExtrudedProfile {
    pub(super) sketch: DocumentSketchId,
    pub(super) selection: SketchPrismSelection,
    /// The second side has the taper of the first one until it has its own.
    pub(super) tapers: [Option<DatumAngle>; 2],
}

impl ExtentRequest<'_> {
    /// Make the prism for the extent that the arguments select.
    pub(super) fn prism(
        &mut self,
        profile: ExtrudedProfile,
    ) -> Result<SketchPrismDefinition, DomainError> {
        self.require_text(&["extent", "direction", SECOND.extent])?;
        let extent = self.word("extent");
        if self.is_directional(&extent) {
            return self.directional(profile);
        }
        self.unused(SECOND_KEYS)?;
        match extent.as_str() {
            "" | "distance" | "blind" | "mid-plane" => self.by_distance(profile, &extent),
            "distance-from-face" => self.start_at_face(profile),
            "through-all" | "through-all-both" => self.through_all(profile, &extent),
            "to-face" | "to" | "from-to" => self.between_faces(profile, &extent),
            _ => Err(unknown_extent("extent", &extent)),
        }
    }

    fn word(&self, key: &str) -> String {
        let text = self.args.get(key).and_then(Value::as_str);
        text.unwrap_or_default().trim().to_ascii_lowercase()
    }

    /// Without this check a number would count as an argument that is absent.
    fn require_text(&self, keys: &[&str]) -> Result<(), DomainError> {
        let given = |key: &&&str| self.args.get(**key).is_some_and(|raw| !raw.is_null());
        let wrong = keys
            .iter()
            .filter(given)
            .find(|key| !self.args[**key].is_string());
        wrong.map_or(Ok(()), |key| {
            let got = format!("{SUBJECT} {key} {}", self.args[*key]);
            Err(wire_err(got, "a text"))
        })
    }

    fn has(&self, key: &str) -> bool {
        require_unused(self.args, &[key], SUBJECT).is_err()
    }

    fn unused(&self, keys: &[&str]) -> Result<(), DomainError> {
        require_unused(self.args, keys, SUBJECT)
    }

    /// The end conditions that the kernel finds on a body need the direction-by-direction form.
    /// So does a face behind the sketch, or a face together with a taper.
    fn is_directional(&self, extent: &str) -> bool {
        let to_face = matches!(extent, "to-face" | "to");
        let one_side = self.word("direction") == "negative" || self.has("taper");
        let on_body = matches!(
            extent,
            "to-next"
                | "up-to-next"
                | "to-surface"
                | "up-to-surface"
                | "offset-from-surface"
                | "to-vertex"
                | "up-to-vertex"
                | "to-body"
                | "up-to-body"
        );
        on_body || (to_face && one_side) || SECOND_KEYS.iter().any(|key| self.has(key))
    }

    fn by_distance(
        &self,
        profile: ExtrudedProfile,
        extent: &str,
    ) -> Result<SketchPrismDefinition, DomainError> {
        self.unused(FROM_KEYS)?;
        self.unused(FIRST_TARGETS)?;
        if extent == "mid-plane" {
            self.unused(&["secondDistance"])?;
            return self.numeric(profile, SketchPrismDirection::Symmetric);
        }
        let direction = self.direction()?;
        self.numeric(profile, direction)
    }

    fn numeric(
        &self,
        profile: ExtrudedProfile,
        direction: SketchPrismDirection,
    ) -> Result<SketchPrismDefinition, DomainError> {
        let zero = DatumLength::Constant(0.0);
        let depth = self.length("distance")?;
        let prism =
            SketchPrismDefinition::new(profile.sketch, profile.selection, [zero, zero, depth])
                .map_err(refused)?;
        let placed = self.apply_numeric_direction(prism, direction)?;
        tapered(placed, profile.tapers).map_err(refused)
    }

    fn apply_numeric_direction(
        &self,
        prism: SketchPrismDefinition,
        direction: SketchPrismDirection,
    ) -> Result<SketchPrismDefinition, DomainError> {
        if !self.has("secondDistance") {
            return prism.with_direction(direction).map_err(refused);
        }
        if self.has("direction") && direction != SketchPrismDirection::Positive {
            let got = format!("{SUBJECT} direction {direction:?} with secondDistance");
            return Err(wire_err(
                got,
                "positive; the second distance is the other side",
            ));
        }
        prism
            .with_second_depth(self.length("secondDistance")?)
            .map_err(refused)
    }

    fn start_at_face(
        &mut self,
        profile: ExtrudedProfile,
    ) -> Result<SketchPrismDefinition, DomainError> {
        self.unused(&["offset", "reverseOffset", "toVertexGeom", "toBody"])?;
        let from = FROM_KEYS.iter().any(|key| self.has(key));
        let (face, geometry, other) = match from {
            true => ("fromFace", "fromFaceGeom", ["toFace", "toFaceGeom"]),
            false => ("toFace", "toFaceGeom", ["fromFace", "fromFaceGeom"]),
        };
        self.unused(&other)?;
        let start = self.plane(face, geometry)?;
        let direction = self.direction()?;
        let prism = self.numeric(profile, direction)?;
        prism.with_start_plane(start).map_err(refused)
    }

    fn through_all(
        &self,
        profile: ExtrudedProfile,
        extent: &str,
    ) -> Result<SketchPrismDefinition, DomainError> {
        self.unused(FROM_KEYS)?;
        self.unused(FIRST_TARGETS)?;
        self.unused(&["secondDistance"])?;
        self.require_body_operation(extent)?;
        let direction = match self.direction()? {
            _ if extent == "through-all-both" => ThroughAllDirection::Symmetric,
            SketchPrismDirection::Negative => ThroughAllDirection::Negative,
            SketchPrismDirection::Symmetric => ThroughAllDirection::Symmetric,
            _ => ThroughAllDirection::Positive,
        };
        bounded(profile, SketchPrismExtent::ThroughAll { direction })
    }

    /// The size of the target body gives the length, so there must be a target body.
    fn require_body_operation(&self, extent: &str) -> Result<(), DomainError> {
        match extrude_operation(self.args)? {
            Some(_) => Ok(()),
            None => Err(wire_err(
                format!("{SUBJECT} extent {extent:?} with operation \"new\""),
                "operation cut, join, or intersect, because a body gives the length",
            )),
        }
    }

    fn between_faces(
        &mut self,
        profile: ExtrudedProfile,
        extent: &str,
    ) -> Result<SketchPrismDefinition, DomainError> {
        self.unused(&["secondDistance", "taper", "offset", "reverseOffset"])?;
        self.unused(&["toVertexGeom", "toBody"])?;
        let to = self.plane("toFace", "toFaceGeom")?;
        if extent != "from-to" {
            self.unused(FROM_KEYS)?;
            return bounded(profile, SketchPrismExtent::ToFace { to });
        }
        let from = self.plane("fromFace", "fromFaceGeom")?;
        bounded(profile, SketchPrismExtent::FromTo { from, to })
    }

    fn directional(
        &mut self,
        profile: ExtrudedProfile,
    ) -> Result<SketchPrismDefinition, DomainError> {
        self.unused(FROM_KEYS)?;
        self.unused(&["secondDistance"])?;
        let direction = self.direction()?;
        if direction == SketchPrismDirection::Symmetric {
            let got = format!("{SUBJECT} direction symmetric with this extent");
            return Err(wire_err(got, "positive or negative"));
        }
        let first = self.end_condition(&FIRST)?;
        let second = SECOND_KEYS.iter().any(|key| self.has(key));
        let second = second.then(|| self.end_condition(&SECOND)).transpose()?;
        let (sketch, selection) = (profile.sketch, profile.selection);
        SketchPrismDefinition::directional(sketch, selection, direction, first, second)
            .and_then(|prism| tapered(prism, profile.tapers))
            .map_err(refused)
    }

    fn end_condition(&mut self, side: &Side) -> Result<ExtrudeEndCondition, DomainError> {
        let word = self.word(side.extent);
        self.unused(&unused_targets(side, &word))?;
        match word.as_str() {
            "" | "distance" | "blind" => Ok(ExtrudeEndCondition::Blind {
                distance: self.length(side.distance)?,
            }),
            "through-all" => self.through_all_condition(&word),
            "to-next" | "up-to-next" => Ok(ExtrudeEndCondition::UpToNext),
            "to-face" | "to" | "to-surface" | "up-to-surface" => self.surface_condition(side),
            "offset-from-surface" => self.offset_condition(side),
            "to-vertex" | "up-to-vertex" => self.vertex_condition(side),
            "to-body" | "up-to-body" => self.body_condition(side),
            _ => Err(unknown_extent(side.extent, &word)),
        }
    }

    fn through_all_condition(&self, word: &str) -> Result<ExtrudeEndCondition, DomainError> {
        self.require_body_operation(word)?;
        Ok(ExtrudeEndCondition::ThroughAll)
    }

    fn surface_condition(&mut self, side: &Side) -> Result<ExtrudeEndCondition, DomainError> {
        Ok(ExtrudeEndCondition::UpToSurface {
            target: self.plane(side.face, side.face_geom)?,
        })
    }

    fn vertex_condition(&self, side: &Side) -> Result<ExtrudeEndCondition, DomainError> {
        Ok(ExtrudeEndCondition::UpToVertex {
            point: self.point(side.vertex)?,
        })
    }

    fn offset_condition(&mut self, side: &Side) -> Result<ExtrudeEndCondition, DomainError> {
        Ok(ExtrudeEndCondition::OffsetFromSurface {
            target: self.plane(side.face, side.face_geom)?,
            offset: self.length(side.offset)?,
            reverse_offset: self.has(side.reverse),
        })
    }

    fn body_condition(&mut self, side: &Side) -> Result<ExtrudeEndCondition, DomainError> {
        let name = self.args.get(side.body).and_then(Value::as_str);
        let name = name.map(str::trim).filter(|name| !name.is_empty());
        let key = name.map(|name| body_key_named(self.doc, self.eval, name, side.body));
        Ok(ExtrudeEndCondition::UpToBody {
            body_key: key.transpose()?,
        })
    }

    fn direction(&self) -> Result<SketchPrismDirection, DomainError> {
        match self.word("direction").as_str() {
            "" | "positive" => Ok(SketchPrismDirection::Positive),
            "negative" | "flipped" => Ok(SketchPrismDirection::Negative),
            "symmetric" => Ok(SketchPrismDirection::Symmetric),
            other => Err(wire_err(
                format!("{SUBJECT} direction {other:?}"),
                "positive, negative, or symmetric",
            )),
        }
    }

    fn length(&self, key: &str) -> Result<DatumLength, DomainError> {
        positive_length(self.doc, self.args, key, SUBJECT)
    }

    fn point(&self, key: &str) -> Result<[f64; 3], DomainError> {
        let raw = self.args.get(key).cloned().unwrap_or_default();
        let point = serde_json::from_value(raw.clone()).ok();
        let expected = "three finite coordinates in centimeters";
        let refuse = || wire_err(format!("{SUBJECT} {key} {raw}"), expected);
        vector_arg(point, key)?.ok_or_else(refuse)
    }

    /// Find a plane by its reference, or by the geometry of a face; the geometry has priority.
    fn plane(&mut self, key: &str, geometry: &str) -> Result<WorkPlaneReference, DomainError> {
        let label = format!("{SUBJECT} {geometry}");
        if let Some(raw) = self.args.get(geometry).filter(|raw| !raw.is_null()) {
            return self.plane_from_geometry(raw, &label);
        }
        let name = self.args[key].as_str().unwrap_or("").trim();
        if name.is_empty() {
            return Err(wire_err(
                SUBJECT,
                format!("a face or a plane in {key} or {geometry}"),
            ));
        }
        if name.contains(['/', ':']) {
            plane_ref(name)
        } else {
            face_plane(decode_wire_ref(name, key)?, key)
        }
    }

    fn plane_from_geometry(
        &mut self,
        raw: &Value,
        label: &str,
    ) -> Result<WorkPlaneReference, DomainError> {
        let selector: GeomFaceSel = serde_json::from_value(raw.clone())
            .map_err(|cause| wire_err(format!("{label} {raw}"), cause))?;
        let face = face_at(&self.eval.evaluate(self.doc)?, &selector, label)?;
        face_plane(face, label)
    }
}

/// The targets of `side` that its end condition does not read.
fn unused_targets(side: &Side, word: &str) -> Vec<&'static str> {
    let face = matches!(
        word,
        "to-face" | "to" | "to-surface" | "up-to-surface" | "offset-from-surface"
    );
    let offset = word == "offset-from-surface";
    let targets = [
        (side.face, face),
        (side.face_geom, face),
        (side.offset, offset),
        (side.reverse, offset),
        (side.vertex, word.ends_with("to-vertex")),
        (side.body, word.ends_with("to-body")),
    ];
    let unused = targets.into_iter().filter(|(_, used)| !used);
    unused.map(|(key, _)| key).collect()
}

fn unknown_extent(key: &str, word: &str) -> DomainError {
    wire_err(format!("{SUBJECT} {key} {word:?}"), EXTENTS)
}

fn bounded(
    profile: ExtrudedProfile,
    extent: SketchPrismExtent,
) -> Result<SketchPrismDefinition, DomainError> {
    SketchPrismDefinition::between_planes(profile.sketch, profile.selection, extent)
        .and_then(|prism| tapered(prism, profile.tapers))
        .map_err(refused)
}

fn tapered(
    prism: SketchPrismDefinition,
    [first, second]: [Option<DatumAngle>; 2],
) -> Result<SketchPrismDefinition, SketchPrismError> {
    prism.with_taper(first)?.with_second_taper(second)
}

fn face_plane(key: Vec<u8>, label: &str) -> Result<WorkPlaneReference, DomainError> {
    WorkPlaneFaceReference::new(key)
        .map(WorkPlaneReference::Face)
        .map_err(|cause| wire_err(label, cause))
}

fn refused(cause: impl std::fmt::Display) -> DomainError {
    wire_err(SUBJECT, cause)
}
