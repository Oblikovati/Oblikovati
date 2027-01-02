// SPDX-License-Identifier: GPL-2.0-only
//! The surface tools of #4395 that use curves, primitives, and meshes.
use crate::slice_fixture::PartFixture;
use oblikovati_part::PartFeatureKind;
use serde_json::{Value, json};

/// The number of the first form of `changed_cage`.
const OTHER_FORM: u64 = 11;

/// The kind and the arguments of a tool that changes a form.
fn cage_change(kind: PartFeatureKind) -> Option<(&'static str, Value)> {
    Some(match kind {
        PartFeatureKind::FreeformInsertEdge => ("freeformInsertEdge", json!({ "edges": [1] })),
        PartFeatureKind::FreeformSubdivide => ("freeformSubdivide", json!({ "faces": [0] })),
        PartFeatureKind::FreeformWeldVertices => {
            ("freeformWeldVertices", json!({ "vertices": [0, 1] }))
        }
        PartFeatureKind::FreeformMakeUniform => ("freeformMakeUniform", json!({})),
        _ => return None,
    })
}

impl PartFixture {
    /// A flat square with its four sides as the curves of two directions.
    pub(crate) fn create_curve_network(&mut self) -> u64 {
        let along = [[[0, 0, 0], [6, 0, 0]], [[0, 6, 0], [6, 6, 0]]];
        let across = [[[0, 0, 0], [0, 6, 0]], [[6, 0, 0], [6, 6, 0]]];
        let args = json!({ "uCurves": along, "vCurves": across });
        self.add_feature("networkSurface", args)
    }

