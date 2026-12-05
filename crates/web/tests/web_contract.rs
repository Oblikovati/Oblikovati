// SPDX-License-Identifier: GPL-2.0-only
//! Contract integration tests for `oblikovati-web`.

use oblikovati_command_core::{FocusState, KeyCode, KeyEvent, KeyRouteDecision, Modifiers};
use oblikovati_web::{WebDisplayScale, WebSession};
use serde_json::json;

#[test]
fn web_session_loads_sample_bracket_routes_keys_navigates_and_renders() {
    let mut session = WebSession::default();
    session.set_display_scale(WebDisplayScale {
        logical_width: 64,
        logical_height: 48,
        device_pixel_ratio: 1.5,
    });
    assert_eq!(session.display_scale().physical_size(), (96, 72));

    let eval = session.load_sample_bracket().unwrap();
    assert_eq!(eval["healthy"].as_bool(), Some(true));
    assert!(session.host().workspace().active_id().is_some());

    let before = session.camera();
    session.orbit(0.2, 0.1);
    session.pan(0.5, 0.2);
    session.zoom(0.85);
    assert_ne!(session.camera(), before);

    let frame = session.render_frame();
    assert_eq!(frame.width, 96);
    assert_eq!(frame.height, 72);
    assert_eq!(frame.rgba.len(), 96 * 72 * 4);

    // Search + CommandLine + KeyboardRouter parity in browser session.
    let search = session
        .call_json("ui.search", &json!({ "query": "Extrude" }))
        .unwrap();
    assert!(!search["commands"].as_array().unwrap().is_empty());

    let decision = session.route_key(
        KeyEvent::new(
            KeyCode::Char('e'),
            Modifiers {
                shift: true,
                ..Modifiers::default()
            },
        ),
        &FocusState {
            active_environment: oblikovati_api::types::Environment(1),
            ..FocusState::default()
        },
    );
    assert!(matches!(decision, KeyRouteDecision::InvokeOperation { .. }));
}
