// SPDX-License-Identifier: GPL-2.0-only
//! The options of the pattern panels: irregular members, extents, orientation, and creation method
//! (#4432).
use super::{
    PartFeatureKind as Kind, PartFeatureSlice,
    panel_input::point_text,
    spec::InitialPanelValues,
    test_args_fixture::{Fixture, chosen, fixture, selected, typed},
};
use crate::feature::{
    circular_pattern::{CircularPatternOrientation, CircularPatternRecipe},
    part::PartFeatureDefinition as Definition,
};
use oblikovati_command_core::PanelValue;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use serde_json::json;

type Field = (&'static str, PanelValue);

/// A plate of 10 x 8.2 x 1 cm, and a boss of 1 x 1 x 2 cm with its middle at (3, 0). The plate
/// ends at y = -3.2, thus a boss at (0, -3) is only partly on it.
struct Plate {
    part: Fixture,
    boss: String,
}

/// `first` is the first entity number, because a number is in one sketch of the part only.
fn rectangle(first: u64, [x0, y0]: [f64; 2], [x1, y1]: [f64; 2]) -> Sketch2D {
    let mut sketch = Sketch2D::default();
    for (id, corner) in (first..).zip([[x0, y0], [x1, y0], [x1, y1], [x0, y1]]) {
        sketch.add_point(SketchEntityId(id), corner).unwrap();
    }
    for (id, [start, end]) in (first + 4..).zip([[0, 1], [1, 2], [2, 3], [3, 0]]) {
        let ends = [start, end].map(|corner| SketchEntityId(first + corner));
        sketch.add_line(SketchEntityId(id), ends).unwrap();
    }
    sketch
}

fn plate() -> Plate {
    let mut part = fixture();
    let sizes = [
        ([-5.0, -3.2], [5.0, 5.0], "10 mm"),
        ([2.5, -0.5], [3.5, 0.5], "20 mm"),
    ];
    let mut boss = String::new();
    for (first, (low, high, height)) in [101, 201].into_iter().zip(sizes) {
        let sketch = rectangle(first, low, high);
        let sketch = part.doc.add_sketch("Outline", SketchPlane::xy(), sketch);
        let profile = format!("sketch:{}/profile/0", sketch.unwrap().0);
        let values = [
            ("profiles", selected([&profile])),
            ("distance", typed(height)),
        ];
        boss = format!("feature:{}", part.panel(Kind::Extrude, &values)["id"]);
    }
    part.assert_volume(83.0);
    Plate { part, boss }
}

impl Plate {
    fn circular(&self, more: &[Field]) -> Vec<Field> {
        let mut values = vec![
            ("sources", selected([&self.boss])),
            ("axis", selected(["origin/axis/z"])),
            ("count", typed("4")),
        ];
        values.extend_from_slice(more);
        values
    }

    fn rectangular(&self, more: &[Field]) -> Vec<Field> {
        let mut values = vec![
            ("sources", selected([&self.boss])),
            ("count1", typed("3")),
            ("spacing1", typed("30 mm")),
            ("reverse1", PanelValue::Toggle(true)),
        ];
        values.extend_from_slice(more);
        values
    }

    fn top(&mut self) -> String {
        self.part.face([0.0, 0.9, 1.0], [0.0, 0.0, 1.0])
    }

    fn recipe(&self) -> &CircularPatternRecipe {
        match self.part.last() {
            Definition::CircularPattern(pattern) => pattern.recipe(),
            other => panic!("expected a circular pattern, got {}", other.kind()),
        }
    }

    fn nearest(&mut self, kind: Kind, values: &[Field], place: [f64; 3]) -> Option<String> {
        let slice = PartFeatureSlice::new(kind);
        let (doc, eval) = (&self.part.doc, &mut self.part.eval);
        let found = slice.occurrence_at(doc, eval, None, &panel_values(values), place);
        found.unwrap()
    }

    fn size(&mut self, kind: Kind, values: &[Field], member: (&str, usize)) -> PanelValue {
        let slice = PartFeatureSlice::new(kind);
        let (doc, eval) = (&self.part.doc, &mut self.part.eval);
        let size = slice.occurrence_size(doc, eval, None, &panel_values(values), member);
        size.unwrap()
    }
}

fn panel_values(values: &[Field]) -> InitialPanelValues {
    let values = values.iter().cloned();
    values.map(|(id, value)| (id.to_owned(), value)).collect()
}

/// The fields of the only row of a list; the panel shows the active row in its own fields.
fn one_row(list: &'static str, [members, size]: [Field; 2]) -> [Field; 3] {
    let value = json!({ "active": 0, "steps": [{}] }).to_string();
    [(list, PanelValue::Text(value)), members, size]
}

#[test]
fn a_boundary_keeps_the_occurrences_that_its_inclusion_accepts() {
    // The boss at (0, -3) has its middle on the plate, and 0.3 cm of it is past the edge.
    for (inclusion, volume) in [("Centroid", 86.3), ("Entire", 85.0)] {
        let mut plate = plate();
        let top = plate.top();
        let values = plate.circular(&[
            ("boundary", selected([&top])),
            ("inclusion", chosen(inclusion)),
        ]);
        plate.part.panel(Kind::CircularPattern, &values);
        plate.part.assert_volume(volume);
    }
}

#[test]
fn a_boundary_without_an_occurrence_tells_the_reason() {
    let mut plate = plate();
    let top = plate.top();
    let values = plate.circular(&[
        ("boundary", selected([&top])),
        ("boundary_offset", typed("60 mm")),
    ]);
    let expected = "Edit circular pattern failed: boundary offset exceeds";
    plate
        .part
        .assert_panel_refused(Kind::CircularPattern, &values, expected);
}

#[test]
fn a_rectangular_pattern_stays_inside_its_boundary() {
    let mut plate = plate();
    let top = plate.top();
    let values = plate.rectangular(&[
        ("count1", typed("4")),
        ("boundary", selected([&top])),
        ("creation_method", chosen("Identical")),
    ]);
    plate.part.panel(Kind::RectangularPattern, &values);
    plate.part.assert_volume(85.0);
}

#[test]
fn the_optimized_method_of_a_circular_pattern_is_refused_with_its_name() {
    let mut plate = plate();
    let values = plate.circular(&[("creation_method", chosen("Optimized"))]);
    let expected = "Optimized creation method";
    plate
        .part
        .assert_panel_refused(Kind::CircularPattern, &values, expected);
}

#[test]
fn a_fixed_orientation_does_not_turn_the_occurrences() {
    let mut plate = plate();
    let values = plate.circular(&[
        ("orientation", chosen("Fixed")),
        ("base_point", selected([&point_text([3.0, 0.0, 1.0])])),
    ]);
    plate.part.panel(Kind::CircularPattern, &values);
    assert_eq!(
        plate.recipe().orientation,
        CircularPatternOrientation::Fixed
    );
    plate.part.assert_volume(86.3);
}

#[test]
fn an_irregular_member_of_a_circular_pattern_has_its_own_angle() {
    let mut plate = plate();
    let row = [
        ("members", selected(["occurrence:1"])),
        ("member_angle", typed("60 deg")),
    ];
    let values = plate.circular(&one_row("irregular", row));
    plate.part.panel(Kind::CircularPattern, &values);
    let [member] = plate.recipe().irregular_members[..] else {
        panic!("{:?}", plate.recipe().irregular_members);
    };
    assert_eq!(member.member_index, 1);
    assert!((member.angle_radians - 60f64.to_radians()).abs() < 1e-12); // tol:test
}

#[test]
fn a_click_selects_the_nearest_occurrence_and_not_the_source() {
    let mut plate = plate();
    // The user added a row and did not select its members yet.
    let empty = PanelValue::Text(json!({ "active": 0, "steps": [{}] }).to_string());
    let turned = plate.circular(&[("irregular", empty.clone())]);
    let kind = Kind::CircularPattern;
    let at_top = plate.nearest(kind, &turned, [0.0, 3.0, 2.0]);
    assert_eq!(at_top.as_deref(), Some("occurrence:1"));
    assert_eq!(plate.nearest(kind, &turned, [3.0, 0.0, 2.0]), None);
    let moved = plate.rectangular(&[("irregular1", empty)]);
    let far = plate.nearest(Kind::RectangularPattern, &moved, [-3.0, 0.0, 2.0]);
    assert_eq!(far.as_deref(), Some("occurrence:2,0"));
}

#[test]
fn a_selected_occurrence_shows_the_size_that_it_has() {
    let mut plate = plate();
    let turned = plate.circular(&[]);
    let angle = plate.size(Kind::CircularPattern, &turned, ("occurrence:1", 0));
    assert_eq!(angle, typed("90 deg"));
    let moved = plate.rectangular(&[]);
    let distance = plate.size(Kind::RectangularPattern, &moved, ("occurrence:2,0", 0));
    assert_eq!(distance, typed("60 mm"));
}

#[test]
fn an_irregular_distance_moves_only_its_members() {
    let mut plate = plate();
    let row = [
        ("members1", selected(["occurrence:1,0"])),
        ("member_distance1", typed("20 mm")),
    ];
    let mut more = one_row("irregular1", row).to_vec();
    more.push(("creation_method", chosen("Identical")));
    let values = plate.rectangular(&more);
    plate.part.panel(Kind::RectangularPattern, &values);
    plate.part.assert_volume(85.0);
    let Definition::RectangularPattern(pattern) = plate.part.last() else {
        panic!("expected a rectangular pattern");
    };
    assert!((pattern.distance_along(0, [1, 0]) - 2.0).abs() < 1e-12); // tol:test
}

/// The user can type a distance of zero before the count, thus only OK refuses it.
#[test]
fn a_distance_of_zero_fails_when_the_direction_has_more_than_one_occurrence() {
    let mut plate = plate();
    let expected = "Edit rectangular pattern failed: spacing2 0 cm";
    let two = [("count2", typed("2")), ("spacing2", typed("0 mm"))];
    let values = plate.rectangular(&two);
    let typed: InitialPanelValues = values
        .iter()
        .map(|(id, v)| ((*id).into(), v.clone()))
        .collect();
    let refusal = PartFeatureSlice::new(Kind::RectangularPattern).panel_refusal(
        &mut plate.part.doc,
        &mut plate.part.eval,
        &typed,
    );
    assert!(refusal.is_none(), "OK stays enabled: {refusal:?}");
    plate
        .part
        .assert_panel_refused(Kind::RectangularPattern, &values, expected);
    let values = plate.rectangular(&two[1..]);
    plate.part.panel(Kind::RectangularPattern, &values);
}

/// A component pattern of an assembly follows these motions (#4378).
#[test]
fn a_pattern_tells_its_faces_and_the_motions_inside_its_boundary() {
    let mut plate = plate();
    let top = plate.top();
    let values = plate.rectangular(&[
        ("count1", typed("4")),
        ("boundary", selected([&top])),
        ("creation_method", chosen("Identical")),
    ]);
    plate.part.panel(Kind::RectangularPattern, &values);
    let part = plate.part.eval.evaluate(&mut plate.part.doc).unwrap();
    let pattern = plate.part.doc.features().features().last().unwrap();
    let (id, name) = (pattern.id().0, pattern.name().to_owned());
    assert_eq!(part.pattern_name(id).unwrap(), name);
    let motions = part.pattern_motions(id).unwrap();
    let steps: Vec<_> = motions.iter().map(|motion| motion[3]).collect();
    assert_eq!(steps, [-3.0, -6.0], "the fourth boss is not on the plate");
    for x in [3.0, 0.0] {
        let face = plate.part.face([x, 0.0, 2.0], [0.0, 0.0, 1.0]);
        let key = face.strip_prefix("face:").unwrap();
        assert_eq!(part.pattern_of_face(key).unwrap(), id, "the boss at {x}");
    }
    let top = top.strip_prefix("face:").unwrap();
    let refused = part.pattern_of_face(top).unwrap_err().to_string();
    assert!(refused.contains("a face of a pattern feature"), "{refused}");
}

#[test]
fn a_circular_pattern_tells_its_turns() {
    let mut plate = plate();
    let values = plate.circular(&[]);
    plate.part.panel(Kind::CircularPattern, &values);
    let part = plate.part.eval.evaluate(&mut plate.part.doc).unwrap();
    let id = plate.part.doc.features().features().last().unwrap().id().0;
    let motions = part.pattern_motions(id).unwrap();
    assert_eq!(motions.len(), 3);
    let first = [0, 4, 8].map(|cell| motions[0][cell]);
    for (actual, expected) in first.into_iter().zip([0.0, 1.0, 0.0]) {
        assert!((actual - expected).abs() < 1e-12, "{first:?}"); // tol:test
    }
}
