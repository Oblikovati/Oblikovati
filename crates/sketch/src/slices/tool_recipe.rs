// SPDX-License-Identifier: GPL-2.0-only
//! What the user gave to one 2D sketch tool: picks and typed values, before evaluation.

use super::{
    SketchToolKind, chamfer_shape::first_switches, offset_stage::first_offset_switches,
    tool_direction::typed_end, tool_fields::fields_for,
};
use crate::sketch::{Sketch2D, SketchEntityId};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{Dimension, DomainError};
use oblikovati_parameters::ParameterSheet;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Separates a picked line end from the length that the user typed for that line.
pub(super) const TYPED_LENGTH: char = '~';

/// Separates a picked line end from the angle that the user typed for that line. It comes after
/// the typed length, when the line has both.
pub(super) const TYPED_ANGLE: char = '<';

/// Separates a picked position from the curve that it is on.
pub(super) const ON_CURVE: char = '&';

/// Marks the end of a tangent arc in a line chain; the pick after it is the end point.
pub(super) const TANGENT_ARC: char = '^';

/// The value with the corners of a line chain that are in the sketch.
pub(crate) const CHAIN: &str = "chain";

/// Marks a mouse position, which the tool may align. A typed position stays exact.
pub(super) const MOUSE_POSITION: char = '*';

/// The picks and typed values of one [`SketchToolKind`].
///
/// A point is `"x,y"` with two length expressions, `"@dx,dy"` relative to the point before it, or
/// `"#id"` for a point of the sketch. `"*x,y"` is a mouse position, which the tool may align, and
/// `"x,y&id"` is a position on the curve `id`. A line end can have a typed length, `"x,y~length"`: the pick
/// then gives only the direction. `"x,y~length<angle"` also has a typed angle. `"^x,y"` is the end of an arc that continues the segment before
/// it. An entity is `"id"`, or `"id@x,y"` with the picked position.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SketchToolRecipe {
    pub kind: SketchToolKind,
    #[serde(default)]
    pub points: Vec<String>,
    #[serde(default)]
    pub entities: Vec<String>,
    #[serde(default)]
    pub fields: BTreeMap<String, String>,
    #[serde(default)]
    pub construction: bool,
    #[serde(default)]
    pub closed: bool,
    #[serde(default)]
    pub circumscribed: bool,
    /// The point tool makes a center point and not a plain point.
    #[serde(default)]
    pub center_point: bool,
    /// The tool works on a copy of the selection, and the selection stays.
    #[serde(default)]
    pub copy: bool,
    /// The next pick of a line chain ends a tangent arc.
    #[serde(default)]
    pub arc: bool,
    /// Mirror replaces the selected geometry with a self-symmetric copy across the mirror line.
    #[serde(default)]
    pub self_symmetric: bool,
    /// The corners of a line chain that are in the sketch already, as `"#id"`. The next segment
    /// starts at the last one.
    #[serde(default)]
    pub chain: Vec<String>,
}

/// A position in the sketch, and the sketch point that the user selected there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ToolPoint {
    pub at: [f64; 2],
    pub owned: Option<SketchEntityId>,
    /// The curve that the user picked at this position.
    pub curve: Option<SketchEntityId>,
    pub freedom: Freedom,
    /// The segment to this point is a tangent arc.
    pub ends_arc: bool,
}

impl ToolPoint {
    /// A position that no tool moves.
    pub(super) fn exact(at: [f64; 2]) -> Self {
        Self {
            at,
            owned: None,
            curve: None,
            freedom: Freedom::Exact,
            ends_arc: false,
        }
    }
}

/// How a line tool may move a position to align the line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Freedom {
    /// The user typed the position or selected a point.
    Exact,
    /// The user typed the length, and the mouse gives the direction.
    AtLength,
    /// The mouse gives the position.
    Free,
}

/// A selected entity, and where the user selected it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ToolEntity {
    pub id: SketchEntityId,
    pub at: Option<[f64; 2]>,
}

impl SketchToolRecipe {
    /// A recipe without picks; each field has its default.
    pub(crate) fn new(kind: SketchToolKind) -> Self {
        Self {
            kind,
            points: Vec::new(),
            entities: Vec::new(),
            fields: default_tool_fields(kind),
            construction: false,
            closed: false,
            circumscribed: false,
            center_point: false,
            copy: false,
            arc: false,
            self_symmetric: false,
            chain: Vec::new(),
        }
    }

