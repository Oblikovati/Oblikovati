// SPDX-License-Identifier: GPL-2.0-only
//! Bring the client graphics and the legends of the add-ins to the view and to the window, and
//! find the graphic that a pick hits (#4389).

use super::DesktopRuntime;
use oblikovati_api::{
    types::{OverlayColorRole, ThemeKind, ThemeToken},
    wire::ViewportPickedEvent,
};
use oblikovati_command_core::ThemePalette;
use oblikovati_foundation::DocumentId;
use oblikovati_gui::{
    GuiViewportLegend, addin_ui::sample_builtin_colormap, declarative::overlay_role_rgba,
};
use oblikovati_viewport::{
    ViewClip, ViewportCorner, ViewportGraphic, ViewportGraphicShape, ViewportLinePattern,
    ViewportPointMark,
};
use oblikovati_workspace::{
    DocumentFiles, DrawnGraphic, DrawnShape, GraphicsColors, GraphicsCorner, GraphicsPick,
};

/// What the graphics and the legends depend on.
#[derive(Clone, Debug, PartialEq)]
struct GraphicsKey {
    /// A map on a face has the mesh of the view.
    precision: f64,
    document: Option<(DocumentId, u64)>,
    revision: u64,
    theme: Option<u64>,
    clipping: u64,
    locators: u64,
}

/// `[origin, direction]`, the visible parts `[enter, leave]`, and the aperture of a pick.
type LiveSight = ([[f64; 3]; 2], Vec<([f64; 2], bool)>, [f64; 2]);

#[derive(Default)]
pub(super) struct ClientGraphicsState {
    drawn: Option<GraphicsKey>,
    legends: Option<GraphicsKey>,
}

/// The colors of the active theme.
pub(super) struct WindowColors {
    palette: Option<ThemePalette>,
    kind: ThemeKind,
}

impl GraphicsColors for WindowColors {
    fn token(&self, token: &ThemeToken) -> Option<[f32; 4]> {
        let color = self.palette.as_ref()?.get(token)?;
        Some([color.r, color.g, color.b, color.a])
    }

    fn role(&self, role: &OverlayColorRole) -> Option<[f32; 4]> {
        overlay_role_rgba(role, self.kind.clone())
    }