    /// Make one feature of this file, or give the kind to the surfacing fixture.
    pub(crate) fn curve_wire_create(&mut self, kind: PartFeatureKind) -> u64 {
        let (name, args) = match kind {
            PartFeatureKind::RailSurface => {
                let [along, up, _, _] = self.frame();
                ("rail", json!({ "profile": up, "rail1": along }))
            }
            PartFeatureKind::SquareSurface => {
                let [c0, d0, c1, d1] = self.frame();
                ("square", json!({ "c0": c0, "c1": c1, "d0": d0, "d1": d1 }))
            }
            PartFeatureKind::RevolvedSurface => {
                let profile = self.line([6, 0, 0], [6, 4, 0]);
                let args = json!({ "profile": profile, "axisDirection": [0, 1, 0] });
                ("surfaceRevolve", args)
            }
            PartFeatureKind::EditCurve => {
                let curve = self.line([0, 0, 0], [6, 0, 0]);
                let args = json!({
                    "curve": curve,
                    "operation": "offset",
                    "plane": "origin/plane/xy",
                    "distance": "1 cm",
                });
                ("editCurve", args)
            }
            PartFeatureKind::RebuildCurve => {
                let curve = self.line([0, 0, 0], [6, 0, 0]);
                (
                    "editCurve",
                    json!({ "curve": curve, "operation": "rebuild", "spans": 2 }),
                )
            }
            PartFeatureKind::PlanarizeCurve => {
                let curve = self.line([0, 0, 0], [6, 1, 2]);
                let args = json!({ "curve": curve, "projection": "axis", "principalPlane": "xy" });
                ("planarizeCurve", args)
            }
            PartFeatureKind::ProjectCurve => {
                let curve = self.line([1, 1, 5], [2, 1, 6]);
                let args = json!({
                    "curve": curve,
                    "surface": self.top_face_hex(),
                    "vectorOptions": "z",
                });
                ("projectCurve", args)
            }
            PartFeatureKind::CurveFillet => {
                let curve = self.line([0, 0, 0], [6, 0, 0]);
                let second = self.line([0, 0, 0], [0, 6, 0]);
                let args = json!({ "curve": curve, "second": second, "radius": "1 cm" });
                ("curveFillet", args)
            }
            PartFeatureKind::CurveOnSurface => {
                let [c0, d0, c1, d1] = self.frame();
                let sides = json!({ "c0": c0, "c1": c1, "d0": d0, "d1": d1 });
                let surface = json!({ "featureId": self.add_feature("square", sides) });
                let points = [[0.1, 0.1], [0.5, 0.8], [0.9, 0.2]];
                (
                    "curveOnSurface",
                    json!({ "surface": surface, "uvPoints": points }),
                )
            }
            PartFeatureKind::ContourSections => {
                let [c0, d0, c1, d1] = self.frame();
                let sides = json!({ "c0": c0, "c1": c1, "d0": d0, "d1": d1 });
                let surface = json!({ "featureId": self.add_feature("square", sides) });
                let args = json!({ "surfaces": [surface], "normal": [1, 0, 0], "planeCount": 3 });
                ("contourSections", args)
            }
            PartFeatureKind::SymmetricFillet => ("symmetricFillet", self.contact_line_args()),
            PartFeatureKind::FilletFlange => {
                ("filletFlange", self.rolled_line_args("contactCurves"))
            }
            PartFeatureKind::TubeFlange => ("tubeFlange", self.rolled_line_args("contactCurves")),
            PartFeatureKind::PanelGap => ("panelGap", self.rolled_line_args("primaryCurves")),
            PartFeatureKind::ReverseSurfaceUv => {
                let target = json!({ "referenceKey": self.top_face_hex() });
                let args = json!({ "target": target, "operation": "reverseU" });
                ("reverseSurfaceUv", args)
            }
            PartFeatureKind::ObjectCopy
            | PartFeatureKind::ObjectMirror
            | PartFeatureKind::AxisScale
            | PartFeatureKind::RotationalScale => {
                let [c0, d0, c1, d1] = self.frame();
                let sides = json!({ "c0": c0, "c1": c1, "d0": d0, "d1": d1 });
                let source = json!({ "featureId": self.add_feature("square", sides) });
                let name = match kind {
                    PartFeatureKind::ObjectCopy => "duplicateObject",
                    PartFeatureKind::ObjectMirror => "duplicateMirror",
                    PartFeatureKind::AxisScale => "scaleNonProportional",
                    _ => "rotationalScale",
                };
                (name, json!({ "source": source }))
            }
            PartFeatureKind::SymmetryPlaneAlign => {
                let target = json!({ "referenceKey": self.top_face_hex() });
                ("symmetryPlaneAlign", json!({ "target": target }))
            }
            PartFeatureKind::Detach | PartFeatureKind::BreakJoin => {
                let curve = self.line([0, 0, 0], [6, 0, 0]);
                ("detach", json!({ "curve": curve }))
            }
            PartFeatureKind::Attach => {
                let curve = self.line([0, 0, 0], [6, 0, 0]);
                let second = self.line([6, 0, 0], [6, 6, 0]);
                let args = json!({ "curve": curve, "secondCurve": second, "type": "connect" });
                ("attach", args)
            }
            PartFeatureKind::SubdivRevolve => {
                let curve = self.line([4, 0, 0], [4, 0, 6]);
                ("subdivRevolve", json!({ "curve": curve }))
            }
            PartFeatureKind::FreeformThicken => {
                self.surfacing_wire_create(PartFeatureKind::FreeformPlane);
                let body = self.last_body_key();
                let args = json!({ "body": body, "thickness": "3 mm" });
                ("freeformThicken", args)
            }
            PartFeatureKind::FreeformBridge => {
                self.surfacing_wire_create(PartFeatureKind::FreeformBox);
                let body = self.last_body_key();
                let args = json!({ "body": body, "side1": [1], "side2": [3] });
                ("freeformBridge", args)
            }
            PartFeatureKind::FreeformMirror => {
                self.surfacing_wire_create(PartFeatureKind::FreeformBox);
                let body = self.last_body_key();
                let args = json!({ "body": body, "plane": "origin/plane/yz" });
                ("freeformMirror", args)
            }
            kind if let Some(change) = cage_change(kind) => return self.changed_cage(change),
            PartFeatureKind::KeypointCurve => (
                "keypointCurve",
                json!({ "shape": "circle", "points": [[0, 0, 0]], "radius": "2 cm" }),
            ),
            PartFeatureKind::SurfacePrimitive => (
                "surfacePrimitive",
                json!({ "shape": "sphere", "radius": "2 cm", "history": true }),
            ),
            surfacing => return self.repair_surface(surfacing),
        };
        self.add_feature(name, args)
    }

