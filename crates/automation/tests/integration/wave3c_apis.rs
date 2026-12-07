// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for Wave 3C wired `Oblikovati.API` methods:
//! `styles.*`, `lighting.*`, `views.*`, `view.*`, `display.*`,
//! `document.*DisplaySettings`, `clientGraphics.*`, `fonts.*`, and remaining `model.*`.

use oblikovati_api::{client::Client, types::*, wire::*};
use oblikovati_automation::{FileHost, file_host_methods};
use oblikovati_model::{
    history::DocumentSnapshot,
    identity::{DocumentGuid, GuidSource, IdentityRegistration, IdentityTransitionError},
};
use oblikovati_persistence::{file_access::MemoryDocumentFiles, package::DocumentPackage};
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::path::Path;

#[path = "wave3c_apis/views_display.rs"]
mod views_display;

#[derive(Default)]
struct SilentObserver;
impl TransactionObserver for SilentObserver {
    fn before(&mut self, _: &TransactionEventPayload, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
    fn after(&mut self, _: &TransactionEventPayload, _: &DocumentSnapshot) {}
    fn changed(&mut self, _: u64, _: u64) {}
}
impl WorkspaceObserver for SilentObserver {
    fn interest_client_present(&self, _: &str) -> bool {
        false
    }
    fn unavailable_interest_clients(&mut self, _: u64, _: &str, _: &[String]) {}
    fn created(&mut self, _: u64, _: IdentityRegistration) {}
    fn opened(&mut self, _: u64, _: IdentityRegistration) {}
    fn activated(&mut self, _: u64) {}
    fn closed(&mut self, _: u64, _: Option<u64>) {}
    fn saved(&mut self, _: u64) {}
    fn path_changed(&mut self, _: u64, _: &Path, _: &Path) {}
    fn before_open(&mut self, _: &Path) -> Result<(), String> {
        Ok(())
    }
    fn before_save(&mut self, _: u64, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
    fn before_close(&mut self, _: u64, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
}

struct SequenceGuids(u64);
impl GuidSource for SequenceGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("00000000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .expect("guid"))
    }
}

fn part_workspace(
    path: &str,
) -> (
    FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles>,
    SequenceGuids,
    u64,
) {
    let mut guids = SequenceGuids(0);
    let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let package = DocumentPackage::empty(DOCUMENT_PART, "Part1");
    let doc_id = files
        .create(Path::new(path), package, SilentObserver, "test", &mut guids)
        .expect("create part")
        .session_id;
    (files, guids, doc_id)
}

#[test]
fn inventory_contains_all_wave3c_methods() {
    let methods = file_host_methods();
    let expected = [
        METHOD_STYLES_LIST,
        METHOD_STYLES_GET,
        METHOD_STYLES_SET,
        METHOD_STYLES_DELETE,
        METHOD_STYLES_LIST_LIBRARIES,
        METHOD_STYLES_IMPORT_LIBRARY,
        METHOD_LIGHTING_GET_STYLE,
        METHOD_LIGHTING_SET_STYLE,
        METHOD_LIGHTING_LIST_STYLES,
        METHOD_LIGHTING_LIST_LIGHTS,
        METHOD_LIGHTING_ADD_LIGHT,
        METHOD_LIGHTING_SET_LIGHT,
        METHOD_VIEWS_LIST,
        METHOD_VIEWS_ADD,
        METHOD_VIEWS_ACTIVATE,
        METHOD_VIEWS_CLOSE,
        METHOD_VIEWS_RENAME,
        METHOD_VIEWS_GET_LAYOUT,
        METHOD_VIEWS_SET_LAYOUT,
        METHOD_VIEWS_CAPTURE_NAMED,
        METHOD_VIEWS_LIST_NAMED,
        METHOD_VIEWS_RESTORE_NAMED,
        METHOD_VIEWS_DELETE_NAMED,
        METHOD_VIEW_GET_CAMERA,
        METHOD_VIEW_SET_CAMERA,
        METHOD_VIEW_SET_ORIENTATION,
        METHOD_VIEW_GET_DISPLAY_MODE,
        METHOD_VIEW_SET_DISPLAY_MODE,
        METHOD_VIEW_LIST_DISPLAY_MODES,
        METHOD_VIEW_GET_SHADOWS,
        METHOD_VIEW_SET_SHADOWS,
        METHOD_DISPLAY_GET_OPTIONS,
        METHOD_DISPLAY_SET_OPTIONS,
        METHOD_DOCUMENT_GET_DISPLAY_SETTINGS,
        METHOD_DOCUMENT_SET_DISPLAY_SETTINGS,
        METHOD_CLIENT_GRAPHICS_SET,
        METHOD_CLIENT_GRAPHICS_LIST,
        METHOD_CLIENT_GRAPHICS_DELETE,
        METHOD_CLIENT_GRAPHICS_SET_VISIBLE,
        METHOD_CLIENT_GRAPHICS_REGISTER_MAPPER,
        METHOD_CLIENT_GRAPHICS_LIST_MAPPERS,
        METHOD_FONTS_LIST,
        METHOD_MODEL_SELECT,
        METHOD_MODEL_DESELECT,
        METHOD_MODEL_CLEAR_SELECTION,
        METHOD_MODEL_HIGHLIGHT_SET_CREATE,
        METHOD_MODEL_HIGHLIGHT_SET_DELETE,
        METHOD_MODEL_HIGHLIGHT_SET_ADD_ITEMS,
        METHOD_MODEL_HIGHLIGHT_SET_SET_COLOR,
        METHOD_MODEL_HIGHLIGHT_SET_LIST,
    ];
    for name in expected {
        assert!(
            methods.iter().any(|m| m == name),
            "file_host_methods missing {name}"
        );
    }
}

#[test]
fn styles_and_lighting_round_trip() {
    let (mut files, mut guids, _) = part_workspace("styles_lighting.opt");
    let host = FileHost::new(&mut files, &mut guids, "test");
    let client = Client::new(host);

    let initial_styles = client.styles().list().expect("styles.list");
    assert!(
        initial_styles
            .styles
            .unwrap_or_default()
            .iter()
            .any(|s| s.name == "Default")
    );
    let red = Color {
        r: 220,
        g: 30,
        b: 30,
        opacity: 1.0,
        source: OVERRIDE_COLOR_SOURCE,
    };
    let created = client
        .styles()
        .set(&ColorStyleView {
            name: "Anodized Red".into(),
            diffuse: red.clone(),
            ambient: red.clone(),
            specular: red.clone(),
            emissive: Color::default(),
            shininess: 0.75,
            opacity: 1.0,
            location: LOCAL_STYLE_LOCATION,
        })
        .expect("styles.set");
    assert_eq!(created.name, "Anodized Red");
    let fetched = client
        .styles()
        .get(&GetStyleArgs {
            name: "Anodized Red".into(),
        })
        .expect("styles.get");
    assert_eq!(fetched.diffuse.r, 220);
    assert!(
        client
            .styles()
            .delete(&GetStyleArgs {
                name: "Anodized Red".into(),
            })
            .expect("styles.delete")
            .ok
    );
    assert!(
        client
            .styles()
            .get(&GetStyleArgs {
                name: "Anodized Red".into(),
            })
            .is_err()
    );

    let libs = client.styles().libraries().expect("styles.listLibraries");
    assert_eq!(libs.libraries.unwrap_or_default().len(), 1);
    let libs_after = client
        .styles()
        .import_library(&ImportStyleLibraryArgs {
            path: "/tmp/custom_palette.styxml".into(),
        })
        .expect("styles.importLibrary");
    assert_eq!(libs_after.libraries.unwrap_or_default().len(), 2);

    let lighting_styles = client
        .lighting()
        .list_styles()
        .expect("lighting.listStyles");
    assert_eq!(lighting_styles.styles.unwrap_or_default().len(), 6);
    let warm = client
        .lighting()
        .set_style(&SetLightingStyleArgs {
            name: "Warm Light".into(),
        })
        .expect("lighting.setStyle");
    assert_eq!(warm.name, "Warm Light");
    assert_eq!(
        client.lighting().style().expect("lighting.getStyle").name,
        "Warm Light"
    );
    assert_eq!(
        client
            .lighting()
            .lights()
            .expect("lighting.listLights")
            .lights
            .unwrap_or_default()
            .len(),
        2
    );
    let mut added = client
        .lighting()
        .add_light(&AddLightArgs {
            definition_type: POINT_LIGHT,
        })
        .expect("lighting.addLight");
    assert_eq!(added.index, 2);
    added.intensity = 4.5;
    let updated = client
        .lighting()
        .set_light(&SetLightArgs {
            index: 2,
            light: added,
        })
        .expect("lighting.setLight");
    assert!((updated.intensity - 4.5).abs() < 1e-9);
    let shadows = client
        .view()
        .set_shadows(&ShadowSettings {
            ground_shadow: GROUND_SHADOW,
            object_shadows: true,
            ambient_shadows: true,
            density: 0.8,
            softness: 0.4,
        })
        .expect("view.setShadows");
    assert_eq!(shadows.ground_shadow, GROUND_SHADOW);
    assert_eq!(
        client
            .view()
            .shadows()
            .expect("view.getShadows")
            .ground_shadow,
        GROUND_SHADOW
    );
}

#[test]
fn client_graphics_fonts_and_model_selection_highlights_round_trip() {
    let (mut files, mut guids, _) = part_workspace("graphics_model.opt");
    let host = FileHost::new(&mut files, &mut guids, "test");
    let client = Client::new(host);

    let set_res = client
        .graphics()
        .set(&SetClientGraphicsArgs {
            client_id: "stress-overlay".into(),
            lane: "document".into(),
            visible: Some(std::boxed::Box::new(true)),
            nodes: Some(vec![GraphicsNode {
                id: "n1".into(),
                primitives: Some(vec![]),
                ..Default::default()
            }]),
        })
        .expect("clientGraphics.set");
    assert_eq!(set_res.node_count, 1);
    client
        .graphics()
        .set_visible(&SetClientGraphicsVisibleArgs {
            client_id: "stress-overlay".into(),
            visible: false,
        })
        .expect("clientGraphics.setVisible");
    let listed = client.graphics().list().expect("clientGraphics.list");
    let groups = listed.groups.unwrap_or_default();
    assert_eq!(groups.len(), 1);
    assert!(!groups[0].visible);
    client
        .graphics()
        .delete(&DeleteClientGraphicsArgs {
            client_id: "stress-overlay".into(),
        })
        .expect("clientGraphics.delete");
    assert!(
        client
            .graphics()
            .list()
            .expect("clientGraphics.list")
            .groups
            .unwrap_or_default()
            .is_empty()
    );

    client
        .graphics()
        .register_color_mapper(&RegisterColorMapperArgs {
            name: "thermal".into(),
            mapper: GraphicsColorMapper {
                values: Some(vec![0.0, 1.0]),
                colors: Some(vec![0.0, 0.0, 1.0, 1.0, 1.0, 0.0, 0.0, 1.0]),
            },
        })
        .expect("clientGraphics.registerColorMapper");
    let mappers = client
        .graphics()
        .color_mappers()
        .expect("clientGraphics.listColorMappers")
        .mappers
        .unwrap_or_default();
    assert_eq!(mappers.len(), 1);
    assert_eq!(mappers[0].name, "thermal");
    assert_eq!(mappers[0].stop_count, 2);

    let fonts = client.fonts().list().expect("fonts.list");
    assert!(!fonts.faces.unwrap_or_default().is_empty());

    let sel = client
        .model()
        .select(&SelectArgs {
            refs: Some(vec!["face/1".into(), "edge/2".into()]),
            mode: String::new(),
        })
        .expect("model.select");
    assert_eq!(sel.count, 2);
    assert_eq!(
        client.model().selection().expect("model.selection").count,
        2
    );
    let after_deselect = client
        .model()
        .deselect(&DeselectArgs {
            refs: Some(vec!["face/1".into(), "unknown/9".into()]),
        })
        .expect("model.deselect");
    assert_eq!(after_deselect.count, 1);
    assert_eq!(
        client
            .model()
            .clear_selection()
            .expect("model.clearSelection")
            .count,
        0
    );

    let hs = client
        .model()
        .create_highlight_set(&CreateHighlightSetArgs {
            name: "hotspots".into(),
            color: "#ff6600".into(),
        })
        .expect("model.highlightSets.create");
    assert_eq!(hs.color, "#ff6600");
    let hs = client
        .model()
        .add_highlight_items(&HighlightSetItemsArgs {
            name: "hotspots".into(),
            refs: Some(vec!["face/1".into(), "face/2".into(), "face/1".into()]),
        })
        .expect("model.highlightSets.addItems");
    assert_eq!(hs.count, 2);
    let hs = client
        .model()
        .set_highlight_set_color(&SetHighlightSetColorArgs {
            name: "hotspots".into(),
            color: "#00aaFF".into(),
        })
        .expect("model.highlightSets.setColor");
    assert_eq!(hs.color, "#00aaff");
    assert_eq!(
        client
            .model()
            .highlight_sets()
            .expect("model.highlightSets.list")
            .sets
            .unwrap_or_default()
            .len(),
        1
    );
    assert!(
        client
            .model()
            .delete_highlight_set(&HighlightSetRefArgs {
                name: "hotspots".into(),
            })
            .expect("model.highlightSets.delete")
            .ok
    );
}