    /// Read the committed values of a tool session.
    pub(super) fn from_values(kind: SketchToolKind, values: &BTreeMap<String, PanelValue>) -> Self {
        let mut recipe = Self::new(kind);
        for (id, value) in values {
            recipe.set(id, value);
        }
        recipe
    }

    fn set(&mut self, id: &str, value: &PanelValue) {
        match (id, value) {
            ("points", PanelValue::Selection(items)) => self.points.clone_from(items),
            ("entities", PanelValue::Selection(items)) => self.entities.clone_from(items),
            (CHAIN, PanelValue::Selection(items)) => self.chain.clone_from(items),
            ("construction", PanelValue::Toggle(on)) => self.construction = *on,
            ("closed", PanelValue::Toggle(on)) => self.closed = *on,
            ("circumscribed", PanelValue::Toggle(on)) => self.circumscribed = *on,
            ("center_point", PanelValue::Toggle(on)) => self.center_point = *on,
            ("copy", PanelValue::Toggle(on)) => self.copy = *on,
            ("arc", PanelValue::Toggle(on)) => self.arc = *on,
            ("self_symmetric", PanelValue::Toggle(on)) => self.self_symmetric = *on,
            (_, PanelValue::Expression(raw) | PanelValue::Text(raw) | PanelValue::Choice(raw)) => {
                self.fields.insert(id.into(), raw.clone());
            }
            _ => {}
        }
    }

    /// The committed values of a tool session; the reverse of [`Self::from_values`].
    pub(super) fn to_values(&self) -> BTreeMap<String, PanelValue> {
        let mut values: BTreeMap<String, PanelValue> = self
            .fields
            .iter()
            .map(|(id, raw)| (id.clone(), PanelValue::Text(raw.clone())))
            .collect();
        for (id, items) in [
            ("points", &self.points),
            ("entities", &self.entities),
            (CHAIN, &self.chain),
        ] {
            values.insert(id.into(), PanelValue::Selection(items.clone()));
        }
        self.insert_toggles(&mut values);
        values
    }

    fn insert_toggles(&self, values: &mut BTreeMap<String, PanelValue>) {
        for (id, on) in [
            ("construction", self.construction),
            ("closed", self.closed),
            ("circumscribed", self.circumscribed),
            ("center_point", self.center_point),
            ("copy", self.copy),
            ("arc", self.arc),
            ("self_symmetric", self.self_symmetric),
        ] {
            values.insert(id.into(), PanelValue::Toggle(on));
        }
    }

    /// The text of a field without spaces at its ends; empty when the user gave nothing.
    pub(super) fn text(&self, id: &str) -> &str {
        self.fields.get(id).map_or("", |raw| raw.trim())
    }

    /// The value of an optional field in internal units, or `None` when it is empty.
    pub(super) fn optional(
        &self,
        id: &str,
        sheet: &ParameterSheet,
    ) -> Result<Option<f64>, DomainError> {
        let raw = self.text(id);
        if raw.is_empty() {
            return Ok(None);
        }
        let field = fields_for(self.kind).iter().find(|field| field.id == id);
        let dimension = field.map_or(Dimension::Length, |field| field.dimension);
        evaluate(sheet, raw, dimension, &format!("{:?} {id}", self.kind)).map(Some)
    }

    /// The value of a required field in internal units.
    pub(super) fn value(&self, id: &str, sheet: &ParameterSheet) -> Result<f64, DomainError> {
        self.optional(id, sheet)?
            .ok_or_else(|| self.refused(&format!("a value for {id:?}, got an empty field")))
    }

    /// A length expression that is a part of a field, in centimeters.
    pub(super) fn length(&self, raw: &str, sheet: &ParameterSheet) -> Result<f64, DomainError> {
        let subject = format!("sketch tool {:?}", self.kind);
        evaluate(sheet, raw, Dimension::Length, &subject)
    }

    /// A whole number in `range`, such as the number of polygon sides.
    pub(super) fn count(
        &self,
        id: &str,
        range: std::ops::RangeInclusive<i64>,
    ) -> Result<i64, DomainError> {
        let raw = self.text(id);
        raw.parse::<i64>()
            .ok()
            .filter(|count| range.contains(count))
            .ok_or_else(|| {
                self.refused(&format!("{id} as a whole number in {range:?}, got {raw:?}"))
            })
    }

