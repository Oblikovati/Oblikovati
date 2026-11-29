# Changelog

## [Unreleased]

### Added

- Added a desktop Sweep preview and typed API creation for a closed profile with a straight sketch path. Accepted sweeps persist their sketch sources and support Undo and Redo. Updated the Extrude, Revolve, Sweep, Derive, and Import icons from the feature artwork. Added taper in the typed API and Sweep Properties for circular profiles on normal straight paths. Edit Feature reopens the Sweep inputs and previews the revised taper before acceptance. Added Fixed orientation for straight-path Sweep and disabled acceptance of Guide drafts without a reference. The saved path can be cleared and restored while editing a Sweep. Added saved Follow Path twist and angle validation for a centered circular profile on a normal straight path. A cleared Sweep profile can be reselected from its original sketch in the viewport. Enabled the Sweep single-selection checkbox for the current draft. Sweep presets save and apply orientation and angles independently of the selected geometry. The Twist menu offers recently accepted expressions. Added New Solid naming and Sweep Join with a single eligible target. Added Sweep Cut and a warning when a Cut edit would leave the body unchanged. Added Surface output for an untapered Follow Path Sweep from a single circular profile and straight path. Added the Loft ribbon command, empty-Part guidance, and individual point and circle section picks. Added tapered solid previews and saved Loft creation from two circular sketch sections. Added an Automatic Mapping toggle and draft point sets in the Loft Transition tab. Added browser reopening of Loft with its saved sections and preview, and cancellation of Closed Loop and Merge Tangent Faces draft changes. Added Rails and Center Line path mode selection with required-geometry prompts and preview restoration. Added Surface Loft preview, commit, and replay from two circular sections. Added section rows for manual Loft point sets and preserved the existing surface when cancelling an incomplete set. Added viewport selection and persistence of a straight Loft Center Line. Added counts to the Solid Bodies folder. Added intermediate Loft placement along a straight Center Line, a Section Dimensions editor, and preview annotations for position and area. Enabled double-click editing of a placed section and updates to its area and distance along the guide. Added a Closed Loop warning for a straight Center Line and preserved the saved Loft when the user cancels the edit. Added a Conditions tab to edit, preview, and save the first section's takeoff angle and weight on a circular Loft surface. Added Part Create Revolve across the model (Part program version 44), Martensite adapter, typed automation API, and dockable Revolution Properties panel on a shared Feature Properties shell, supporting empty-part sketch-on-plane entry, full-turn, partial (`Default`, `Flipped`, `Symmetric`, `Asymmetric`), `Surface`, and `Join`/`Cut`/`Intersect`/`New Solid` Booleans, `R` shortcut entry, viewport axis picking, owned angle model parameters with `Parameters` inspection, angle range validation, presets, `Edit Feature`, and Undo/Redo. Added smooth Phong shading with analytical per-vertex surface normals, cofactor-transformed assembly normals, batched `Graphic3dStructure` triangle arrays, and refined default display tessellation (`0.002` cm chordal, `0.1` rad angular). Added Part Create Coil across the model (Part program version 45), Martensite `BRepOffsetAPIMakePipeShell` adapter, typed automation API, and dockable `Coil` Properties panel supporting `Pitch and Revolution`, `Revolution and Height`, `Pitch and Height`, and `Spiral` methods, taper, left/right rotation, Origin axis selection and reversal, closed start/end flat and transition angles, profile/parameter validation, and `Edit Feature`. Added Part Create Emboss across the model (Part program version 46), Martensite named Boolean adapter, typed automation API, and dockable `Emboss` Properties panel with `Sketch Doctor` open-loop diagnosis, raised/engraved/from-plane operations, `0,0` taper and direction reversal, `Wrap to Face` planar face selection, browser double-click editing, and failure/out-of-range modals. Added Part Create Derive across the model (Part program version 47), Martensite transform adapter, session source loader, typed automation API, `Select Component` file picker, and dockable `Derived Part` dialog (`Objects`, `Options`, `Representation` tabs, derive styles, scaling, `XY`/`YZ`/`XZ` mirroring, Model Browser double-click source opening, and `Edit Derived Part` live preview). Added Part Create Rib across the model (Part program version 48), Martensite solid Boolean adapter (plus tightened inward Shell corner offset tolerance and stale face-selection cleanup), typed automation API, and dockable `Rib` Properties panel (`Shape`, `Draft` with live `At Top`/`At Root` diagram, and `Boss` tabs, red non-positive thickness validation, sketch-required tip, and failure/out-of-range recovery modals). Added Part Create Decal across the model (Sketch recipe version 18 for placed sketch images and Part program version 49), Martensite face-lineage adapter, typed `sketch.addImage` and `features.add "decal"` APIs, and dockable `Decal` Properties panel (`Image` and `Face` selectors, `Automatic Face Chain`, planar-gated `Wrap to Face`, image-sketch-required tip modal, and browser double-click edit/cancel). Added Part Import across the model (Part program version 50), Martensite STEP/STL exchange (`martensite-tkdestep` and `martensite-tkdestl`), typed `features.add "import"` API, `Manage > Insert > Import` command, `Import File` picker with exchange filters, `STL Import Options` modal (7 unit choices, Template Units, Bounding Box, Translation Report, and gated Color/RGB), `3rd Party` browser folder, dockable `Import` STEP panel (`Convert Model` / `Reference Model`, Object Filters, Part Options `Surfaces`, `Select > Load Model` preview), and associative reference browser context menu (`Edit Import`, `Suppress Link`/`Unsuppress Link` with crossed-link indicator, and `Break Link`). Added Part Create Unwrap across the model (Part program version 51), Martensite planar surface shell adapter (`BlendNamedTopology::from_unwrap_shell`), typed `features.add "unwrap"` API, 3D Model `Create > Unwrap` command, and dockable `Unwrap` Properties panel (`Faces` + `Clear`, `Auto Face Chain`, `Merge Result Body`, `Alignment Vertex`, 4 `Alignment` planes, `Linear Result` / `Rigid Result` / `Seam Edges` status-bar selectors, `Surface Bodies` browser listing, and double-click `Edit Feature`). Added the multi-threaded WebAssembly (`wasm32-unknown-unknown` `+atomics`) and WebGPU (`martensite-webgpu`) browser platform target, including `MemoryDocumentFiles` in `oblikovati-persistence`, `martensite-render-core` and WebGPU/DOM canvas support in `oblikovati-viewport`, the zero-`unsafe` `oblikovati-web` workbench crate and browser shell (`web/`), `cargo xtask wasm-check`/`wasm-build`/`wasm-package`, and the independent `app.oblikovati.org` Hetzner K3s deployment pipeline (`deploy/web/`, `.github/workflows/web-deploy.yml`). Added Part Modify Hole v2 across the model (Part program version 52 with `HoleKind`, `HoleSeat`, `HoleDrillPoint`, `HoleTerminationSurface`, `HoleFastenerSpec`, `HoleThreadSpec`, `direction_flipped`, `extend_start`, and `DocumentSnapshot::edit_hole`), Martensite single-revolved B-rep cut tool (`BRepPrimAPIMakeRevol::full`) with exact analytic volumes, degenerate apex-edge naming, and live red cut-volume preview, typed automation create/edit helpers, and the v1.1 dockable `Hole` Properties panel (`280px`, `Input Geometry`, 4 Hole types with fastener clearance & metric/NPT thread catalogs, 4 Seat types, `Distance`/`Through All`/`To Surface` with Origin plane picking, live vector cross-section diagram, `Extend Start`, validation indicators, `Preset Settings` with `Sort Order` & `New Hole Default`, browser `Edit Feature`, and sketch center-point placement). Added Part Modify Slot across the model (Part program version 53 with `SlotShape`, `SlotSeat`, `SlotEndMill`, `SlotCenterMarks`, rotation, `iMate`, `Extend Start`, and `DocumentSnapshot::{create_slot, edit_slot}`), Martensite exact rounded stadium and rectangular prism cut tools plus stepped counterbore/spotface and lofted countersink seats with live red cut-volume preview, typed automation create/edit helpers, `Modify` ribbon expansion entry, and the v1.1 dockable `Slot` Properties panel (`280px`, `length >= width` red validation, clearance fastener fit, `To Surface` Origin plane termination, `90°` End Mill point & countersink, center marks, and browser `Edit Feature`). Added Part Modify Fillet v2 across the model (Part program version 54 with `FilletMode`, `FilletContinuity`, `FilletEdgeSet`, `FilletVariablePoint`, `FilletCornerSetback`, `FilletAdvancedOptions`, and `DocumentSnapshot::edit_fillet` while keeping v1 recipes byte-identical), Martensite `BRepFilletAPIMakeFillet` (`Smooth G2` polynomial continuity, variable-radius laws, multi-edge-set radii, shared-vertex/loop/feature/solid topology queries, and partial-blend partitioning), typed automation helpers, and the upgraded `Fillet` Properties panel (`Constant`/`Variable`/`Setbacks`, `Edge`/`Loop`/`Feature`/`Solid`, `Smooth Radius Transition`, `Tangent`/`Smooth G2`, `Corner Setbacks` with `Minimal` and status-bar `"No vertex available"`, `Advanced Properties`, zero-radius validation, and the `Create Fillet` partial-blend recovery modal). Fixed `MemoryDocumentFiles` virtual path normalization on Windows to root at `C:\` so `oblikovati-web` export paths resolve as absolute canonical paths across platforms. Added Part Modify Chamfer v2 across the model (Part program version 55 with `ChamferMode`, `ChamferDrivenDimension`, `ChamferPartialSpec`, `ChamferOptions`, and `DocumentSnapshot::edit_chamfer` while keeping v1 recipes byte-identical), Martensite `BRepFilletAPIMakeChamfer` (`Distance & Angle`, `Two Distances`, and exact Boolean cut-wedge `Partial` bevels plus `NamedSolid::edge_span`), typed automation helpers, and the upgraded `Chamfer` Properties panel (`Chamfer` & `Partial` tabs, `Set Driven Dimension`, `Reverse`, `Edge Chain`/`Setback`, `Apply` continuation, red zero-distance validation, `Create Chamfer` failure recovery with `Edit`, and upper-left viewport-clamped fitted layout). Added Part Modify Shell v2 across the model (Part program version 56, Shell recipe version 2 with `UniqueFaceThickness` per-face overrides, `ShellAdvancedOptions`, `AllowApproximation`, and `DocumentSnapshot::edit_shell`), Martensite `BRepOffsetAPIMakeThickSolid` (`Inside`/`Outside`/`Both`, per-face thickness overrides, `Rounded` `JoinType::Arc`, and tangent face-chain expansion), typed automation helpers, and the upgraded `Shell` Properties panel (`Remove Faces`, `Unique face thickness`, `Automatic Face Chain`, `More` `Rounded`/`Approximation`, validation, and failure recovery). Added Part Modify Draft across the model (Part program version 57 with `DraftMode`, `DraftDirection`, `DraftPullFace`, `DraftAngleSpec`, and `DocumentSnapshot::{create_draft, edit_draft}`), Martensite `BRepOffsetAPIDraftAngle` wedge tapering with exact analytic volumes, typed automation helpers, and the dockable `Face Draft` Properties panel (`Fixed Edge`/`Fixed Plane`/`Parting Line`, `Pull Direction`, `Flip`, `Faces`, `Draft Angle`, `Symmetric`/`Asymmetric`, `Automatic Face Chain`, and `Edit Feature`). Added Part Modify Combine across the model (Part program version 59 with `CombineOperation`, `CombineDefinition`, and `DocumentSnapshot::{create_combine, edit_combine}`), Martensite named multi-body Boolean (`Join`/`Cut`/`Intersect`, `Keep Toolbody`, `New Solid`), typed automation helpers, and the dockable `Combine` Properties panel (multi-body selector, `Keep Toolbody`, `New Solid`, validation, and `Edit Combine Feature` modal recovery). Added Part Modify Thread across the model (Part program version 58 with `ThreadHandedness`, `ThreadSpecification`, `ThreadDefinition`, and `DocumentSnapshot::{create_thread, edit_thread}`), Martensite cylindrical/conical face classification (`BRepAdaptorSurface` + `BRepClass3dSolidClassifier`), straight-pipe-on-cone compatibility validation, and helical cosmetic display overlays (`THREAD_OVERLAY_COLOR`), typed automation helpers, and the dockable `Thread` Properties panel (`Full Depth`/`Depth`/`Offset`, `Display thread in model`, `ISO Taper External`/`JIS Pipe Threads`/`ANSI Metric M Profile` catalogs, `Right Hand`/`Left Hand`, no-threadable-faces notice, zero-depth validation, and `Edit Thread Feature Failed` recovery modal). Added Part Modify Delete Face across the model (Part program version 63 with `DeleteFaceDefinition`, `DeleteFaceRecipe`, and `DocumentSnapshot::{create_delete_face, edit_delete_face}`), Martensite unhealed open-shell conversion (solid→surface body) and healed `BRepAlgoAPIDefeaturing` with `"Create DelFace feature failed"` validation, typed automation helpers, and the dockable `Delete Face` Properties panel (`Faces` selector + clear preserving `Heal Remaining Faces`, `Edit`/`Cancel` failure recovery, and browser `Edit Feature`). Added Part Modify Thicken/Offset across the model (Part program version 60 with `ThickenOffsetDefinition`, `ThickenOffsetRecipe`, `ThickenOutput`, `ThickenDirection`, `ThickenBoolean`, `ThickenApproximation`, and `DocumentSnapshot::{create_thicken_offset, edit_thicken_offset}`), Martensite solid thicken (`NewSolid`/`Join`/`Cut`/`Intersect`, `Automatic Blending`), Offset Surface shells (`OffsetSrf` / `Srf1`), and G1 tangent-continuous face chaining (`NamedSolid::tangent_face_chain`), typed automation helpers, and the dockable `Thicken/Offset` Properties panel (`Solid`/`Surface` toggle, `Distance` red validation, `Automatic Face Chain`, `Automatic Blending`, `Advanced Properties` approximation & locale percentage formatting, and `"Edit Thicken"` error modal recovery). Added Part Modify Direct Edit across the model (Part program version 62 with `DirectEditMode`, `DirectEditSelectionFilter`, `DirectEditCoordinateMode`, `DirectEditScaleMode`, `DirectEditOperation`, `DirectEditDefinition`, and `DocumentSnapshot::{create_direct_edit, edit_direct_edit}`), Martensite B-rep transforms (`BRepBuilderAPITransform` for uniform scale/translation/rotation and `BRepBuilderAPIGTransform` for non-uniform scaling), typed automation helpers, and the floating in-canvas `Direct Edit` toolbar (`Move`/`Size`/`Scale`/`Rotate`/`Delete`, `Faces`/`Solids` selection menu, `Uniform`/`Non Uniform` scale fields, `Local`/`World` coordinate menu, `Snap Parallel` prompt, green `+` apply, two-stage red `X` clear/close, viewport manipulator gizmos, and Model Browser child operation rows `Direct Edit1 > Scale1`). Added Part Modify Split across the model (Part program version 61 with `SplitMode`, `SplitKeepSide`, `SplitTool`, `SplitTarget`, `SplitDefinition`, multi-output `body_lineage::replace_with_outputs`, and `DocumentSnapshot::{create_split, edit_split}`), Martensite `BRepAlgoAPISplitter` face/solid splitting with analytic volume conservation and `"split-a"`/`"split-b"` body keys, typed automation helpers, and the dockable `Split` Properties panel (`Faces`/`Solid` mode switch, `All Faces`, 3 `Keep Side` options, curve/plane/face/solid picking, `Solid4`/`Solid5` multi-body naming, and browser `Edit Feature`). Added Part Modify Mark across the model (Part program version 64 with `MarkType`, `MarkMethod`, `MarkDirection`, `MarkGeometrySet`, `MarkDefinition`, and `DocumentSnapshot::{create_mark, edit_mark}`), Martensite solid-body/volume eligibility checks, B-rep shared-edge BFS `NamedSolid::connected_face_chain` (45-face chain), and sketch-curve imprint overlays, typed automation helpers, and the dockable `Mark` Properties panel (`Mark Geometry Sets` with `+`, `Mark Surface`/`Mark Through`, `Method`, `Automatic Face Chain`, multiple-solid and no-volume notice modals, and browser `Edit Feature`). Added Part Modify Finish across the model (Part program version 65 with `FinishType`, `FinishDefinition`, `FinishRecipe`, `FinishMetadata`, and `DocumentSnapshot::{create_finish, edit_finish}`), Martensite exact analytic face-area calculation and per-face finish appearance overrides (`finish_face_colors`), typed automation helpers, and the dockable `Finish` Properties panel (`Appearance`/`Material Coating`/`Heat Treatment`/`Surface Texture`/`Paint` types, `Process`/`Appearance`/`Hardness`/`Depth`/`Thickness` fields, `Included`/`Excluded` toggle, collapsible `Finishes` Model Browser folder with `[!]` warning badge on suppressed upstream bodies, and browser `Edit Feature`). Added Part Work Features Work Axis across the model (`WorkAxisLine::{plane_intersection, normal_to_plane_through_point, parallel_to_line_through_point}` and `WorkGeometryEvaluation::axes`), Martensite analytic vertex/edge/revolved-face axis queries (`BRepAdaptorCurve` / `BRepAdaptorSurface`), 3D viewport depth-tested datum axis overlays (`ViewportDatumAxis`), `3D Model > Work Features > Axis` split ribbon dropdown (all 8 creation methods), interactive picking (including internal cylindrical revolved faces and `Hole1` browser click persistence), status-bar prompts, and selection highlighting. Added Part Work Features User Coordinate System (UCS) across the model (Part program version 69 with `UcsRecipe`, Gram-Schmidt orthonormalized `UcsDefinition`, `ResolvedUcs` with 7 child work features, and `DocumentSnapshot::{create_ucs, edit_ucs, set_ucs_visible}`), 3D-projected RGB triad viewport overlay with stage handle rings, `3D Model > Work Features > UCS` ribbon command, interactive 3-stage placement (origin vertex, X direction, Y direction) and `Escape` cancellation, expandable `UCS1` Model Browser node with 7 child work features, `Redefine Feature`, and persisted `Visibility` toggle. Added Part Work Features Work Point across the model (Part program version 66 with `WorkPointConstruction` analytic constructors `OnVertex`/`LoopCenter`/`Grounded`/`TwoLines`/`PlaneAndLine`/`ThreePlanes` and `WorkGeometryEvaluation::points`), `3D Model > Work Features > Point` split ribbon dropdown (all 9 constructors), 3D-projected Work Point viewport markers, Grounded Point 3D move triad and `DockableWindow`-registered `GroundedPointHud` coordinate dialog, Origin/solid-vertex/circular-loop picking, Escape cancellation, and transactional `Work Point{N}` creation. Added Part Work Features Work Plane across the model (Part program version 68 with `WorkPlaneExtendedDefinition` covering midplane parallel/angle-bisector, three-point, parallel-through-point, normal-to-axis, angle-to-plane, two coplanar edges, torus midplane, all three tangent constructors, grounding, flip normal, redefinition, and visibility), Martensite exact B-rep work-plane topology queries (`NamedKeyedVertexHit`, `named_vertex_hits_on_ray`, straight-edge, torus-midplane, and tangent-plane solvers), typed automation creation, full `3D Model > Work Features > Plane` ribbon dropdown + interactive `WorkPlaneDialog` + live `Offset` preview and Enter commit, depth-ordered multi-candidate viewport picking, live `ViewportDatumPlane` previews, and browser `Visibility` toggle. Added Part Surface Extend Surface across the model (Part program version 71 with `ExtendSurfaceMethod`, `ExtendSurfaceExtent`, `ExtendSurfaceTermination`, `ExtendSurfaceDefinition`, `ExtendSurfaceRecipe`, and `DocumentSnapshot::{create_extend_surface, edit_extend_surface}`), Martensite free-boundary BFS edge chaining (`surface_boundary_edge_chain`), exact B-rep `Extend`/`Stretch` planar half-plane outward extension (`1000 -> 1200 -> 1400 -> 1750 mm²`), typed automation helpers, `3D Model > Surface > Extend` ribbon panel (`RibbonPanel::PartSurface`), dockable `Extend Surface` Properties panel (`Edge Chain`, `Distance`/`To`, `Extend`/`Stretch`), translucent surface preview, and Model Browser `Edit Feature`. Added Part Surface Boundary Patch across the model (Part program version 70 with `BoundaryCondition`, `BoundaryCurveRef`, `BoundaryEdgeSet`, `BoundaryPatchRecipe`, `BoundaryPatchDefinition`, and `DocumentSnapshot::{create_boundary_patch, edit_boundary_patch}`), Martensite planar/conic B-rep patch shell construction (`BlendNamedTopology::from_boundary_patch_shell`, `Srf1`..`Srf5`), automatic closed-loop edge chaining and interior diagonal rejection, typed automation helpers, `3D Model > Surface > Boundary Patch` ribbon command, dockable `Boundary Patch` Properties panel (`Automatic Edge Chain`, `Edges1`/`Edges2`, `G0`/`G1`/`G2` condition icons + weight, `Guide Rails`), translucent Surface Warm-Amber preview, and Model Browser `Edit Feature`. Added Part Surface `Ruled Surface` across the model (Part program version 76 / Source version 66, `RuledSurfaceRecipe` and `DocumentSnapshot::{create_ruled_surface, edit_ruled_surface}`), Martensite Normal/Tangent/Sweep ruled-surface B-rep shell evaluation (`BlendNamedTopology::from_ruled_surface_shell`) with tangent-edge chaining and draft angle, typed automation helpers, `3D Model > Surface > Ruled Surface` ribbon command, dockable `Ruled Surface` Properties panel with direction arrow overlay, Flip, vector pick, presets, `Edit Feature`, and Undo/Redo. Added Part Surface `Replace Face` across the model (Part program version 72 / Source version 62, `ReplaceFaceRecipe` and `DocumentSnapshot::{create_replace_face, edit_replace_face}`), Martensite B-rep face replacement with `Automatic Face Chain` tangent expansion, outward extension/fuse, inward/tilted surface splitting, and named failure recovery, typed automation helpers, `3D Model > Surface > Replace Face` ribbon command, dockable `Replace Face` Properties panel, `DesktopOwner` solid-priority picking/preview, `Edit Feature`, and Undo/Redo. Added Part Surface `Stitch` across the model (Part program version 74 / Source version 64, `StitchRecipe` and `DocumentSnapshot::{create_stitch, edit_stitch}`), Martensite `BRepBuilderAPISewing` surface sewing and free/near-tangent edge gap analysis, typed automation helpers, `3D Model > Surface > Stitch` ribbon command, tabbed `Stitch`/`Analyze` dialog (`Maintain as surface`, `Maximum Tolerance`, `Remaining Free Edges`, `Apply`/`Done`), `DesktopOwner` surface picking and live preview, `Edit Feature`, and Undo/Redo. Added Part Surface `Trim` across the model (Part program version 75 / Source version 65, `SurfaceTrimRecipe` and `DocumentSnapshot::{create_surface_trim, edit_surface_trim}`), Martensite `BRepAlgoAPISplitter` surface trimming with analytic area conservation and two-region removal preview (`BlendNamedTopology::from_trimmed_shell_preserving_body`), typed automation helpers, `3D Model > Surface > Trim` ribbon command, dockable `Trim Surface` dialog (`Cutting Tool`, `Remove` + `Flip`, `OK`/`Apply`/`Cancel`), `DesktopOwner` plane/face picking and live preview, `Edit Feature`, and Undo/Redo. Added Part Pattern `Mirror` v2 across the model (Part program version 79 / Source version 69, extending `MirrorRecipe` with Features/Solid mode, Remove Original, Included Work-Surface Features, `Optimized`/`Identical`/`Adjust` compute methods, and `DocumentSnapshot::replace_mirror` while preserving v1 backward compatibility), Martensite `BRepBuilderAPITransform` B-rep reflection for solids, surface shells, and features (`SketchPrism`, `SketchEmboss`, `Chamfer`/`Fillet`), typed automation helpers, `3D Model > Pattern > Mirror` ribbon command, dockable `Mirror` Properties panel with `Edit Mirror Pattern Failure` recovery modal, `DesktopOwner` picking and live datum/geometry preview, `Edit Feature`, and Undo/Redo. Added Part Surface `Fit Mesh Face` across the model (Part program version 78 / Source version 68, `FitMeshFaceType`, `FitMeshFaceRecipe`, and `DocumentSnapshot::{create_fit_mesh_face, edit_fit_mesh_face}`), Martensite planar/analytic (`Cylinder`/`Cone`/`Sphere`/`Torus`)/3x3 Bezier `Freeform` surface shell fitting (`BlendNamedTopology::from_fit_mesh_face_shell`) with geodesic mesh brush expansion, typed automation helpers, `3D Model > Surface > Fit Mesh Face` ribbon command, dockable `Fit Mesh Face` and `Redefine` Properties panels (`Brush Size`/`Tolerance` calibrated sliders, MRU, empty-mesh notice), `DesktopOwner` facet picking and live preview, `Edit Feature`/`Repeat Fit Mesh Face`/`Redefine`, and Undo/Redo. Added Part Pattern `Rectangular Pattern` v2 across the model (Part program version 80 / Source version 70, extending `RectangularPatternRecipe` with `RectangularPatternOptions` for Features/Solids mode, direction refs/flips, distributions, local irregular distances, `Optimized`/`Identical`/`Adjust` compute methods, orientation, and boundary extents while preserving v1 backward compatibility), Martensite generalized `evaluate_named_feature_pattern` (`SketchPrism`, `SketchEmboss`, `Chamfer` cut-wedge reconstruction, `SolidBody`, and planar face boundary filtering `AllInside`/`Centroid`/`OccurrenceBase`), typed automation helpers, `3D Model > Pattern > Rectangular` ribbon command, dockable `Rectangular Pattern` Properties panel with `Edit rectangular pattern failed` recovery modal, `DesktopOwner` picking and live preview, `Edit Feature`, and Undo/Redo. Added Part Pattern `Circular Pattern` v2 across the model (Part program version 81 / Source version 71, extending `CircularPatternRecipe` with v2 options for Features/Solids mode, axis refs/flip, placement/angle/midplane, irregular angles, `Fixed`/`Incremental` orientation, `Optimized`/`Identical`/`Adjust` creation methods, and boundary extents while preserving v1 backward compatibility), Martensite `evaluate_named_circular_pattern_feature`, typed automation helpers, `3D Model > Pattern > Circular` ribbon command, dockable `Circular Pattern` Properties panel, `DesktopOwner` picking and live preview, `Edit Feature`, and Undo/Redo. Added Part Pattern `Sketch Driven Pattern` across the model (Part program version 82 / Source version 72, `SketchDrivenPatternDefinition`, `SketchDrivenPatternRecipe`, and `DocumentSnapshot::{create_sketch_driven_pattern, replace_sketch_driven_pattern}`), Martensite B-rep sketch-point pattern evaluation (`evaluate_named_sketch_driven_pattern`, base-point translation, reference-face normal alignment, and Optimized failure validation), typed automation helpers, `3D Model > Pattern > Sketch Driven` ribbon command, dockable `Sketch Driven Pattern` Properties panel with auto point-sketch detection, `DesktopOwner` picking/vertex raycasting/preview, `Edit Feature`, and Undo/Redo. Added Part Modify `Move Bodies` v2 across the model (Part program version 83 / Source version 73, MoveBody v2 persisted multi-move metadata and `DocumentSnapshot::replace_move_body` while preserving v1 compatibility), typed automation helpers, full dockable `Move Bodies` dialog (move list, `Apply`/`Done`, `Free Drag`/`Move Along Ray`/`Rotate About Line` controls, and in-place `Edit Feature`), `DesktopOwner` body/edge picking and preview overlay, and Undo/Redo. Added Part Modify `Copy Object` across the model (Part program version 84 / Source version 74, `CopyObjectMethod`, `CopyObjectOutput`, `CopyObjectRecipe`/`CopyObjectDefinition`, and `DocumentSnapshot::{create_copy_object, edit_copy_object}`), Martensite isolated B-rep face-copy shell evaluation (`BlendNamedTopology::from_copy_object_shell`, `Delete Original`, `Join Existing`, `Surface`/`Composite`/`Repaired Geometry`), typed automation helpers, expanded `Modify > Copy Object` ribbon command, dockable `Copy Object` / `Composite1` Properties & `Redefine` panel, `DesktopOwner` body picking and Indigo-Violet preview, and Undo/Redo. Added Part Modify `Bend Part` across the model (Part program version 85 / Source version 75, `BendPartInputMode`, `BendPartSide`, `BendPartRecipe`/`BendPartDefinition`, and `DocumentSnapshot::{create_bend_part, edit_bend_part}`), Martensite B-rep neutral-cylinder solid bending (`bend_part` / `bend_part_geom`, `Radius + Angle`, `Radius + Arc Length`, `Arc Length + Angle`, `Left`/`Right`/`Both` sides, minimum radius & self-intersection validation), typed automation helpers, expanded `Modify > Bend Part` ribbon command, dockable `Bend Part` Properties panel, `DesktopOwner` sketch-line picking and live bend preview, `Edit Feature`, and Undo/Redo. Added Part Freeform environment and `Freeform Box` across the model (Part program version 87 / Source version 77, extensible `FreeformDefinition`/`FreeformPrimitive::Box`, `finished` lifecycle, and `DocumentSnapshot` Freeform commands), Martensite certified rounded B-rep solid evaluation (`BlendNamedTopology::from_freeform_solid`), typed automation helpers, contextual `Freeform` ribbon tab (`Create > Box`, `Return > Finish Freeform`) and `3D Model > Create Freeform > Box`, dockable `Box` dialog, 2-level Catmull-Clark rounded preview with subdivision lines and symmetry planes, `Form1` Model Browser node, and Undo/Redo. Added Part Author `iMate` across the model (Part program version 88 / Source version 78, `IMateConstraintType`, `IMateSolution`, `IMateDefinition`/`IMateRecipe`, and `DocumentSnapshot::{create_imate, edit_imate}`), Martensite topology verification (`imate_evaluation`), typed automation helpers, `Manage > Author > iMate` ribbon command with native artwork, dockable `Create iMate` Properties panel, `iMates` Model Browser folder with `Edit Feature`, `DesktopOwner` picking and preview, and Undo/Redo. Added Part Surface `Repair Bodies` and the `Repair` environment across the model (Part program version 77 / Source version 67, `RepairBodiesDefinition`/`RepairBodiesRecipe`, `RepairBodyStatus`, and `RepairBodyOperation`), Martensite B-rep unstitch/restitch (`BRepBuilderAPISewing`), face-orientation reversal, `Find Errors` coedge diagnostics, `Heal Errors` allowable-change healing, planar `Boundary Patch` preview meshing, and deterministic 360° torus revolve seam-edge disambiguation, typed automation helpers, `3D Model > Surface > Repair Bodies` command and contextual `Repair` ribbon tab (`Find Errors`, `Heal Errors`, `Unstitch`, `Stitch`, `Transfer Surface`, `Reverse Normal`, `Edit Regions`, `Extract Loop`, `Intersect Face`, `Boundary Trim`, `Extend Faces`, `Boundary Patch`, `Finish Repair`), `Repaired Geometry1` browser health badges, `NativeHeadWindow` input-batch timestamping for slow debug double-clicks, and Undo/Redo. Added Part Modify `Simplify` across the model (Part program version 86 / Source version 76, `SimplifyDefinition`/`SimplifyRecipe`, size/manual exclusions, box/cylinder envelopes, and feature-removal range filters), Martensite B-rep box/cylinder envelope solid generation (`simplify_evaluation`), typed automation helpers, `3D Model > Simplification > Simplify` ribbon command, dockable `Simplify` Properties panel (`Exclude`/`Include`, size threshold, envelope & feature-removal controls), `DesktopOwner` body picking and live preview, `Edit Feature`, and Undo/Redo. Added Part Author `Create iPart` across the model (`IpartFactory`, `IpartMember`, `IpartColumn`, `IpartNamingOptions`, and `DocumentSnapshot::ipart_factory` active-member parameter/suppression overrides), schema-2 `partIpartFactory` YAML persistence, `Manage > Author > Create iPart` ribbon command, dockable `iPart Author` dialog (`Parameters`/`Properties`/`Suppression`/`Other` tabs, `>>`/`<<` transfer, inline member table editing, `Insert Row`/`Delete Row`, and `iPart Options` modal), Model Browser `Table` branch with `Edit Table` and member activation, and Undo/Redo. Added Part Author `Export Objects` across the model (`DocumentSnapshot::exported_objects`, `set_exported_objects`), schema-2 `exportObjects` YAML persistence, `Manage > Author > Export Objects` ribbon command with native artwork, dockable `Export Objects` dialog (`Include`/`Exclude` toggles for parameters, work geometry, sketches, and iMates), and Undo/Redo. Added Part Author `Extract iFeature` across `oblikovati-automation` (`.oif` YAML serialization/round-trip), `Manage > Author > Extract iFeature` ribbon command + `Ctrl+Shift+P` Command Search overlay, dockable `Extract iFeature` dialog (`Standard iFeature`/`Sheet Metal Punch iFeature` types, feature/parameter/position-geometry tables, `Save As` modal, and punch warning modal), `DesktopOwner` browser/viewport feature selection, and live Wayland BDD coverage. Added `Manage > Insert > Feature` (`Content Center Feature`) across `oblikovati-gui` and `oblikovati-head` (dockable `Place from Content Center` browser with category tree, family thumbnails, search/filter, and `OK`/`Cancel` workflow) with live Wayland BDD coverage. Added Part Author `Edit Factory Scope` (`IpartEditScope::{Factory, Member}` with YAML round-trip, `Manage > Author` scope dropdown with enabled `Edit Factory Scope`/`Edit Member Scope` and greyed-out `Edit Multiple`, transactional `GuiIpartAction::SetScope`, and live Wayland BDD coverage). Added Part Freeform `Sphere` across the model (Part program version 90 / Source version 80, `FreeformPrimitive::Sphere`), Martensite certified B-rep solid evaluation (`freeform_sphere_replay`), typed automation helpers, `Freeform > Create > Sphere` & `3D Model > Create Freeform > Sphere` ribbon commands, dockable `Sphere` dialog, UV/symmetry preview mesh, and live Wayland BDD coverage. Added Part Freeform `Cylinder` across the model (Part program version 92 / Source version 82, `FreeformPrimitive::Cylinder`, capped solid and open surface shell modes), Martensite certified B-rep solid/surface evaluation (`freeform_cylinder_replay`), typed automation helpers, `Freeform > Create > Cylinder` & `3D Model > Create Freeform > Cylinder` ribbon commands, dockable `Cylinder` dialog, live preview mesh, and live Wayland BDD coverage. Added Part Freeform `Torus` across the model (Part program version 93 / Source version 83, `FreeformPrimitive::Torus`), Martensite certified B-rep solid evaluation (`freeform_torus_replay`), typed automation helpers, `Freeform > Create > Torus` & `3D Model > Create Freeform > Torus` ribbon commands, dockable `Torus` dialog, Catmull-Clark preview mesh, and live Wayland BDD coverage. Added Part Freeform `Quadball` across the model (Part program version 94 / Source version 84, `FreeformPrimitive::Quadball`), Martensite certified B-rep solid evaluation (`freeform_quadball_replay`), typed automation helpers, `Freeform > Create > Quadball` & `3D Model > Create Freeform > Quadball` ribbon commands, dockable `Quadball` dialog, spherical preview mesh, and live Wayland BDD coverage. Added Part Freeform `Plane` across the model (Part program version 95 / Source version 85, `FreeformPrimitive::Plane`), Martensite certified B-rep planar surface shell evaluation (`freeform_plane_replay`, `Srf1`), typed automation helpers, `Freeform > Create > Plane` & `3D Model > Create Freeform > Plane` ribbon commands, dockable `Plane` dialog, planar preview mesh, and live Wayland BDD coverage. Added Part Freeform `Face` (`Freeform > Create > Face` & `3D Model > Create Freeform > Face`, dockable `Face` dialog with creation modes and side counts, and live Wayland BDD coverage). Added Part Freeform `Toggle Smooth` (`Freeform > Tools > Toggle Smooth` switching between smooth Catmull-Clark and faceted control-cage display, with unit and live Wayland BDD coverage). Added Part Freeform `Toggle Translucent` (`Freeform > Tools > Toggle Translucent` switching between opaque and translucent editing display with fine mesh lines, with unit and live Wayland BDD coverage). Added Part Author `Insert iFeature` across `oblikovati-automation` (`.oif` loading & parameter/placement resolution), `Manage > Insert > Insert iFeature` + Command Search, dockable `Insert iFeature` wizard (`Browse`/`Position`/`Size`/`Precise Pos.`), `DesktopOwner` face picking and preview, and live Wayland BDD coverage. Added Part Freeform `Select Through` and `Edit Form` dialog (`Freeform > Tools > Select Through` highlight toggle, `Freeform > Edit > Edit Form` dockable dialog, and live Wayland BDD coverage). Added Part Freeform `Add Distance` (`Freeform > Tools > Add Distance` dockable dialog, Entity/Plane picking, entity filters, 3D distance annotations persisting across Form reopen, and live Wayland BDD coverage). Added Part Freeform `Crease Edges` and `Uncrease Edges` (`Freeform > Modify > Crease Edges` dropdown, dockable `Crease`/`Uncrease` dialogs, single-edge and double-click loop selection, crease overlay rendering, and live Wayland BDD coverage). Added Part Surface `Sculpt` across the model (Part program version 73 / Source version 63, `SculptOperation`, `SculptSurfaceSide`, `SculptRecipe`/`SculptDefinition`, consumed-surface hiding, and finished Freeform body lineage), Martensite B-rep section-curve preview and solid fill/remove/new-solid evaluation (`BRepAlgoAPISection`/`BRepAlgoAPISplitter`/`BRepBuilderAPISewing`/`BRepBuilderAPIMakeSolid`, `sculpt_remove_sphere`), typed automation helpers, `3D Model > Surface > Sculpt` ribbon command, dockable `Sculpt` dialog, `DesktopOwner` picking and red intersection-curve preview, `Edit Feature`, and live Wayland BDD coverage (completing all 10/10 Part Surface features). Added Part Freeform `Thicken` across the model (Part program version 96 / Source version 86, `FreeformThickenSpec` & `FreeformThickenDirection`), Martensite certified thickened B-rep solid evaluation (`freeform_thicken_replay`), typed automation helpers, `Freeform > Modify > Thicken` ribbon command, dockable `Thicken` dialog (`Sharp`/`Soft`/`No Edge`, `Normal`/`Axis` with Origin axis picking and direction reversal), live thickened preview, and live Wayland BDD coverage. Added Part Freeform `Bridge` (`Freeform > Modify > Bridge`, dockable `Bridge` dialog with `Side1`/`Side2` face selection, `Faces`/`Twists` controls, live bridge preview, and live Wayland BDD coverage). Added Part Freeform `Convert` (`3D Model > Create Freeform > Convert`, dockable `Convert to Freeform` dialog with planar face picking, `Uniform`/`Curvature` Length & Width spacing, live subdivided preview, surface body creation on Finish, and live Wayland BDD coverage). Added Part Freeform `Merge Edges` (`Freeform > Modify > Merge Edges`, dockable `Merge Edge` dialog with `Edge Set 1`/`Edge Set 2` selection, `Mode` (`To Edge` / `To Mid`), `OK`/`Apply`/`Cancel`, and live Wayland BDD coverage). Added Part Freeform `Insert Edge` (`Freeform > Edit > Insert Edge`, dockable `Insert Edge` dialog with edge/loop picking, `Insertion Location` & `Insertion Side` (`Single`/`Both`), `Insertion Mode` (`Simple`/`Exact`), live edge preview, and live Wayland BDD coverage). Added Part Freeform `Symmetry` (`Freeform > Edit > Symmetry` dropdown with `Symmetry`/`Mirror`/`Clear Symmetry`, dockable `Symmetry` dialog with `Face 1`/`Face 2` picking, opposite-face validation and warning modal, and live Wayland BDD coverage). Added Part Freeform `Flatten` (`Freeform > Tools > Flatten`, dockable `Flatten` dialog with `Auto Fit`/`Select Plane`/`Parallel Plane` modes, multi-vertex picking and Origin plane picking, live flattened preview, and live Wayland BDD coverage). Added Part Freeform `Subdivide` (`Freeform > Edit > Subdivide`, dockable `Subdivide` dialog with face picking, `Width`/`Length` counts, `Simple`/`Exact` insertion mode, live subdivided cage preview, and live Wayland BDD coverage). Added Part Freeform `Match Edge` (`Freeform > Modify > Match Edge`, dockable `Match Edge` dialog with `T-Spline Edge`/`Target Edge` picking, `Position`/`Tangent`/`Curvature` continuity and `Tolerance` controls, live matched-edge preview, and live Wayland BDD coverage). Added Part Freeform `Weld Vertices` (`Freeform > Modify > Weld Vertices`, dockable `Weld Vertices` dialog with `Vertex to Vertex`/`Vertex to Midpoint`/`Weld to Tolerance` modes and `Tolerance` control, 3D control-cage vertex picking, live welded preview, and live Wayland BDD coverage). Added Part Freeform `Make Uniform` (`Freeform > Tools > Make Uniform`, dockable `Make Uniform` dialog with active `Bodies` selector, ray-box body picking and teal highlight, knot-based control-mesh uniformization, and live Wayland BDD coverage). Added Part Freeform `Align Form` (`Freeform > Edit > Align Form`, dockable `Align Form` dialog with `Vertex`/`Symmetry Plane` modes, `Geometry`/`Target Plane` picking, `Flip` toggle, live repositioned preview, and live Wayland BDD coverage). Completed Part Freeform `Edit Form` (`Freeform > Edit > Edit Form` entity filter prompts, live face picking with 3D manipulator in `All`/`Translation`/`Rotation`/`Scale` modes and `World`/`View`/`Local` spaces, expandable `Soft Modification` controls with `Circular`/`Rectangle`/`Grow` types and falloff/gradient, and live Wayland BDD coverage). Added Part Freeform `Mirror` (`Freeform > Edit > Symmetry > Mirror`, dockable `Freeform Mirror` dialog with `Body`/`Mirror Plane` picking, `Weld` checkbox and `Weld Tolerance` gating, live reflected preview, and live Wayland BDD coverage — completing all Part Freeform features). Added Part Author `iFeature Boss Round` (`Insert iFeature` Boss Round catalog entry, parametric round-boss preview and cylindrical boss creation on planar faces, and live Wayland BDD coverage). Added Part Explore `Shape Generator` across `oblikovati-model` (voxel topology-optimization solver with mass target, preserve regions, symmetry planes, and boundary conditions), schema-2 YAML persistence, contextual `Analysis` ribbon tab, dockable settings/constraints/loads/mesh/generate/promote/report panels, viewport glyphs & mass HUD, Model Browser study tree, and 30/30 live Wayland BDD scenarios. Added live Wayland BDD coverage for Part `Viewport Feature Interaction` (Fillet v2 viewport edge picking, preview highlight, radius edits, and OK confirmation across 7/7 scenarios). Added live Wayland BDD coverage for Part `Viewport Feature Picking` (Chamfer v2 `PreviewKind::BlendInput` edge outline visibility, Bend Part/Boundary Patch picking, mini-toolbar, marking/context menus, and Fillet launch/cancel across 8/8 scenarios). Added Part `Profile Selection` across `oblikovati-martensite` (`BRepAlgoAPIBuilderAlgo` intersecting planar region decomposition and interior-region vs closed-loop perimeter picking), `oblikovati-gui` (`+` add cue badge, Ctrl/Shift region toggle, loop status prompts), `oblikovati-head` (translucent green hover prehighlight and loop outline feedback), and 10/10 live Wayland BDD scenarios. Completed Part `Feature Properties` shell compliance across Extrude, Revolve, Sweep, Fillet, Thread, and Circular Pattern (280px default width, `Advanced Properties` section, inline preset naming & `Rename Current`, `Revolution1 › Sketch1` breadcrumb, pinned 44px footer with `Apply & Create New (+)`, red invalid-field border, and 70/70 live Wayland BDD scenarios). Added Application `Material Editor` across `oblikovati-model` (`MaterialType` 14 classifications and `MaterialMetadata`), `oblikovati-persistence` (`model.materials.materialMetadata` YAML round-trip), `oblikovati-gui` (dockable `Material Editor` with `Identity`, `Appearance`, and `Physical` tabs, `OK`/`Cancel`/`Apply`, `Save Edits` modal, and inline `Edit` row button in Material Browser), `oblikovati-head` (`edit_document_material`), and 8/8 live Wayland BDD scenarios. Added Part `Sweep Helical Spring` across `oblikovati-model` (parametric helical 3D sketch curves and normal-to-curve-at-point work planes), `oblikovati-martensite` (spatial 3D pipe-shell sweep evaluation with `ModelRelative` tolerance and AABB ray-slab pre-check), `oblikovati-gui` (`Helical Curve` dialog and 3D Sketch helical curve workflow), `oblikovati-head` (cached `part_mark_eligibility` per document generation), and 2/2 live Wayland BDD scenarios — completing all 87/87 canonical `solid-model` BDD features. Added Application `View Visibility` across `oblikovati-gui` (`View > Visibility` panel with Object Visibility, Center of Gravity RGB triad & update modal, Analysis/Zebra Analysis modal & `Inspect > Analysis` tab, Mate Glyphs, Slice Graphics, and Model Browser `Analysis` folder), `oblikovati-head` (CoG staleness tracking and adaptive black-and-white zebra stripe subdivision), and 4/4 live Wayland BDD scenarios. Added Drawing `Base View` across `oblikovati-model` & `oblikovati-drawing` (projection, shaded rendering, view editing), `oblikovati-gui` (Base View dialog tabs/modals, sheet interaction, browser drawing tree), `oblikovati-head` (`OBK_BDD_AREA=drawing` harness and owner projection), and 11/11 live Wayland BDD scenarios. Added Application `Section View` across `oblikovati-model` (`PartDesignViewSection` & `ApplicationPrompt::ExistingSectionView`), `oblikovati-viewport` (Half/Quarter/Three Quarter geometric mesh clipping and planar cut-surface cap triangulation), `oblikovati-gui` (`View > Visibility > Section View` dropdown, existing-section modal, compact viewport editing toolbar, and angular manipulator ring), `oblikovati-head` (plane/face/origin picking and save/reopen persistence), and 17/17 live Wayland BDD scenarios — completing all 36/36 canonical `application` BDD features. Completed 2D Sketch `Arc Center Point` (collinear cursor preview preservation after locked-radius start click, exact-pixel sketch origin snapping, and 10/10 canonical live Wayland BDD scenarios). Added Drawing `Auxiliary View` across `oblikovati-model`, `oblikovati-martensite`, `oblikovati-drawing`, `oblikovati-gui` (`Place Views > Create > Auxiliary`, dockable `Auxiliary View` dialog, alignment guide preview, `Scale from Base` / `Style from Base`, multi-model drawing sheets), `oblikovati-head`, and 7/7 live Wayland BDD scenarios. Added Assembly `Bill of Materials` across `oblikovati-model` (`assembly_bom` Model Data/Structured/Parts Only views, quantity rollup, First Level/All Levels numbering, Numeric/Alpha renumbering, 3-key sort, custom property columns, export formatters), `oblikovati-gui` (`Assemble > Manage > Bill of Materials` dockable table, formula bar, context menus, and export/renumber/sort modals), `oblikovati-head` (`OBK_BDD_AREA=assembly` harness and occurrence/iProperties projection), and 15/15 live Wayland BDD scenarios. Added Assembly `Mirror Components` across `oblikovati-model` (`assembly_mirror` origin-plane reflection transforms, occurrence numbering, and file-name rule validation), `oblikovati-gui` (`Assemble > Pattern > Mirror` dockable Status & File Names stages, Mirror/Reuse/Exclude hierarchy, origin-plane shortcuts, and Create New Assembly), `oblikovati-head` (browser/viewport origin-plane highlighting and mirrored `.opd` commit), and 8/8 live Wayland BDD scenarios. Completed 2D Sketch `Arc Three Point` (radial dimension leader lines, sketch dimension single-click selection & highlight, `Select Other` dimension candidates, contextual sketch marking menus, `ThreePointArc` collinear radius fallback, and 23/23 live Wayland BDD scenarios). Added 2D Sketch `Tangent Arc` across `oblikovati-model` & `oblikovati-session` (line/arc endpoint tangent arc authoring, pinned coincident circular tangency, free-endpoint sweep preservation on radial edits), `oblikovati-gui` & `oblikovati-head` (Arc flyout entry, interactive placement, dynamic HUD preview, tangent constraint glyphs), and 9/9 live Wayland BDD scenarios. Added Drawing `Detail View` across `oblikovati-model` (`DrawingDetailSpec`, `DetailFenceShape`, `DetailCutoutShape`, `DRAWING_VIEW_DETAIL`, `DETAIL` label formatting, duplicate-identifier tolerance via stable view keys), `oblikovati-drawing` (magnified shifted detail projection and circular/rectangular line & shaded clipping), `oblikovati-gui` (`Place Views > Create > Detail`, dockable `Detail View` & `Detail View Properties` dialogs, parent fence callouts, off-sheet label clamping, Format Text Source/Precision selectors), `oblikovati-head`, and 10/10 live Wayland BDD scenarios. (#3917, #3918, #4045, #4046, #4093, #4106) Added Assembly `Component Copy` across `oblikovati-model` (`assembly_copy` Copy/Reuse/Exclude status tree, naming prefix/suffix/increment, relationship/grounding/visibility/representation options), `oblikovati-gui` (`Assemble > Pattern > Copy` dockable wizard with two-page File Names/Save Locations workflow and status-toggle cycling), `oblikovati-head`, and 14/14 live Wayland BDD scenarios. Added Drawing `Projected View` across `oblikovati-model` (`ProjectedDirection::Diagonal`, `alignment_broken`/`alignment_callout`, `VIEW A-A` label formatting, `set_projected_view_alignment`), `oblikovati-gui` (`Place Views > Projected View`, `Modify > Align` dropdown, `ProjectedViewTool` multi-location preview & `Create`/`Cancel` marking menu, dashed staged overlays, and projected Display Options), `oblikovati-head` (`owner_drawing_projected.rs`), and 11/11 live Wayland BDD scenarios. Added 2D Sketch `Circle Tangent` across `oblikovati-model` (`tangent_circle.rs` 3-line signed-distance solver and atomic 3-constraint creation), `oblikovati-session`, `oblikovati-gui` (`GuiSketchTool::TangentCircle` in Circle dropdown flyout and diameter dimension validation), `oblikovati-head` (target-gated `placement/tangent_circle.rs`, `owner_tangent_circle.rs`, line-only hover highlight, circle diameter default, and two-stage Escape), and 10/10 live Wayland BDD scenarios. Added 3D Sketch `Line` across `oblikovati-model` (`SpatialSketchCoincident`, `SpatialSketchLengthAnnotation`), `oblikovati-gui` (contextual `3D Sketch` ribbon tab, dynamic length HUD, coincident-endpoint error modal, overlapping candidate list, and 3D sketch context menu), `oblikovati-head` (triad/plane-guide cycling via `Shift+Space`, `Ctrl+R` Ortho Mode, cross-sketch snapping, T-junction coincident inference, and `OBK_BDD_AREA=sketch3d`), and 26/26 live Wayland BDD scenarios. Added Assembly `Component Pattern` across `oblikovati-model` (`assembly_pattern.rs` rectangular/circular transforms, Incremental/Fitted angles, rotational/fixed orientation), `oblikovati-gui` (`Assemble > Pattern` dockable `Pattern Component`/`Edit Component Pattern` dialog, browser pattern/element tree with `Suppress`/`Independent` context actions, and circular direction arrow overlay), `oblikovati-head` (`owner_assembly_pattern.rs`), and 9/9 live Wayland BDD scenarios. Added `@priority` 2D Sketch `Trim` across `oblikovati-model` (`Sketch2D::apply_trim_edit` for line/circle/arc trimming and orphan-point pruning), `oblikovati-martensite` (`plan_sketch_trim` finite-segment intersections), `oblikovati-session`, `oblikovati-gui` (`Modify > Trim` ribbon command and active Trim context menu), `oblikovati-head` (`owner_sketch_trim.rs`), and 8/8 live Wayland BDD scenarios. Added `@priority` 2D Sketch `Horizontal` across `oblikovati-model` (`ApplicationPrompt::DuplicateSketchConstraint`, `-` keymap shortcut), `oblikovati-gui` (`Create Constraint` conflict/duplicate modal with `Prompts` frequency controls, active H/V cursor badge, ellipse major-axis hover preview, glyph right-click `Delete`), `oblikovati-head` (`owner_sketch_geometric_checks.rs`, point-pair/ellipse/spline-handle alignment, glyph selection/deletion), and 15/15 live Wayland BDD scenarios. Added `@priority` 2D Sketch `Construction` across `oblikovati-model` (`PlanarConstraint::FixCircle` 3-DOF circle fixing), `oblikovati-automation`, `oblikovati-gui` (checked `Construction` & `Remove Fix Constraints` context/marking menus, in-sketch `Exit environment` save guard, Extrude construction-only profile guard), `oblikovati-head` (Fix/FixCircle/Ellipse relation marks and Measure selection pre-seeding), and 16/16 live Wayland BDD scenarios. Added `@priority` 2D Sketch `Dimension Linear` across `oblikovati-gui` (`Aligned`/`Horizontal`/`Vertical` General Dimension right-click orientation popup, `Create Linear Dimension` duplicate modal, `Delete` in Dimension marking menu), `oblikovati-head` (orientation overrides, point-to-line & parallel line-to-line `DIM_CONSTRAINT_OFFSET` rendering, `Point`/`Middle Point` pick cues, staged Escape, and auto-selecting right-clicked dimensions), and 24/24 live Wayland BDD scenarios. Added `@priority` 2D Sketch `Spline Interpolation` across `oblikovati-model` (spline `tension`, `SketchSplineHandleMode::{Standard,Curvature,Flat}`, fit-point insertion, closure/fit-method/CV conversion), `oblikovati-martensite` (closed-spline deduplication, flat-handle tangent scaling, endpoint-preserving tension pole pulling), `oblikovati-session`/`oblikovati-viewport` (`SketchPickTarget::SplineHandle` rendering & highlighting), `oblikovati-gui`/`oblikovati-head` (`GuiSketchTool::SplineInterpolation` multi-point placement, `Create Spline` modal, curve/point/handle context menus & `Spline Tension` dialog), and 62/62 live Wayland BDD scenarios. Added `@priority` 2D Sketch `Vertical` across `oblikovati-gui` (`GuiConstraintDialogKind::OverConstrained` modal), `oblikovati-head` (orthogonal `Horizontal`/`Vertical` conflict detection on lines & ellipse axes, F8/F9 transient glyph clearing for Undo ordering, non-interactive `Proj` origin mark), and 14/14 live Wayland BDD scenarios. Added `@priority` 2D Sketch `Tangent` across `oblikovati-model` (analytic line-ellipse support-function tangency `PlanarEquation::LineEllipseTangent`, nullspace-projected circle radius preservation), `oblikovati-automation`, `oblikovati-gui` (expanded Measure panel height), `oblikovati-head` (ellipse tangent picking, duplicate/fixed conflict checks with retained blue selection highlight, `PlanarConstraint::Ground` lock glyph, external/internal circle-circle and line-ellipse `T` glyphs, conic-pair Center distance readout), and 10/10 live Wayland BDD scenarios. Added `@priority` 2D Sketch `Dimension Radius` across `oblikovati-model` (zero-radius collapsed arc compilation and signed arc radius expressions), `oblikovati-gui` (circular `Dimension Type` submenu, `Create Radial Dimension` duplicate modal, `Driven Dimension` marking menu toggle), `oblikovati-head` (`curve_kind_override`, `circular_type_menu`, radial leader preview, `Driven Dimension` history toggle, single-Escape Ready return), and 21/21 live Wayland BDD scenarios. Added `@priority` 2D Sketch `Dimension Diameter` across `oblikovati-model` (`auto_scale_on_initial_dimension` option and uniform ungrounded sketch scaling, zero-diameter arc collapse), `oblikovati-session`, `oblikovati-gui` (`Create Diameter Dimension` duplicate modal, Application Options Sketch auto-scale toggle, `Edit Dimension` focus/offset polish), `oblikovati-head` (through-center `diameter_line` preview/annotations, center-point circle vertex snapping), and 18/18 live Wayland BDD scenarios. Added `@priority` 2D Sketch `Parallel` across `oblikovati-model`/`oblikovati-session` (second-line endpoint preference during free-line Parallel solve), `oblikovati-head` (line & ellipse-axis Parallel picking, duplicate/both-fixed conflict detection in `owner_sketch_geometric_conflicts.rs`, paired `//` marks for `Lines(Parallel)` and `AxisRelation`), and 8/8 live Wayland BDD scenarios. Added `@priority` 2D Sketch `Concentric` across `oblikovati-model`/`oblikovati-automation` (`centered_curve_center` circle/arc/ellipse support), `oblikovati-gui` (`OverConstrained` Prompts/Cancel controls and constraint-ID glyph deduplication), `oblikovati-head` (second-curve center anchor, duplicate & driving center-distance conflict checks, paired `Con` marks), and 8/8 live Wayland BDD scenarios. Added `@priority` 2D Sketch `Perpendicular` across `oblikovati-head` (line & ellipse-axis Perpendicular picking via unified `axis_relation_requests`, duplicate/fixed/over-constrained `Parallel`/`Collinear` conflict checks, paired `Perp` marks for `Lines(Perpendicular)` and `AxisRelation`), and 8/8 live Wayland BDD scenarios. Added `@priority` 2D Sketch `Collinear` across `oblikovati-model` (`ApplicationPrompt::OverConstrainedSketch` and second-line endpoint preference for `LineRelation::Collinear`), `oblikovati-gui` (prompt frequency controls for `OverConstrained`), `oblikovati-head` (line & ellipse-axis Collinear picking, duplicate/fixed/aligned-ellipse conflict checks, paired `Col` marks for `Lines(Collinear)` and `AxisCollinear`), and 8/8 live Wayland BDD scenarios. Added `@priority` 2D Sketch `Equal` across `oblikovati-model` (`solve_preserving_equal_radius` for free circle pairs and in-place arc radial enlargement), `oblikovati-head` (first/second Equal prompts, duplicate/both-fixed conflict checks, paired `=` marks for `EqualLength` and `EqualRadius`, over-constrained `Driven Dimension` modal during placement), and 12/12 live Wayland BDD scenarios. Completed 2D Sketch `Fix` across `oblikovati-model` (`ApplicationPrompt::RemoveSketchConstraintsOnMove`), `oblikovati-session` (undoable constraint-removal translation), `oblikovati-gui` (Move `Remove Constraints` modal and Fix conflict feedback), `oblikovati-head` (Fix conflict detection, lock glyph visibility, and move-time constraint suppression), and 10/10 live Wayland BDD scenarios. Completed 2D Sketch `Symmetric` across `oblikovati-model` (`PlanarConstraint::Symmetric` and `symmetric_residual.rs`), `oblikovati-automation`, `oblikovati-gui` (`GuiSketchConstraint::Symmetric`, native `symmetric.svg` icon, and active constraint right-click menu `constraint_menu.rs`), `oblikovati-head` (3-pick Symmetric workflow, early point-pair duplicate feedback, and 3 coordinated `Sym` glyphs), and 12/12 live Wayland BDD scenarios. Completed 2D Sketch `Dimension Driven` across `oblikovati-model` (`driving_dimension_would_overconstrain`), `oblikovati-session`, `oblikovati-gui` (`Change Style of Multiple Sketch Objects` error modal, `Shift+F10` Selection Priority `Sketch Priority`/`Annotation Priority`, and gray read-only `Driven Dimension` input), `oblikovati-head` (over-constrained driven conversion and style toggling), and 14/14 live Wayland BDD scenarios. Completed 2D Sketch `Line Midpoint` (vertex snap for midpoint-line and ellipse placement, 6/6 live Wayland BDD), `Coincident` (fixed-pair conflict feedback, `PointOnLine` `C` marks and deletion label, infinite-line point-to-line Measure minimum, curve-owned point Delete gating, 9/9 live Wayland BDD), `Ellipse` (selected constraint glyph empty-space context menu, Wayland curvature input, 27/27 live Wayland BDD), and `New Sketch` (`SketchCircularPattern` recipe v24, `sketch.addPattern` `circular`, `Circular Pattern{N}` browser rows, 10/10 live Wayland BDD).
- Added native API execution for Home, Zoom All, Look At, and sketch commands shared with the marking menu. (#255)
- Added single and batch assembly placement by definition to the desktop API. A batch places copies of one component as one undoable edit. Added API commands to transform, ground, release, remove, and replace existing occurrences. (#728)
- Added separate document and library regions to the Material and Appearance Browsers, with search, category browsing, and independent display options. Added context-menu assignment of library materials to a selected part and displayed its inherited appearance in the ribbon. Added shaded appearance thumbnails, independent list and thumbnail views, search, and context-menu assignment of appearances. Added document-owned Generic appearances with a live editor preview, palette, Apply, and a Save Edits prompt. Added editable appearance descriptions and keywords that persist with the Part. Added independent Reflectivity disclosure and enable controls with editable Direct and Oblique values and a live preview. Added Generic Transparency with live transmission, translucency, and refraction previews and a saved custom index. Added independent Cutouts, Self Illumination, Bump, and Tint controls to the Generic editor. Added the Generic Image menu and a separate Checker texture editor with live previews and Part persistence. Added Sphere and Cube preview scenes and four lighting presets to the Appearance Editor. Added document-owned Ceramic appearances with editable type, finish, color, Wavy Finish Bumps, and Tint. Added PNG, JPEG, and BMP import for custom Ceramic Finish Bumps and Relief Pattern. Added Duplicate and Duplicate as Generic for applied document appearances. Added Concrete appearances with editable sealant, finish, weathering, and Tint. Added Metal appearances with alloy presets, finishes, relief, cutouts, and Tint. (#3563)
- Added the View ribbon Object Visibility checklist with independent category switches and the All Workfeatures control. Connected origin, user work plane, 2D sketch, and sketch dimension overlays to the checklist. (#3897)
- Enabled Open File Location for a saved Model Browser document, opening its containing folder in the system file manager. (#4116)
- Enabled Make New Folder in the project wizard and selected the created folder for workspace confirmation. Finish saved the new project with the chosen reference libraries. Enabled Browse to load a project, Apply to activate it and refresh the template chooser, and Save to commit edited project settings. (#3895)
- Added Home and End navigation to the staged Ribbon Customization list. Advanced the available command selection after a single transfer and kept Space on Add after a mouse edit to Large or Text. (#3856)
- Added named native templates from the active project's root, Metric, and English folders to the desktop chooser. The chooser shows Part materials, previews drawing sheets, and restores the selected template after restart. Populated drawing layouts accept a Part, warn when its previous evaluated geometry is used, and show its authored parts list. (#3899)
- Added Flipped, Symmetric, and Asymmetric directions and To Face and From–To extents for new solid extrusions in the desktop and typed API. Added typed API Cut and Join for a single current solid with persistent body identity, including associative Through All Cut and stable names for split topology. Added typed rectangular patterns, circular patterns, and feature mirrors of Join and Cut extrusions. Enabled typed extrusion from sketches on work planes offset from named faces. Enabled typed sketch rectangle creation and profile queries with analytic area and hole counts for extrusion selection. Added typed offsets for sketch lines, circles, arcs, connected line chains, and closed profile boundaries. Added desktop Icons and Dropdown direction selectors and a Distance A editor menu. Enabled tolerance inspection for literal extrusion distances and used document units for their display. Added signed Taper A for single-sided Extrude edits and typed creation, with preserved topology identities and Undo and Redo. Added desktop Extrude Join with a replacement preview and single-body Undo. Added Body Name for New Solid extrusions and grouped the name with creation in Undo and Redo. Added desktop Extrude Cut with a default inward direction and a shaded opening. Added desktop and typed API Extrude Intersect to retain the common region with one saved body target. Added analytic cylinder diameter and radius to the desktop Measure readout. Added desktop Through All termination for a single-body Cut. Enabled double-click editing of saved Extrude features and displayed their sketch plane, body name, and read-only Match Shape. Added a viewport Distance A manipulator for numerical new solid Extrude previews. Enabled Extrude distances driven by formulas that reference part parameters. Added icon and dropdown styles for the Extrude Boolean selector. Enabled Distance A Measure to reference visible sketch dimensions. Enabled work-plane references from the Model browser and fixed-distance extrusion from a selected parallel plane. Added an Advanced Settings option to prevent automatic Extrude direction changes when choosing a Boolean operation. Cleared preview errors after a corrected Extrude succeeds. Added Hide Presets and named numeric presets for the desktop session. Moved preview visibility to the Extrude breadcrumb and preserved draft inputs while toggling it. Kept the extrusion settings after Apply and Create New and requested fresh geometry. Added Keep sketches visible on (+) so the next extrusion can pick another profile in the applied sketch. Added Single ENTER to finish command to Extrude Advanced Settings. Linked the source sketch in the Extrude edit breadcrumb and highlighted its active sketch context. Enabled Extrude to wait for Finish Sketch when started with an existing sketch open for editing. Added a Through All Cut control beside Distance A for parts with one solid. Added Clear to Extrude Profiles so the current region can be replaced from the viewport. Added certified batch extrusion to the Martensite adapter for distinct regions in one sketch. (#3893) Added viewport selection, preview, and one-step creation of multiple New Solid Extrude profiles from the same sketch. Clearing Profiles removes all draft picks and permits a fresh selection. (#3870)
- Expanded the desktop parameter tolerance editor with tolerance formats, precision, evaluated size, and ISO fit classes. (#3893)
- Added analytic solid-edge lengths to the Part Measure panel. (#3967)
- Added Zoom, Zoom All, Zoom Selected, and Zoom Window to ribbon customization. (#3856)
- Added Show Panels instructions, F1 help, and visibility toggles for Primitives, Simulation, and 3D Print on the 3D Model ribbon. Added the ten Part Manage panels and connected Update and iProperties to their existing actions. Added an Explore panel with Measure to the 3D Model ribbon and completed the side-docked 3D Model panel list and default check states. (#3856)
- Added the Standard overview and Units tab to Document Settings. Added the Exit 2D Sketch Tab category and source paging. Transfers after Ctrl+A put the focused command first. Up and Down select staged rows without reordering them. (#3856)
- Added a Tools Options expansion with a ribbon layout reset confirmation. Kept Shell and the solid visible when opening Customize. Applying an empty User Commands group now removes it immediately in ordinary ribbon editing. During Shell, the empty group stays visible until Customize closes. (#3856)
- Added a Highlight New drop-down that can open over Tools Options additional commands and close independently. (#3856)
- Added Assembly Design customization for the Assemble ribbon. Listed unavailable targets and kept a clean draft open when Escape dismissed its target selector. (#3856)
- Added a curvature comb and live density and scale settings for sketch ellipses. (#3995)
- Added a saved, opt-in set of default multi-character command aliases to Keyboard customization. Reset its search and filters when reopening Customize and copied the full shortcut table in display order. (#3856)
- Added Italic to the Sketch Text editor and kept Bold when applying it. (#3907)
- Included applied ribbon, Quick Access, keyboard, marking menu, and mini-toolbar state in Customize exports. (#3856)
- Opened the editor for existing Sketch Text on a double-click of the glyph. (#3907)
- Listed 2-D Drawing, 3D PDF, 3D PDF Export, and Z Parallel as unavailable commands that can be arranged in custom ribbon panels. (#3856)
- Added Bold preview and editing for a full Sketch Text selection. (#3907)
- Added stacked fractions to Format Text and preserved them in native sketches and named presets. (#3907)
- Added five line-spacing modes to Format Text and retained the selected spacing in native sketch files. (#3907)
- Added typed Sketch Text creation, editing, and queries for automation. (#3907)
- Added paragraph bullets, numbering, and diameter-symbol insertion to Format Text. (#3907)
- Preserved valid character-format ranges in native sketch files and sketch history. (#3907)
- Added a saved Mini-Toolbar visibility option to the View ribbon. (#3897)
- Add an exact best-fit certificate for explicit affine equations; sketch drag integration remains open. (#4171)
- Draw midpoint lines with pointer or typed length and angle, including explicit point selection. (#4178)
- Choose and select one relation when sketch constraint glyphs overlap. (#4169)
- Added individual sketch constraint glyph hiding and Show All through the viewport and typed API. (#4166)
- Enabled the Rust desktop application on Windows through a native Win32 window and Martensite Vulkan rendering.
- Enabled isolated Lua scripting on Windows in the desktop and CLI.
- Added analytic face properties from the selected-face context menu. (#4053)

- Show the type and highlight of a sketch entity under the pointer in Ready. (#4043)

- Show the picked sketch entity type and sketch name near the pointer. (#4042)

- Added Move and Measure pointer feedback for sketch curves, points, and midpoints. (#4034)

- Added transient candidate feedback for sketch constraint and dimension tools. (#4034)

- Added an experimental offline sandbox build probe for native BDD investigations. (#3978)

- Added an experimental committed-source exporter for native BDD build investigations. (#3978)

- Added a native scenario receipt command that checks its artifacts before publication. (#3865)

- Added a diagnostic mode to report native BDD step gaps after failures. (#3863)

- Added browser rows and an editor for saved rectangular sketch patterns.

- Added a rectangular sketch-pattern dialog with live preview and cancel.

- Added rectangular sketch-pattern creation through the typed API.

- Added previewable and undoable rectangular pattern edits that retain existing member identities.

- Added saved rectangular sketch-pattern records with preview and undoable creation.

- Added parameter-driven spacing for linked sketch copies and recompute.

- Linked translated sketch copies to their seed points and circle radii through solve and history.

- Added saved structural point links for associative sketch-pattern solving.

- Added rectangular sketch-pattern layouts with fitted spans and suppressed instances.

- Added atomic sketch-copy batches and previews as a foundation for patterns.

- Added rotated sketch-copy previews and undoable copy operations.

- Kept Finish Sketch available on document ribbon tabs while a sketch is being edited.

- Added context menus for unavailable commands in expanded ribbon panels.

- Added the optional Parameters panel to the Sketch ribbon.

- Added document unit labels to Precise Input coordinates.

- Added Copy mode to sketch Move, with preview and undo/redo.

- Added precise coordinates and triad controls to sketch Move.

- Added multi-entity selection and single-selection optimization to sketch Move.

- Added single-entity sketch Move with a solved preview, canvas points, and undo/redo.

- Added undoable geometric relation removal from sketch curve context menus.

- Added repeat of sketch constraints to the sketch context menu. (#3856)

- Added selection-aware Delete to the sketch context menu. (#3856)

- Added marking-menu command search and assignment to radial slots or overflow. (#3856)

- Added saved sketch marking-menu layouts and slot customization. (#3856)

- Added sketch-ready aliases for Undo, Redo, Save, Home, and Previous View. (#3856)

- Added saved keyboard shortcuts and sketch command aliases to the Customize dialog. (#3856)

- Added ribbon location information for the sketch visibility command. (#3856)

- Added the View Tab command category to ribbon customization. (#3856)

- Added keyboard switching between ribbon customization targets. (#3856)

- Added keyboard navigation and Escape handling to the ribbon command-category list. (#3856)

- Added the Macros category to ribbon customization for sessions with no macros. (#3856)

- Added keyboard navigation and scrolling for available ribbon commands. Page Up and Page Down select the visible edge before advancing to the next page. (#3856)

- Added name sorting to the available ribbon commands while preserving selection. (#3856)

- Added expanded-panel placement for custom ribbon commands. (#3856)

- Saved applied part ribbon customization in user preferences across restarts. (#3856)

- Added XML export for applied part ribbon customization and staged XML import. (#3856)

- Added Ctrl+A selection and a title-bar close control to ribbon customization. (#3856)

- Added keyboard selection and transfer of multiple ribbon commands. Secondary-click selection gives its list keyboard focus. Selected the next surviving staged row after removing a range. (#3856)

- Added sketch tools and constraints to the ribbon customization command list. (#3856)

- Added double-click transfer of ribbon user commands. (#3856)

- Added session-local customization of part ribbon user commands. (#3856)

- Added typed API placement of existing sketch block definitions with checked
  position, rotation, scale, and undo/redo. (#3856)

- Added viewport display for placed sketch block definitions, including their
  rotation, scale, and instance selection color. (#3856)

- Added saved sketch block instance identities and placements, with typed
  instance listing and protection against deleting a definition in use. (#3856)

- Added saved local geometry for sketch block definitions, including captured
  shared points and curve roles. (#3856)

- Added typed API operations to create, list, and delete empty sketch block
  definitions, with undo and save/reopen support. (#3856)

- Added the Sketch Create expansion with access to Precise Input while a sketch
  command accepts points. (#3856)

- Added the Sketch tab for part documents and its Constrain expansion. (#3856)

- Added immediate placement and value editing for sketch dimensions. Cancel keeps
  the measured dimension, and Undo treats placement and value edits as separate
  steps. (#3855)

- Added Left and Right navigation for feature branches in the model browser. (#3856)

- Added Up and Down navigation for visible rows in the model browser’s Features branch. (#3856)

- Added a Zoom Selected toolbar for selected model faces. (#3856)
- Added arrow-key view rotation while ribbon key tips are visible. (#3856)

- Added keyboard access to compact and side-docked ribbon groups for part documents. (#3856)

### Changed

- Made the automatic X11 UI size more compact on high-DPI displays and added an Automatic text-size choice. Added a native Wayland desktop host with X11 fallback on Linux. (#3850)
- Reduced desktop GUI render preparation costs and raised the ViewCube animation cadence. Linux release builds made Vulkan validation opt-in and added an X11 VSync override. (#3630)
- Updated the geometry kernel and Vulkan renderer to Martensite v0.14.2 (#3563) and v0.15.0. The latter includes the independent ellipse-picking correction. (#4184)
- Updated the host and generated script help to Oblikovati.API v0.166.0 and v0.167.0. (#3965)
- Adopted the new desktop visual identity across Dark, Light, and High Contrast themes, including studio viewport palettes, bundled fonts, vector navigation and ribbon icons, and the Extrude panel. Added active asset dock indicators and swatches, increased ViewCube contrast, and applied neutral drawing paper. Added document tab artwork, descender clearance, a centered Documents control, and live viewport status readouts. Updated Home wordmarks, ribbon captions, density controls, and command artwork. Home opens at full width with its document docks suspended. Standardized Normal ribbon command sizes and aligned the Material and Appearance selectors. Added and recolored command glyphs in Sketch, Tools, View, and the Modify flyout. Extrude now fits its contents, toggles preview, and offers Apply & Create New. Updated Model Browser rows, moved options and search into its dock title, and embedded the clear control in the outlined search field. Added compact DOF badges, a stronger dashed rollback rule, Studio selection colors, and dimension units and extension lines. (#4063)
- Reused part checkpoints during Undo and Redo when a clean feature prefix remains. (#4079)
- Reused part checkpoints when deleting bodies through the typed API. (#4079)
- Reused part checkpoints when renaming features through the typed API. (#4079)
- Reused part checkpoints when the typed suppression command reports feature health. (#4079)
- Reused current part checkpoints when applying Feature Properties. (#4079)
- Avoided replaying a part when inspecting an independent sketch. (#4079)

- Reused current part results for the sketch dimension count. (#4079)

- Listed Rule Log and Rule Automation as disabled in the View menu. (#4185)

- Enabled existing sketch placement tools from the Part ribbon when the part has one planar sketch. (#3956)

- Used native ImGui dock tabs for workspace, material, and appearance panels and added tab bar controls for panel visibility and Model Browser filtering. Restored each document's selected tab in the Model Browser dock, including after leaving Home. (#4133)

Fillet and Chamfer validation reuse a current matching part prefix before commit. (#4079)

Stored prism diagnostics now use document-scoped complete replay. (#4079)

Model tree reads reuse current part results and refresh them after edits. (#4079)

- Preserved explicitly selected sketch points during placement previews and commits. (#4179)

- Reduced repeated constraint analysis during sketch dimension placement. (#4179)

- Kept Point placement at the cursor when sketch inference or auto-apply was disabled. (#4177)

- Kept inferred line directions temporary when constraint persistence is off. (#4160)

- Kept inferred placement snaps without saving their constraints when persistence is off. (#4160)

- Reduced sketch solving time and memory when many coordinates have no constraints. (#4165)

- Removed the partial certified-prism whole-part evaluator. (#4079)

- Removed whole-part replay from the partial named-prism evaluators. (#4079)

- Required part evaluators to explicitly resolve or decline named planar faces. (#4079)

- Made Fillet and Chamfer dispatch explicit in the part evaluator. (#4079)

- Reused current source part results when saving drawing view snapshots. (#4079)

- Reused current part results for drawing view previews and display when their modelling policy matches. (#4079)

- Reused the current source part result when creating a drawing base view. Enabled typed API listing, rotation, caption editing, and deletion of base views, sheet lifecycle, title-block fields and corner, sheet revision, zoned borders, reusable sheet formats, ISO/ANSI drafting styles, drawing notes with optional leaders, custom tables, revision annotations, datum feature symbols, surface texture symbols, feature control frames, and view-linked centre lines. (#4079)

- Reused current part results when typed Fillet and Chamfer commands resolve selected edges. (#4079)

- Retained current part replay results per open document in the desktop. (#4079)

- Reused unchanged sketch replay results during part updates to avoid a second full replay. (#4079)

- Separated selected-face context commands from the radial marking menu. (#4055)

- Enabled analytic area measurement from a selected face context menu. (#4052)

- Enabled Chamfer from the default Part marking menu. (#4046)

- Kept selected input edges visible during a Fillet preview. (#4045)

- Allowed the Fillet tool to start before an edge is selected. (#4045)

- Enabled Fillet radius editing from the model browser with preview and cancel. (#4045)

- Enabled certified Fillet radius edits through the feature API, including named parameters and undo/redo. (#4045)

- Reduced repeated projection of constraint glyphs in an active sketch. (#4035)

- Enabled named-edge Fillet preview and creation in the Part viewport, with undo, redo, and save/reopen support. (#4045)

- Refresh camera depth when an edited model would be clipped. (#4044)

- Preserve body-relative face orientation in prism presentation. Added typed viewport controls for inspecting triangle winding and coloring indexed faces or triangles. (#4044)

- Reduced repeated sketch point projection work during pointer interaction and context picking. (#4035)

- Discarded closed document-window preview images and stale pending updates. (#3987)

- Added type-preserving integer, number, boolean, and byte property editing to iProperties. (#3958)

- Added an optional locked-registry comparison to the offline BDD build probe. (#3978)

- Added an optional committed-source comparison to the offline BDD build probe. (#3978)

- Enabled viewport selection of visible work planes for sketch and offset commands. (#3984)

- Displayed visible authored work planes with a translucent fill and themed border in part views. (#3981)

- Enabled creation of offset work planes from the 3D Model ribbon, with document-unit validation and undo/redo. (#3977)
- Enabled analytic length measurements for named solid edges through the Analysis API. (#3967)

- Saved assemblies can include a qualified display cache; save warnings explain when it cannot be created. Express loading remains unavailable. (#3949)

- Exposed a shared assembly presentation traversal with explicit selection styling for the live scene; Express loading remains unavailable. (#3949)

- Extended staged legacy part replay to face-offset planes with independently witnessed side lineage; production precision qualification remains required. (#3882, #3928)

- Added a shared resolver that matches witnessed Go profile boundaries to current certified regions, with precision qualification required. Automatic Go profile witnessing remains open. (#3882, #3928)

- Added conservative physical-unit labels to raw sketch residual rows, with unknown units retained where the equation is ambiguous. These labels do not certify spatial or angular bounds. (#3928)

- Exposed source-attributed raw sketch residual rows and their convergence domains in solver diagnostics; these values are not certified spatial bounds. (#3928)

- Split sketch frame operations into `HeadSketchWork`; custom `HeadWork` owners must implement that interface. (#3860)

### Fixed

- Corrected the native draw call for application window captions on Windows ARM64. (#3803)
- Preserved exact pointer positions when drawing an untyped sketch Line and rejected Close for chains with fewer than two accepted segments. (#3830)
- Rendered Windows windows at the monitor DPI and scaled layout, input, and fonts when display density changes. Linux X11 uses desktop DPI from X resources or XSETTINGS for the same layout, input, and font scaling. Kept floating property panels clear of the Model browser under fractional display scaling. (#3850)
- Made File Properties dockable from Open and restored the picker and its selection on close. (#4073) Fixed a thumbnail crash in large file lists, kept Details headings visible while scrolling, and kept long filenames out of the date column. Kept newly opened drawings in front when an existing document path used different separators. (#3889)
- Matched the default viewport and status bar to the desktop theme while preserving explicit colour schemes. Gave status telemetry compact monospace text and highlighted Fully Constrained in the active theme’s success color. Projected ViewCube labels onto their faces, added directional shading and hover highlights, and added fading controls, roll arcs, and an options chevron. Strengthened foreshortened face lettering in both desktop themes. Centered the navigation bar under the cube and moved it beside the cube when the viewport is too short to stack them. Showed the viewport controls in Assembly. Kept the Orientation Options labels readable and its actions visible while scrolling at large text sizes. Restored padding around Quick Access selection commands, used the strong theme outline for asset swatches, and kept asset captions left-aligned and values clear of dropdown arrows during resize. Kept inactive dock tab titles legible in Dark and Light. (#4063)
- Kept Extrude actions visible in short panels and made feature drafts exclusive. Fitted origin picker planes to the model bounds, projected their labels onto the planes, faded edge-on labels, and kept the plane overlay behind the viewport controls. Fitted and labelled the Sketch ribbon groups in a stable 88 px Normal ribbon row and kept Light ViewCube labels readable when inactive. Kept origin plane labels visible when zoom crops every plane corner and gave them a theme-colored backing over model faces. Calibrated the picker’s translucent fill for the viewport renderer. (#4063) Kept the Extrude distance handle clear of the Properties panel when their bounds overlap. (#3870)
- Updated the active ribbon underline in the same frame as its commands. A title-bar drag now sends one native window move request per press. The first click after a Wayland resize activates the frame control. (#4063)
- Aligned and outlined Fillet, Chamfer, Hole, Offset Plane, Move Bodies, and Shell inputs and fitted their panels to the property rows and footer. Kept the Hole depth label visible and showed Through all in the empty field. Fitted Offset Plane to its controls and wrapped validation messages. Gave Extrude a 10.00 mm default, outlined its numeric inputs, and gave its four direction buttons equal width. Made From and Termination dropdowns and aligned their reference selectors. Kept floating modeling properties inside the viewport during resize and improved Light theme contrast for disabled property actions and read-only Theme Editor values. (#4063)
- Centered the active document and model state in the titlebar, separated the brand mark from Quick Access, and restyled the window controls. Labelled compact ribbon groups across all tabs, aligned the 28 px tab strip, and fitted expanded command rows to the flyout width. Matched the Tools Options and Sketch Create flyouts to the icon and row spacing of the other panels. (#4063)
- Restyled the File and Home recent lists with type icons, dedicated pin space, and more room for filenames. Gave Home Recent aligned 14 px checkboxes, a shared Search and Clear field, scroll-end padding above the document tabs, and one date format for both timestamp columns at each width. Gave the File menu matching footer rows, an accent on the open tab and current Recent controls, and a popup shadow. Gave the default Model browser about a quarter of the workspace when space allowed. Preserved viewport space, active document tabs, and side dock minimums during resize. Enforced the viewport width limit during splitter drags, recentered the projection in the resized document area, and kept the chosen dock widths when reopening the app. Labelled compact 3D Model groups with icons and fitted all default groups across the minimum-width ribbon. Kept Get Started and Tools visible while Home covered an open Part, suspended its docks, and cleared its title and viewport telemetry until the Part returned. (#4063)
- Kept Work Plane and Sketch dropdown arrows inside their command cells, filled the ribbon height with single-command buttons, and placed selector labels to the left of their controls. Aligned the Large and Text headings with their Ribbon Customization checkboxes. The full-width Name header sorts available commands, returns to the top, and keeps the selected command. Fitted small icon-only custom commands and their separators into the ribbon without reserving space for hidden labels. (#3856)
- Kept long tab labels readable when the ribbon is docked on either side. Used the full height of the floating ribbon for its scrollable command groups. (#3860)
- Allowed the only attached drawing to open in its own window, with Home in the main window. (#3900)
- Wrapped long project names in the Projects dialog. (#3899)
- Restored the template gallery's left edge when keyboard navigation reaches the first tile. Kept the saved template selection when the startup project loads after Home. (#3899)
- Enabled Page Up and Page Down in the staged ribbon command list. (#3856)
- Moved keyboard focus to Add when pressing Tab from a selected available ribbon command. (#3856)
- Drew the 3D Annotations icon at its configured size in custom ribbon panels. (#3856)
- Enabled Offset from Plane in the Plane menu and as a separate ungrouped command. Added menu icons and kept Work Features compact after regrouping until the ribbon width changes. (#3856)
- Resized both Customize command lists with the dialog and restored its default size on reopening. (#3856)
- Added a saved Standard or Large button size for Shell in the Modify panel. (#3856)
- Added Shell to the commands that can be pinned to Quick Access. (#3856)
- Added Part, 2D Sketch, and 3D Sketch profiles plus staged style, overflow, and classic context preferences to Marking Menu customization. Matched the default Part slots to the published profile and kept Chamfer in its overflow. (#3856)
- Kept the entire Add Separator label visible in the Quick Access context menu and displayed icons for the Extrude and Print shortcuts. (#3955)
- Preserved available ribbon command selections when switching targets and selected the separator when a source filter hid the selected command. (#3856)
- Returned to Ribbon Customization with an error when importing invalid XML, preserving staged edits. (#3856)
- Selected command rows on secondary click in both Ribbon Customization lists. (#3856)
- Stored literal Extrude distances as built-in feature parameters so the model-state table could edit them per member. (#4119)
- Selected the clicked face when a viewport right-click dismisses the ribbon panel selector, and showed its mini toolbar. (#3856)
- Kept the unpinned Modify title strip available while its panel is hidden in the direct selector, and fixed closing the selector with its own button. (#3856)
- Kept the active ribbon tab selected when opening the context menu on an inactive tab. (#3856)
- Reported the supported version range when a document contains an unsupported work geometry recipe. (#4184)

- Kept clicks on Home, Customize, Options, and the ribbon display menu working while the panel selector is open. Made the ribbon display control switch between full and tabs-only display in one click while the selector is open. (#3856)

- Kept the Sketch Create title's Ribbon Appearance submenu open when Escape is pressed. (#3856)

- Completed the floating Part ribbon group list and closed the Notes pane when switching tabs. (#3856)

- Kept Finish Sketch directly visible in the Exit group when the ribbon is docked at a side. (#3856)

- Highlighted active groups on side and floating ribbons and listed Slot, Draft, and Thread as disabled in Modify. (#3856)

- Kept the desktop responsive when a resize clips a dock tab bar. (#3860)
- Kept the Cargo workspace and repository checks running when the BDD ledger failed, and reported all failed stages. (#3860)
- Canceled superseded Rust CI runs on the same branch or pull request so the latest checks can start sooner. (#3860)

- Kept long names and paths inside their columns and reserved space for row actions in Home Recent Documents. (#3898)

- Opened Home with a New Part action on no-document startup and docked the asset browsers for new profiles. (#3898)

- Wrapped recent-document cards to fit in Home when the asset dock reduces the workspace width. (#3898)

- Kept Home Recent sort headings and direction marks visible beside the asset dock. (#3898)

- Showed complete calendar dates in compact Home Recent columns and full timestamps on hover. (#3898)

- Restored Ready after closing the Rotate at Angle dialog. (#3872)

- Restored installed Tahoma and the inherited color swatch when starting Sketch Text without a preset. (#3907)

- Kept a modified Sketch Text linked to its named preset when reopening the editor or changing the preset name. (#3907)

- Restored the panel-add control after the last browser tab closes and activated the tab selected from its menu. (#3897)
- Kept Add to Custom Colors above the scrollbar when the expanded Geometry Properties color picker fits the display. (#3896)
- Animated ViewCube turns when the animated transitions option is enabled. Kept a single hover highlight across every visible side of a shared edge or corner. Added typed camera reads and writes for the active or addressed document window. Fixed argument-free camera reads from the typed Rust client. (#3961)

- Restored Ready after closing the navigation wheel. (#3881)

- Refreshed dock tabs when workspace panels open or close. (#4133)

- Keep sketch dimension labels readable and select the dimension under the pointer. (#4180)

- Asked before creating a redundant sketch dimension when the warning preference is selected. (#4163)

- Honored the edit-on-creation preference for new sketch dimensions. (#4167)

- Refused named-prism queries when a later blend replaces the requested body. (#4086)

- Preserved exact curve bounds when sampling saved drawing views. (#4085)

- Resolve Fillet and Chamfer inputs with the certified policy when the retained part uses different bounds. (#4084)

- Avoided computing the assembly producer identity for ordinary document commands. (#4081)

- Allow Fillet and Chamfer creation after model-state changes and reopening a part. (#4080)

- Preserved dock tabs when tool windows close, suspend, or reopen. Restored input for docked Projects and returned to the selected template on close. Fixed a docking crash when switching rapidly between Part and Drawing. Registered the Appearance and Checker Texture editors with the shared docking lifecycle. (#4073)

- Replayed fillets and chamfers consistently in drawing, feature health, and extrusion preview. (#4074)

- Enabled Link Parameters cancellation without a source and restored the next dock tab on close. (#4073)

- Kept the remaining dock tab active when Precise Input closes from its menu. (#4073)

- Kept the remaining dock tab active when Create Block closes or completes. (#4073)

- Kept the remaining dock tab active when Navigation Wheel Options closes. (#4073)

- Rejected a selected-face Measure action when its face or document changed. (#4052)

- Started an associative sketch on the selected face from the Part marking menu. (#4050)

- Keep hover feedback in sync with a sketch changed before the next frame. (#4051)

- Restored Extrude from the Part marking menu for empty parts and finished sketches. (#4049)

- Listed and selected overlapping sketch point and curve candidates in Select Other. (#4041)

- Refused preference saves when YAML keys have ambiguous merge meaning, preserving the existing file. (#4007)

- Preserved document and Home tab order when scrolling and closing windows. (#3993)

- Kept off-screen document selection from highlighting a different visible tab. (#3992)

- Kept document tab previews clear of the tab at large UI scales and near window edges. Used a higher-resolution filtered thumbnail and displayed Windows drive and network paths without internal prefixes. (#3988, #3900)

- Cleared selected body and face appearance overrides together in one undoable edit. (#3962)

- Cleared multiple selected named face appearances in one undoable edit. (#3962)

- Cleared a selected named face appearance with Cancel and undo support, while keeping other overrides. (#3962)

- Kept Ctrl and Shift viewport body selections for Clear Appearance. (#3962)

- Kept the rectangle placement prompt while a zero-size preview is incomplete. (#3975)

- Excluded isolated task worktrees from source and documentation checks while retaining active nested modules. (#3971)

- Reopened existing extrusions for distance editing from the browser, with a cancellable candidate preview. (#3968)

- Edited extrusion distances without changing shared sketch parameters; literal distances can also be edited. (#3968)

- Kept sketch ribbon controls and the previous part tab available across sketch editing. (#3956)

- Refused legacy cap-program staging when qualified sketch precision evidence is unavailable. (#3928)

- Rejected ambiguous or forward legacy sketch and extrusion creation order before preparing a part candidate. (#3936)

- Decoded legacy work-plane face references with Go's unpadded URL-safe base64 format. (#3935)

- Showed the actual Part template material state, including unassigned and unresolved identities, in the chooser. (#3932)

- Reopened the Extrude tool with its configurable shortcut after cancelling a draft. (#3931)

- Refreshed extrusion previews after valid draft or parameter changes without creating features. (#3930)

- Validated extrusion distance drafts with the document owner, and retained rejected drafts for correction. (#3929)

- Resumed Extrude after its requested sketch finishes, with a 10 mm preview for a converged closed sketch, including a sketch with free variables. Sketch solve precision qualification remains open. (#3927, #3928)

- Cleared the save-path request after opening Save As, so cancellation leaves no stale error message. (#3888)

- Preserved the conversion guard of built-in model parameters when saving and reopening. (#3883)

- Made sketch creation and Finish Sketch separate undo and redo steps. (#3880)

- Started a sketch directly on a preselected origin plane. (#3879)

- Kept the ViewCube visible and interactive while editing a 2D sketch. (#3877)

- Enabled analytic area measurements for named solid faces through the Analysis API. (#3876)

- Kept toolbar arrow-key navigation from rotating the model on its first key press. (#3874)

- Lit model faces in the viewport and isometric preview so their orientations are visible. (#3873)

- Kept the model inside the document area when using Home or Fit with docked panels. (#3872)

- Selected a ribbon tab on the click that dismisses its context menu.

- Closed unpinned ribbon expansions when Escape dismisses their title menu.

- Kept expanded ribbon commands open while their docking menu is in use. Closed unpinned expansions after panel visibility changes from their title menu. (#3856)

- Kept the ribbon docking submenu closed after Escape until it is opened again.
- Made the default ribbon display control toggle between full and tabs-only modes.

- Made Precise Input show coordinates and the triad for the selected reference mode.

- Resolved API dimension Drive expressions once, as in the Go host, while keeping desktop formulas live.

- Kept selected sketch geometry at the requested transform, and refused moves blocked by constraints.

- Kept geometric constraint tools active for repeated selections and restored Coincident prompts.

- Preserved sketch selection when opening a point context menu. (#3856)

- Disabled sketch marking-menu commands while a transaction is open. (#3856)

- Made Escape from the ribbon target selector discard the pending customization. (#3856)

- Kept origin-plane labels inside the clickable workspace when starting a sketch. (#3857)

- Included User Commands in Show Panels in the ribbon context menu and limited the Part Tools checklist to built-in panels. (#3856)

- Added a missing-file warning and filename recovery to ribbon settings import. (#3856)

- Fixed ribbon customization to keep display options per command and restore them after a staged removal. (#3856)

- Kept reversed ribbon customization edits pending until Apply or Cancel. (#3856)

- Fixed Escape in ribbon customization to discard pending edits without cancelling the active sketch. (#3856)

- Show the model's reason when a sketch dimension value is refused. (#3855)
- Reject driving dimension values that fail the sketch constraint's target checks, including a zero radius, before saving the edit. (#3855)

- Resolved viewport body colors from document and catalog appearances. (#3859)
