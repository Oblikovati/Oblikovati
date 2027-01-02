// SPDX-License-Identifier: GPL-2.0-only
//! Each kind of work feature through its life: make, open again in the panel, change of its source,
//! loss of its source, save and open, visibility, and delete with a dependent (#4432).
use crate::{
    codec::PartCodec,
    feature::FeatureId,
    features::{
        PartFeatureKind as Kind, PartFeatureSlice,
        panel_edit::shown_values,
        test_args_fixture::{Fixture, fixture, selected, typed},
    },
    kernel::ReferenceShape,
};
use oblikovati_api::wire::{
    METHOD_WORK_FEATURES_DELETE, METHOD_WORK_PLANES_LIST, METHOD_WORK_PLANES_REDEFINE as REDEFINE,
};
use oblikovati_command_core::PanelValue;
use serde_json::json;

const XY: &str = "origin/plane/xy";
const X: &str = "origin/axis/x";
const Y: &str = "origin/axis/y";
const Z: &str = "origin/axis/z";
/// Three corners at the top of the box.
const TOPS: [&str; 3] = ["1,0,2", "2,0,2", "2,1,2"];

type Values = Vec<(&'static str, PanelValue)>;

/// One construction; `follows` tells if it moves with the top of the box.
struct Row {
    kind: Kind,
    values: Values,
    follows: bool,
}

/// The references on the box with a fillet.
struct Picks {
    top: String,
    side: String,
    round: String,
    front_edge: String,
    side_edge: String,
    round_edge: String,
}

fn round_box() -> (Fixture, Picks) {
    let mut part = fixture();
    part.add_box();
    let edge = part.edge([1.0, 1.0, 1.0]);
    let fillet = [("edges", selected([&edge])), ("radius", typed("2.5 mm"))];
    part.panel(Kind::Fillet, &fillet);
    let half = 0.5f64.sqrt();
    let middle = 0.25 - 0.25 * half;
    let picks = Picks {
        top: part.face([1.5, 0.5, 2.0], [0.0, 0.0, 1.0]),
        side: part.face([2.0, 0.5, 1.0], [1.0, 0.0, 0.0]),
        round: part.face([1.0 + middle, 1.0 - middle, 1.0], [-half, half, 0.0]),
        front_edge: part.edge([1.5, 0.0, 2.0]),
        side_edge: part.edge([2.0, 0.5, 2.0]),
        round_edge: part.edge([1.0 + middle, 1.0 - middle, 2.0]),
    };
    (part, picks)
}

const fn row(kind: Kind, values: Values, follows: bool) -> Row {
    Row {
        kind,
        values,
        follows,
    }
}

fn plane_rows(on: &Picks) -> Vec<Row> {
    let top = || ("base_plane", selected([&on.top]));
    let edge = || ("edge", selected([&on.front_edge]));
    let corner = || ("point", selected([TOPS[1]]));
    let two_edges = selected([&on.front_edge, &on.side_edge]);
    let angle = ("angle", typed("30 deg"));
    let height = ("distance", typed("1 cm"));
    let tangent = vec![
        ("face", selected([&on.round])),
        ("planes", selected(["origin/plane/yz"])),
    ];
    vec![
        row(Kind::WorkPlaneOffset, vec![top(), height], true),
        row(
            Kind::WorkPlaneMidplane,
            vec![("planes", selected([XY, &on.top]))],
            true,
        ),
        row(
            Kind::WorkPlaneParallelThroughPoint,
            vec![("base_plane", selected([XY])), corner()],
            true,
        ),
        row(
            Kind::WorkPlaneThroughThreePoints,
            vec![("points", selected(TOPS))],
            true,
        ),
        row(
            Kind::WorkPlaneLineThroughPoint,
            vec![edge(), ("point", selected(["2,1,0"]))],
            true,
        ),
        row(
            Kind::WorkPlaneNormalToAxis,
            vec![("axis", selected([Z])), corner()],
            true,
        ),
        row(Kind::WorkPlaneNormalToEdge, vec![edge(), corner()], true),
        row(
            Kind::WorkPlaneAtAngleAboutAxis,
            vec![edge(), top(), angle],
            true,
        ),
        row(Kind::WorkPlaneTwoEdges, vec![("edge", two_edges)], true),
        row(
            Kind::WorkPlaneThroughTwoAxes,
            vec![("axes", selected([X, Y]))],
            false,
        ),
        row(Kind::WorkPlaneTangent, tangent, false),
    ]
}

fn axis_rows(on: &Picks) -> Vec<Row> {
    let corner = || ("point", selected([TOPS[1]]));
    let edge = || ("edge", selected([&on.front_edge]));
    let from = |values| row(Kind::WorkAxisFromGeometry, values, true);
    let round = vec![("face", selected([&on.round]))];
    vec![
        row(Kind::WorkAxisLine, vec![("origin_x", typed("4 cm"))], false),
        row(
            Kind::WorkAxisThroughPoints,
            vec![("points", selected([TOPS[0], "2,1,0"]))],
            true,
        ),
        from(vec![edge()]),
        from(vec![("planes", selected([&on.top, &on.side]))]),
        from(vec![("axis", selected([X])), corner()]),
        from(vec![edge(), ("planes", selected([&on.top]))]),
        row(
            Kind::WorkAxisFromGeometry,
            vec![
                ("face", selected([&on.side])),
                ("point", selected(["2,0,2"])),
            ],
            true,
        ),
        row(Kind::WorkAxisFromGeometry, round, false),
        from(vec![("edge", selected([&on.round_edge]))]),
    ]
}

fn point_rows(on: &Picks) -> Vec<Row> {
    let at = |values| row(Kind::WorkPointAtReference, values, true);
    let meets = |values| row(Kind::WorkPointIntersection, values, true);
    let edges = || ("edge", selected([&on.front_edge, &on.side_edge]));
    let through = ("edge", selected([&on.side_edge]));
    vec![
        row(
            Kind::WorkPointCoordinates,
            vec![("x", typed("4 cm"))],
            false,
        ),
        at(vec![("reference", selected([TOPS[2]]))]),
        at(vec![("edge", selected([&on.front_edge]))]),
        at(vec![edges()]),
        at(vec![("edge", selected([&on.round_edge]))]),
        at(vec![("face", selected([&on.top]))]),
        meets(vec![edges()]),
        meets(vec![
            ("planes", selected([&on.top])),
            ("axis", selected([Z])),
        ]),
        meets(vec![(
            "planes",
            selected([&on.top, &on.side, "origin/plane/xz"]),
        )]),
        meets(vec![through, ("planes", selected(["origin/plane/xz"]))]),
    ]
}

fn system_rows() -> Vec<Row> {
    let origin = || ("origin", selected([TOPS[1]]));
    let along = ("x_point", selected([TOPS[0]]));
    vec![
        row(Kind::Ucs, vec![origin()], true),
        row(Kind::Ucs, vec![origin(), along], true),
    ]
}

/// The part with one work feature after the box and its fillet.
struct Made {
    part: Fixture,
    id: FeatureId,
    label: String,
}

impl Made {
    fn new(mut part: Fixture, row: &Row) -> Self {
        let label = format!("{:?} from {:?}", row.kind, row.values);
        let made = part.try_panel(row.kind, &row.values);
        made.unwrap_or_else(|cause| panic!("{label}: {cause}"));
        part.assert_panel_shows_all_inputs();
        let id = part.doc.features().features().last().unwrap().id();
        Self { part, id, label }
    }

    fn reference(&self) -> String {
        let kind = self.part.doc.features().get(self.id).unwrap();
        let kind = kind.definition().kind();
        format!("{}/{}", kind.trim_start_matches("work-"), self.id.0)
    }

    /// The plane, the line, or the point; a coordinate system gives its XY plane.
    fn geometry(&mut self) -> Result<ReferenceShape, String> {
        let entity = match self.reference() {
            system if system.starts_with("ucs/") => format!("{system}/plane/xy"),
            other => other,
        };
        let part = self.part.eval.evaluate(&mut self.part.doc).unwrap();
        let shape = part.reference_shape(&entity);
        shape.map_err(|_| part.feature_health_summary(self.id))
    }

    fn is_shown(&mut self) -> bool {
        let part = self.part.eval.evaluate(&mut self.part.doc).unwrap();
        let shown = part.shown_datums(&self.part.doc);
        let own = self.reference();
        let is_own = |name: &str| name == own || name.starts_with(&format!("{own}/"));
        shown.iter().any(|(name, _)| is_own(name))
    }

    fn assert_the_panel_changes_nothing(&mut self) {
        let (_, shown) = shown_values(&self.part.doc, self.id).unwrap();
        let (doc, eval) = (&mut self.part.doc, &mut self.part.eval);
        let changed = PartFeatureSlice::edit_from_panel(doc, eval, self.id, &shown);
        assert_eq!(changed, Ok(false), "{}", self.label);
    }

    fn assert_follows(&mut self, follows: bool) {
        let before = self.geometry().unwrap();
        let solid = self.part.doc.features().features()[0].id();
        let higher = [("distance".to_owned(), typed("30 mm"))].into();
        let (doc, eval) = (&mut self.part.doc, &mut self.part.eval);
        PartFeatureSlice::edit_from_panel(doc, eval, solid, &higher).unwrap();
        let after = self
            .geometry()
            .unwrap_or_else(|why| panic!("{}: {why}", self.label));
        assert_eq!(before != after, follows, "{}: {after:?}", self.label);
    }

    /// Without the box, only a work feature that needs it has no geometry, and it tells the cause.
    fn assert_sick_without_the_box(&mut self) {
        let solid = self.part.doc.features().features()[0].id();
        let before = self.geometry();
        self.part.doc.set_suppressed(solid, true).unwrap();
        if let Err(reason) = self.geometry() {
            // The fillet makes the round edges, and the box blocks the fillet.
            let named = ["Extrusion1", "blocked by"]
                .iter()
                .any(|it| reason.contains(it));
            assert!(named, "{}: {reason}", self.label);
        }
        self.part.doc.set_suppressed(solid, false).unwrap();
        assert_eq!(self.geometry(), before, "{}", self.label);
    }

    fn assert_survives_the_file(&mut self) {
        let (before, shown) = (self.geometry(), shown_values(&self.part.doc, self.id));
        let bytes = PartCodec::save_opd(&self.part.doc);
        let bytes = bytes.unwrap_or_else(|cause| panic!("{}: {cause}", self.label));
        self.part.doc = PartCodec::load_opd(&bytes).unwrap();
        assert_eq!(self.geometry(), before, "{}", self.label);
        let again = shown_values(&self.part.doc, self.id).unwrap();
        assert_eq!(again.1, shown.unwrap().1, "{}", self.label);
    }

    fn assert_can_be_hidden(&mut self) {
        for shown in [false, true] {
            self.part.doc.set_datum_visible(self.id, shown).unwrap();
            assert_eq!(self.is_shown(), shown, "{}", self.label);
        }
    }

    /// A grounded plane does not move with its sources and does not need them (#4432).
    fn assert_stays_when_grounded(&mut self) {
        let before = self.geometry();
        self.ground(true);
        self.assert_survives_the_file();
        self.assert_follows(false);
        let changed = self.part.doc.clone();
        let solid = self.part.doc.features().features()[0].id();
        self.part.doc.set_suppressed(solid, true).unwrap();
        assert_eq!(self.geometry(), before, "{}", self.label);
        self.assert_survives_the_file();
        self.part.doc = changed;
        assert_eq!(self.geometry(), before, "{}", self.label);
    }

    fn ground(&mut self, grounded: bool) {
        let list = self.part.request(METHOD_WORK_PLANES_LIST, &json!({}));
        let list = list.unwrap();
        let own = self.reference();
        let mut planes = list["planes"].as_array().unwrap().iter();
        let index = &planes.find(|plane| plane["ref"] == own).unwrap()["index"];
        let change = json!({ "index": index, "grounded": grounded });
        self.part.request(REDEFINE, &change).unwrap();
    }

    fn assert_goes_with_its_dependent(&mut self) {
        let own = self.reference();
        let (kind, values) = match own.split_once('/').unwrap().0 {
            "plane" => (
                Kind::WorkPlaneOffset,
                vec![("base_plane", selected([&own]))],
            ),
            "axis" => {
                let point = ("point", selected(["origin/point/center"]));
                (
                    Kind::WorkAxisFromGeometry,
                    vec![("axis", selected([&own])), point],
                )
            }
            "point" => {
                let base = ("base_plane", selected([XY]));
                let values = vec![base, ("point", selected([&own]))];
                (Kind::WorkPlaneParallelThroughPoint, values)
            }
            _ => {
                let base = selected([&format!("{own}/plane/xz")]);
                (Kind::WorkPlaneOffset, vec![("base_plane", base)])
            }
        };
        self.part.panel(kind, &values);
        assert!(
            self.part.doc.delete_feature(self.id).is_err(),
            "{}",
            self.label
        );
        let request = json!({ "ref": own, "retainDependents": false });
        let deleted = self.part.request(METHOD_WORK_FEATURES_DELETE, &request);
        deleted.unwrap_or_else(|cause| panic!("{}: {cause}", self.label));
        assert_eq!(
            self.part.doc.features().features().len(),
            2,
            "{}",
            self.label
        );
    }
}

fn check(rows: fn(&Picks) -> Vec<Row>) {
    let (_, picks) = round_box();
    for row in rows(&picks) {
        let mut made = Made::new(round_box().0, &row);
        made.assert_the_panel_changes_nothing();
        made.assert_follows(row.follows);
        made.assert_sick_without_the_box();
        made.assert_survives_the_file();
        made.assert_can_be_hidden();
        made.assert_goes_with_its_dependent();
    }
}

#[test]
fn each_work_plane_lives_through_the_changes_of_its_part() {
    check(plane_rows);
}

#[test]
fn each_grounded_work_plane_stays_and_follows_again_without_the_flag() {
    let (_, picks) = round_box();
    for row in plane_rows(&picks) {
        let mut made = Made::new(round_box().0, &row);
        made.assert_stays_when_grounded();
        let held = made.geometry();
        made.ground(false);
        assert_eq!(made.geometry() != held, row.follows, "{}", made.label);
    }
}

#[test]
fn each_work_axis_lives_through_the_changes_of_its_part() {
    check(axis_rows);
}

#[test]
fn each_work_point_lives_through_the_changes_of_its_part() {
    check(point_rows);
}

/// The file had no form for a work point on another work point.
#[test]
fn a_work_point_on_a_work_point_survives_the_file() {
    let (mut part, _) = round_box();
    part.panel(Kind::WorkPointCoordinates, &[("x", typed("4 cm"))]);
    let base = part.doc.features().features().last().unwrap().id();
    for item in [format!("point/{}", base.0), "origin/point/center".into()] {
        let on = row(
            Kind::WorkPointAtReference,
            vec![("reference", selected([&item]))],
            false,
        );
        let mut made = Made::new(part, &on);
        made.assert_survives_the_file();
        part = made.part;
    }
}

#[test]
fn each_coordinate_system_lives_through_the_changes_of_its_part() {
    check(|_| system_rows());
}