    /// The picked points in sketch coordinates.
    pub(super) fn resolve_points(
        &self,
        sketch: &Sketch2D,
        sheet: &ParameterSheet,
    ) -> Result<Vec<ToolPoint>, DomainError> {
        let mut resolved: Vec<ToolPoint> = Vec::with_capacity(self.points.len());
        for raw in &self.points {
            let before = resolved.last().map(|point| point.at);
            resolved.push(self.resolve_point(raw, before, sketch, sheet)?);
        }
        super::tool_direction::aim_second_point(self, &mut resolved, sheet)?;
        super::tool_arc::bend_center_arc(self, &mut resolved, sheet)?;
        self.join_chain_start(&mut resolved, sketch)?;
        Ok(resolved)
    }

    /// A segment that ends at the position of the first corner closes the chain at this corner.
    fn join_chain_start(
        &self,
        points: &mut [ToolPoint],
        sketch: &Sketch2D,
    ) -> Result<(), DomainError> {
        let ([start, _, _, ..], [_, end]) = (self.chain.as_slice(), points) else {
            return Ok(());
        };
        let start = self.entity_id(start.trim_start_matches('#'))?;
        let place = sketch
            .point(start)
            .map_err(crate::sketch::SketchError::into_domain_error)?;
        if end.owned.is_none() && end.at == place.position {
            end.owned = Some(start);
        }
        Ok(())
    }

    fn resolve_point(
        &self,
        raw: &str,
        before: Option<[f64; 2]>,
        sketch: &Sketch2D,
        sheet: &ParameterSheet,
    ) -> Result<ToolPoint, DomainError> {
        if let Some(end) = raw.strip_prefix(TANGENT_ARC) {
            return self.resolve_tangent_arc_point(end, before, sketch, sheet);
        }
        let (toward, typed) = typed_parts(raw);
        if toward != raw {
            let picked = self.resolve_point(toward, before, sketch, sheet)?;
            return self.at_typed_sizes(picked, before, typed, sheet);
        }
        self.resolve_tagged_point(raw, sketch, sheet)?
            .map_or_else(|| self.resolve_plain_point(raw, before, sheet), Ok)
    }

    fn resolve_tangent_arc_point(
        &self,
        end: &str,
        before: Option<[f64; 2]>,
        sketch: &Sketch2D,
        sheet: &ParameterSheet,
    ) -> Result<ToolPoint, DomainError> {
        let mut pt = self.resolve_point(end, before, sketch, sheet)?;
        pt.ends_arc = true;
        Ok(pt)
    }

    fn resolve_tagged_point(
        &self,
        raw: &str,
        sketch: &Sketch2D,
        sheet: &ParameterSheet,
    ) -> Result<Option<ToolPoint>, DomainError> {
        if let Some((position, curve)) = raw.split_once(ON_CURVE) {
            let mut pt = ToolPoint::exact(self.position(position, sheet)?);
            pt.curve = Some(self.entity_id(curve)?);
            return Ok(Some(pt));
        }
        if let Some(position) = raw.strip_prefix(MOUSE_POSITION) {
            let mut pt = ToolPoint::exact(self.position(position, sheet)?);
            pt.freedom = Freedom::Free;
            return Ok(Some(pt));
        }
        raw.strip_prefix('#')
            .map(|id| self.resolve_entity_point(id, sketch))
            .transpose()
    }

    fn resolve_entity_point(&self, id: &str, sketch: &Sketch2D) -> Result<ToolPoint, DomainError> {
        let id = self.entity_id(id)?;
        let at = sketch
            .point(id)
            .map_err(crate::sketch::SketchError::into_domain_error)?
            .position;
        Ok(ToolPoint {
            owned: Some(id),
            ..ToolPoint::exact(at)
        })
    }

    fn resolve_plain_point(
        &self,
        raw: &str,
        before: Option<[f64; 2]>,
        sheet: &ParameterSheet,
    ) -> Result<ToolPoint, DomainError> {
        let at = match raw.strip_prefix('@') {
            Some(offset) => {
                let before = before.unwrap_or([0.0, 0.0]);
                let [dx, dy] = self.position(offset, sheet)?;
                [before[0] + dx, before[1] + dy]
            }
            None => self.position(raw, sheet)?,
        };
        Ok(ToolPoint::exact(at))
    }