    /// A changed form, and before it a second form, which Make Uniform can take in its place.
    fn changed_cage(&mut self, (name, args): (&str, Value)) -> u64 {
        let forms = [0.2, 0.3].map(|location| {
            let form = self.surfacing_wire_create(PartFeatureKind::FreeformBox);
            let args = json!({ "body": format!("#{form}"), "edges": [0], "location": location });
            self.add_feature("freeformInsertEdge", args)
        });
        assert_eq!(forms[0], OTHER_FORM);
        let mut args = args;
        args["body"] = json!(format!("#{}", forms[1]));
        self.add_feature(name, args)
    }

    fn repair_surface(&mut self, kind: PartFeatureKind) -> u64 {
        match kind {
            PartFeatureKind::UntrimSurface => {
                self.surfacing_wire_create(PartFeatureKind::Trim);
                let surface = self.last_body_key();
                self.add_feature("untrim", json!({ "surface": surface }))
            }
            PartFeatureKind::FreeformFace => {
                let corners = json!([[0, 0, 0], [6, 0, 0], [6, 6, 1], [0, 6, 0]]);
                self.add_feature("freeformFace", json!({ "corners": corners }))
            }
            PartFeatureKind::FreeformConvert => {
                self.surfacing_wire_create(PartFeatureKind::NetworkSurface);
                let surface = self.last_body_key();
                self.add_feature("freeformConvert", json!({ "surface": surface }))
            }
            PartFeatureKind::EditSubdiv => {
                let form = self.surfacing_wire_create(PartFeatureKind::FreeformBox);
                let args = json!({
                    "operation": "bevel",
                    "bodies": [format!("#{form}")],
                    "picks": [[0, 0]],
                    "distance": "1 mm",
                });
                self.add_feature("editSubdiv", args)
            }
            PartFeatureKind::EditMesh => {
                self.add_feature(
                    "surfacePrimitive",
                    json!({ "shape": "sphere", "radius": "2 cm", "history": true }),
                );
                let surface = self.last_body_key();
                let args = json!({ "surface": surface, "operation": "convert" });
                self.add_feature("editMesh", args)
            }
            PartFeatureKind::MeshCurves => {
                let mesh = self.repair_surface(PartFeatureKind::EditMesh);
                let args = json!({
                    "operation": "projectAlong",
                    "meshes": [{ "featureId": mesh }],
                    "others": [self.line([-1, 0, 5], [1, 0, 5])],
                    "direction": [0, 0, -1],
                });
                self.add_feature("meshCurves", args)
            }
            surfacing => self.surfacing_wire_create(surfacing),
        }
    }

    /// The bottom, left, top, and right curves of a frame.
    fn frame(&mut self) -> [Value; 4] {
        [
            self.line([0, 0, 0], [6, 0, 0]),
            self.line([0, 0, 0], [0, 4, 0]),
            self.line([0, 4, 0], [6, 4, 0]),
            self.line([6, 0, 0], [6, 4, 0]),
        ]
    }

    fn line(&mut self, start: [i32; 3], end: [i32; 3]) -> Value {
        let args = json!({ "shape": "line", "points": [start, end] });
        json!({ "featureId": self.add_feature("keypointCurve", args) })
    }

    /// A curve on the floor z = 0 that is 2 cm from the wall x = 0, and the wall.
    fn contact_line_args(&mut self) -> Value {
        let wall = self.square(|y, along| [0.0, y, along]);
        let floor = self.square(|y, along| [along, y, 0.0]);
        let key = self.last_body_key();
        let line = self.line([2, 0, 1], [2, 6, 1]);
        let args = json!({ "curve": line, "operation": "project", "surface": key });
        let line = self.add_feature("editCurve", args);
        assert!(line > floor);
        json!({ "contactCurves": [{ "featureId": line }], "setB": [{ "featureId": wall }] })
    }

    /// A curve in the middle of a surface.
    fn rolled_line_args(&mut self, key: &str) -> Value {
        let line = self.contact_line_args()["contactCurves"].take();
        json!({ (key): line })
    }