    fn colormap(&self, name: &str, at: f32) -> Option<[f32; 4]> {
        sample_builtin_colormap(name, at)
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The client graphics when they are not the ones that the view shows, else `None`.
    pub(super) fn take_client_graphics(&mut self) -> Option<Vec<ViewportGraphic>> {
        let key = self.graphics_key();
        if self.frame.client_graphics.drawn.as_ref() == Some(&key) {
            return None;
        }
        self.frame.client_graphics.drawn = Some(key);
        let graphics = self.build_client_graphics().unwrap_or_else(|cause| {
            self.report_graphics_failure(&cause);
            Vec::new()
        });
        Some(graphics)
    }

    pub(super) fn report_graphics_failure(&mut self, cause: &str) {
        self.status_message = format!("Client graphics cannot be shown: {cause}");
    }

    /// Give changed legends to the window before it draws.
    pub(super) fn refresh_viewport_legends(&mut self) {
        let key = self.graphics_key();
        if self.frame.client_graphics.legends.as_ref() == Some(&key) {
            return;
        }
        self.frame.client_graphics.legends = Some(key);
        let legends = self.workspace.shown_viewport_legends(&self.window_colors());
        let legends = legends.into_iter();
        let legends = legends.map(|(spec, colors)| GuiViewportLegend::with_numbers(spec, colors));
        let legends = legends.chain(self.shading_legend());
        let legends = legends.chain(self.locator_legends());
        self.shell.set_viewport_legends(legends.collect());
    }

    fn graphics_key(&self) -> GraphicsKey {
        let document = self.workspace.active_document();
        GraphicsKey {
            precision: self.workspace.view_looks().draw_precision,
            document: document.map(|document| (document.id(), document.generation())),
            revision: self.workspace.client_graphics_revision(),
            theme: self.frame.theme_revision,
            clipping: self.workspace.live_clipping().1,
            locators: self.locator_revision(),
        }
    }

    pub(super) fn window_colors(&self) -> WindowColors {
        let theme = self.frame.theme.as_ref();
        WindowColors {
            palette: theme.map(|theme| theme.palette().clone()),
            kind: self.workspace.preferences().themes.active().kind().clone(),
        }
    }

    fn build_client_graphics(&mut self) -> Result<Vec<ViewportGraphic>, String> {
        let colors = self.window_colors();
        let drawn = self.workspace.drawn_client_graphics(&colors);
        let drawn = drawn.map_err(|cause| cause.to_string())?;
        let planes = self.live_clip_planes();
        self.report_missing_parts(&drawn.missing);
        let shown = drawn.graphics.into_iter().map(view_graphic);
        let shown = shown.collect::<Result<Vec<_>, _>>()?.into_iter();
        let shown = shown.chain(self.locator_graphics());
        Ok(shown.filter_map(|one| one.clipped(&planes)).collect())
    }

    /// The client graphics of a window behind the front one. The live clipping planes belong to
    /// the front one.
    pub(super) fn window_graphics(&mut self, window: u64) -> Result<Vec<ViewportGraphic>, String> {
        let colors = self.window_colors();
        let drawn = self.workspace.window_client_graphics(window, &colors);
        let drawn = drawn.map_err(|cause| cause.to_string())?;
        self.report_missing_parts(&drawn.missing);
        drawn.graphics.into_iter().map(view_graphic).collect()
    }

    fn report_missing_parts(&mut self, missing: &[String]) {
        if !missing.is_empty() {
            let keys = missing.join(", ");
            self.status_message =
                format!("Client graphics: these parts are not in the model now: {keys}");
        }
    }

    /// The view line at a pixel, its parts that no live plane hides, and the pick aperture.
    /// Section View cuts only the model, thus it hides no graphic and no scan point.
    pub(super) fn live_sight(&self, position: [i32; 2]) -> Result<LiveSight, String> {
        let ((ray, _), aperture) = self.pick_sight(position)?;
        let live = self.live_clip_planes().into_iter();
        let live = live.map(|plane| ViewClip {
            plane,
            capped: false,
        });
        let spans = ray.visible_spans(&[live.collect()]);
        let spans = spans
            .iter()
            .map(|span| ([span.enter, span.leave], span.capped))
            .collect();
        Ok(([ray.origin, ray.direction], spans, aperture))
    }

    /// The selectable graphic at a pixel, and the pick radius there in centimeters.
    pub(super) fn pick_graphic_at(
        &mut self,
        position: [i32; 2],
    ) -> Result<Option<(GraphicsPick, f64)>, String> {
        let (line, spans, aperture) = self.live_sight(position)?;
        let found = self.workspace.pick_client_graphics(line, &spans, aperture);
        let found = found.map_err(|cause| cause.to_string())?;
        Ok(found.map(|pick| {
            let radius = aperture[0] + aperture[1] * pick.distance;
            (pick, radius)
        }))
    }
}

/// The answer to a pick, without its ID.
pub(super) fn graphic_event(pick: GraphicsPick) -> ViewportPickedEvent {
    ViewportPickedEvent {
        point: pick.point,
        normal: pick.normal,
        client_graphics_id: pick.client,
        node_id: pick.node,
        ..ViewportPickedEvent::default()
    }
}

fn view_graphic(graphic: DrawnGraphic) -> Result<ViewportGraphic, String> {
    Ok(ViewportGraphic {
        shape: view_shape(graphic.shape)?,
        on_top: graphic.on_top,
        priority: graphic.priority,
    })
}

fn view_shape(shape: DrawnShape) -> Result<ViewportGraphicShape, String> {
    Ok(match shape {
        DrawnShape::Triangles(all) => {
            let all = all.into_iter().map(|corners| corners.map(view_corner));
            ViewportGraphicShape::Triangles(all.collect())
        }
        DrawnShape::Label {
            at,
            text,
            size,
            capsule,
        } => ViewportGraphicShape::Label {
            at: view_corner(at),
            text,
            size,
            boxed: capsule,
        },
        styled => view_styled_shape(styled)?,
    })
}

/// Lines and points have a style that the viewport can refuse.
fn view_styled_shape(shape: DrawnShape) -> Result<ViewportGraphicShape, String> {
    match shape {
        DrawnShape::Lines {
            segments,
            line_type,
            width,
        } => view_lines_shape(segments, &line_type, width),
        DrawnShape::Points {
            points,
            style,
            size,
        } => view_points_shape(points, &style, size),
        other => Err(format!("graphic {other:?}: expected lines or points")),
    }
}

fn view_lines_shape(
    segments: Vec<[GraphicsCorner; 2]>,
    line_type: &str,
    width: f64,
) -> Result<ViewportGraphicShape, String> {
    Ok(ViewportGraphicShape::Lines {
        segments: segments.into_iter().map(|e| e.map(view_corner)).collect(),
        pattern: line_pattern(line_type)?,
        width,
    })
}

fn view_points_shape(
    points: Vec<GraphicsCorner>,
    style: &str,
    size: f64,
) -> Result<ViewportGraphicShape, String> {
    Ok(ViewportGraphicShape::Points {
        points: points.into_iter().map(view_corner).collect(),
        mark: point_mark(style)?,
        size,
    })
}

fn view_corner(corner: GraphicsCorner) -> ViewportCorner {
    ViewportCorner {
        at: corner.at,
        normal: corner.normal,
        color: corner.color,
    }
}

fn line_pattern(name: &str) -> Result<ViewportLinePattern, String> {
    Ok(match name {
        "continuous" => ViewportLinePattern::Continuous,
        "dashed" => ViewportLinePattern::Dashed,
        "dotted" => ViewportLinePattern::Dotted,
        _ => {
            return Err(format!(
                "line type {name:?}: expected continuous, dashed, or dotted"
            ));
        }
    })
}

fn point_mark(name: &str) -> Result<ViewportPointMark, String> {
    Ok(match name {
        "circle" => ViewportPointMark::Circle,
        "cross" => ViewportPointMark::Cross,
        "dot" => ViewportPointMark::Dot,
        "plus" => ViewportPointMark::Plus,
        "square" => ViewportPointMark::Square,
        _ => {
            return Err(format!(
                "point style {name:?}: expected circle, cross, dot, plus, or square"
            ));
        }
    })
}