    /// The end of a line with typed sizes; the pick gives only the size that is not typed.
    fn at_typed_sizes(
        &self,
        picked: ToolPoint,
        before: Option<[f64; 2]>,
        [length, angle]: [Option<&str>; 2],
        sheet: &ParameterSheet,
    ) -> Result<ToolPoint, DomainError> {
        let length = self.eval_typed_dim(length, Dimension::Length, sheet)?;
        let angle = self.eval_typed_dim(angle, Dimension::Angle, sheet)?;
        let freedom = match picked.freedom {
            Freedom::Free if angle.is_none() => Freedom::AtLength,
            Freedom::Free => Freedom::Exact,
            other => other,
        };
        let ends = [before.unwrap_or([0.0, 0.0]), picked.at];
        Ok(ToolPoint {
            freedom,
            ..ToolPoint::exact(typed_end(self, ends, [length, angle])?)
        })
    }

    fn eval_typed_dim(
        &self,
        raw: Option<&str>,
        dimension: Dimension,
        sheet: &ParameterSheet,
    ) -> Result<Option<f64>, DomainError> {
        let subject = format!("{:?} {dimension:?}", self.kind);
        raw.map(|raw| evaluate(sheet, raw, dimension, &subject))
            .transpose()
    }

    /// The point at `length` from `start` in the direction of `toward`.
    pub(super) fn at_length(
        &self,
        start: [f64; 2],
        toward: [f64; 2],
        length: f64,
    ) -> Result<[f64; 2], DomainError> {
        let offset = [toward[0] - start[0], toward[1] - start[1]];
        let picked = offset[0].hypot(offset[1]);
        if picked <= crate::tolerances::DIRECTION_TOL || length <= 0.0 {
            let expected = format!("a positive length and two different points, got {length}");
            return Err(self.refused(&expected));
        }
        let share = length / picked;
        Ok([start[0] + offset[0] * share, start[1] + offset[1] * share])
    }

    pub(super) fn position(
        &self,
        raw: &str,
        sheet: &ParameterSheet,
    ) -> Result<[f64; 2], DomainError> {
        let (x, y) = raw
            .split_once(',')
            .ok_or_else(|| self.refused(&format!("a point \"x,y\", got {raw:?}")))?;
        let subject = format!("{:?} point {raw:?}", self.kind);
        let read = |part: &str| evaluate(sheet, part.trim(), Dimension::Length, &subject);
        Ok([read(x)?, read(y)?])
    }

    /// The selected entities, in selection order.
    pub(super) fn resolve_entities(
        &self,
        sheet: &ParameterSheet,
    ) -> Result<Vec<ToolEntity>, DomainError> {
        let resolve = |raw: &String| {
            let (id, at) = match raw.split_once('@') {
                Some((id, at)) => (id, Some(self.position(at, sheet)?)),
                None => (raw.as_str(), None),
            };
            Ok(ToolEntity {
                id: self.entity_id(id)?,
                at,
            })
        };
        self.entities.iter().map(resolve).collect()
    }

    pub(super) fn entity_id(&self, raw: &str) -> Result<SketchEntityId, DomainError> {
        raw.trim()
            .parse::<u64>()
            .map(SketchEntityId)
            .map_err(|_| self.refused(&format!("a sketch entity ID, got {raw:?}")))
    }

    /// A refusal that names the tool and what it expects.
    pub(super) fn refused(&self, expected: &str) -> DomainError {
        DomainError::Validation {
            subject: format!("sketch tool {:?}", self.kind),
            expected: expected.into(),
        }
    }
}

/// The picked position of a line end, and the length and the angle that the user typed for it.
pub(super) fn typed_parts(raw: &str) -> (&str, [Option<&str>; 2]) {
    let (rest, angle) = match raw.split_once(TYPED_ANGLE) {
        Some((rest, angle)) => (rest, Some(angle)),
        None => (raw, None),
    };
    match rest.split_once(TYPED_LENGTH) {
        Some((pick, length)) => (pick, [Some(length), angle]),
        None => (rest, [None, angle]),
    }
}

pub(super) fn default_tool_fields(kind: SketchToolKind) -> BTreeMap<String, String> {
    let fields = fields_for(kind).iter();
    fields
        .map(|field| (field.id.into(), field.default.into()))
        .chain(first_switches(kind))
        .chain(first_offset_switches(kind))
        .collect()
}

fn evaluate(
    sheet: &ParameterSheet,
    raw: &str,
    dimension: Dimension,
    subject: &str,
) -> Result<f64, DomainError> {
    sheet
        .evaluate_scalar_expression(raw, dimension)
        .map(|quantity| quantity.value)
        .map_err(|cause| DomainError::Validation {
            subject: subject.into(),
            expected: format!("a {dimension:?} expression, got {raw:?}: {cause}"),
        })
}