    fn square(&mut self, place: impl Fn(f64, f64) -> [f64; 3]) -> u64 {
        let steps = [0.0, 2.0, 4.0, 6.0];
        let rows = steps.map(|y| steps.map(|along| place(y, along)));
        self.add_feature("networkSurface", json!({ "uCurves": rows }))
    }

    pub(crate) fn curve_edit_args(kind: PartFeatureKind) -> Option<Value> {
        Some(match kind {
            PartFeatureKind::RailSurface | PartFeatureKind::SquareSurface => {
                json!({ "crown": "2 mm" })
            }
            PartFeatureKind::RevolvedSurface => json!({ "angle": "90 deg" }),
            PartFeatureKind::EditCurve => json!({ "distance": "2 cm" }),
            PartFeatureKind::RebuildCurve => json!({ "spans": 3 }),
            PartFeatureKind::PlanarizeCurve => json!({ "principalPlane": "yz" }),
            PartFeatureKind::ProjectCurve => json!({ "create": "curves" }),
            PartFeatureKind::CurveFillet => json!({ "radius": "2 cm" }),
            PartFeatureKind::SymmetricFillet => json!({ "formFactor": "0.8" }),
            PartFeatureKind::FilletFlange => json!({ "wallAngle": "10 deg" }),
            PartFeatureKind::TubeFlange => json!({ "flange": { "length": "15 mm" } }),
            PartFeatureKind::PanelGap => json!({ "gapDistance": "3 mm" }),
            PartFeatureKind::ReverseSurfaceUv => json!({ "operation": "swapUv" }),
            PartFeatureKind::ObjectCopy => json!({ "translation": ["2 cm", "0 cm", "0 cm"] }),
            PartFeatureKind::ObjectMirror => json!({ "mirrorPlane": "yz" }),
            PartFeatureKind::AxisScale => json!({ "scale": ["2", "1", "0.5"] }),
            PartFeatureKind::RotationalScale => json!({ "factor": "1.5", "angle": "30 deg" }),
            PartFeatureKind::SymmetryPlaneAlign => json!({ "tangentScale": "0.5" }),
            PartFeatureKind::Detach | PartFeatureKind::BreakJoin => json!({ "at": 0.25 }),
            PartFeatureKind::Attach => json!({ "position": "1 mm" }),
            PartFeatureKind::ContourSections => json!({ "stepSize": "20 mm" }),
            PartFeatureKind::CurveOnSurface => json!({ "degree": 2, "closed": true }),
            PartFeatureKind::SubdivRevolve => json!({ "sweepEnd": "180 deg" }),
            PartFeatureKind::FreeformThicken => json!({ "thickness": "5 mm" }),
            PartFeatureKind::FreeformBridge => json!({ "faces": 4 }),
            PartFeatureKind::FreeformInsertEdge => json!({ "location": 0.7 }),
            PartFeatureKind::FreeformSubdivide => json!({ "width": 3 }),
            PartFeatureKind::FreeformWeldVertices => json!({ "mode": "midpoint" }),
            PartFeatureKind::FreeformMakeUniform => json!({ "body": format!("#{OTHER_FORM}") }),
            PartFeatureKind::FreeformMirror => json!({ "weldTolerance": "0.02 mm" }),
            PartFeatureKind::KeypointCurve | PartFeatureKind::SurfacePrimitive => {
                json!({ "radius": "3 cm" })
            }
            PartFeatureKind::UntrimSurface => json!({ "stages": "last" }),
            PartFeatureKind::FreeformFace => {
                json!({ "corners": [[0, 0, 0], [6, 0, 0], [6, 6, 2], [0, 6, 0]] })
            }
            PartFeatureKind::FreeformConvert => json!({ "facesWidth": 2 }),
            PartFeatureKind::EditSubdiv => json!({ "divisions": 2 }),
            PartFeatureKind::EditMesh => json!({ "operation": "smooth", "passes": 2 }),
            PartFeatureKind::MeshCurves => json!({ "direction": [0, 0.1, -1] }),
            _ => return None,
        })
    }
}
