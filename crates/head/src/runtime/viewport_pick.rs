// SPDX-License-Identifier: GPL-2.0-only
//! Asynchronous viewport picks: `interaction.beginPick`, `interaction.cancelPick`, and the
//! `viewport.picked` events that answer them.

use super::{DesktopRuntime, client_graphics::graphic_event, part_panels::point_hits_any_widget};
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::DocumentKind;
use oblikovati_viewport::{ViewClip, ViewRay};
use oblikovati_workspace::{DocumentFiles, decode_wire_arguments, encode_wire_reply};

const SURFACE_KINDS: [&str; 2] = ["face", "surface"];
const GRAPHICS_KIND: &str = "clientGraphics";
const SCAN_KIND: &str = "pointCloud";
const PICKABLE_KINDS: [&str; 4] = ["face", "surface", GRAPHICS_KIND, SCAN_KIND];

/// A view line and its visible parts `[enter, leave]`; true when a section cap closes the part.
pub(super) type ViewLine = (ViewRay, Vec<([f64; 2], bool)>);

/// A thing over the model that a pick hits, with its distance on the view line and the pick radius.
struct Overlaid {
    event: ViewportPickedEvent,
    distance: f64,
    radius: f64,
    /// The model does not cover it.
    on_top: bool,
}

/// The active pick session and the events that no client has received yet.
#[derive(Default)]
pub(super) struct ViewportPickState {
    pub(super) session: Option<BeginPickArgs>,
    /// The size of the last frame; `None` until a window draws one.
    pub(super) extent: Option<[u32; 2]>,
    events: Vec<ViewportPickedEvent>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Take the pick events since the last call, for delivery to the client that asked.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    /// assert!(rt.take_viewport_pick_events().is_empty());
    /// ```
    pub fn take_viewport_pick_events(&mut self) -> Vec<ViewportPickedEvent> {
        std::mem::take(&mut self.frame.pick.events)
    }

    pub(super) fn try_pick_wire(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        let done = match method {
            METHOD_INTERACTION_BEGIN_PICK => self.begin_viewport_pick(request),
            METHOD_INTERACTION_CANCEL_PICK => self.cancel_named_pick(request),
            _ => return None,
        };
        Some(done.and_then(|()| encode_wire_reply(&OKResult { ok: true })))
    }

    fn begin_viewport_pick(&mut self, request: &[u8]) -> Result<(), Error> {
        let args: BeginPickArgs = decode_wire_arguments(METHOD_INTERACTION_BEGIN_PICK, request)?;
        validate_pick(&args)?;
        if self.frame.pick.extent.is_none() {
            return Err(Error(format!(
                "{METHOD_INTERACTION_BEGIN_PICK} pickId {:?}: expected a live viewport window",
                args.pick_id
            )));
        }
        // The user can answer only one prompt, thus a new pick ends the pick before it.
        self.cancel_viewport_pick();
        self.show_pick_prompt(&args);
        self.frame.pick.session = Some(args);
        Ok(())
    }

    fn cancel_named_pick(&mut self, request: &[u8]) -> Result<(), Error> {
        let args: CancelPickArgs = decode_wire_arguments(METHOD_INTERACTION_CANCEL_PICK, request)?;
        let active = self.frame.pick.session.as_ref().map(|s| s.pick_id.as_str());
        if active != Some(args.pick_id.as_str()) {
            return Err(Error(format!(
                "{METHOD_INTERACTION_CANCEL_PICK} pickId {:?}: expected the active pick {active:?}",
                args.pick_id
            )));
        }
        self.cancel_viewport_pick();
        Ok(())
    }

    /// End the active pick with a cancelled event; false when no pick is active.
    pub(super) fn cancel_viewport_pick(&mut self) -> bool {
        let Some(session) = self.frame.pick.session.take() else {
            return false;
        };
        self.set_pick_status("Ready");
        self.frame.pick.events.push(ViewportPickedEvent {
            type_: EVENT_VIEWPORT_PICKED.to_owned(),
            pick_id: session.pick_id,
            cancelled: true,
            ..ViewportPickedEvent::default()
        });
        true
    }

    /// Answer the active pick with the face at `position`. A click that finds no face keeps the
    /// session, because the user can try again.
    pub(super) fn try_route_pick_click(&mut self, position: [i32; 2]) -> bool {
        let over_ui = self.frame.popup_open
            || point_hits_any_widget(&self.frame.accessible_widgets, position);
        let Some(session) = self.frame.pick.session.clone().filter(|_| !over_ui) else {
            return false;
        };
        match self.pick_accepted_at(&session, position) {
            Ok(Some(pick)) => self.finish_pick(&session, pick),
            Ok(None) => {
                let wanted = wanted_item(&session);
                self.set_pick_status(&format!("No {wanted} at this point. Select a {wanted}."));
            }
            Err(error) => self.set_pick_status(&error),
        }
        true
    }

    fn finish_pick(&mut self, session: &BeginPickArgs, pick: ViewportPickedEvent) {
        self.frame.pick.events.push(ViewportPickedEvent {
            type_: EVENT_VIEWPORT_PICKED.to_owned(),
            pick_id: session.pick_id.clone(),
            ..pick
        });
        if session.multi {
            self.show_pick_prompt(session);
        } else {
            self.frame.pick.session = None;
            self.set_pick_status("Ready");
        }
    }

    /// The item that the user sees at `position`, when the session accepts its kind.
    pub(super) fn pick_accepted_at(
        &mut self,
        session: &BeginPickArgs,
        position: [i32; 2],
    ) -> Result<Option<ViewportPickedEvent>, String> {
        let Some(overlaid) = self.pick_overlaid_at(session, position)? else {
            return self.pick_surface_if_accepted(session, position);
        };
        let surface = self.exact_surface_at(position)?;
        let (ray, _) = self.view_line_at(position)?;
        // A result mesh on a round face has its chords below the face, thus a small depth
        // difference does not hide a graphic.
        let covers = |face: &ViewportPickedEvent| {
            !overlaid.on_top && place_on(&ray, face.point) + overlaid.radius < overlaid.distance
        };
        match surface.filter(covers) {
            Some(face) => Ok(accepts_surfaces(session).then_some(face)),
            None => Ok(Some(overlaid.event)),
        }
    }

    fn exact_surface_at(
        &mut self,
        position: [i32; 2],
    ) -> Result<Option<ViewportPickedEvent>, String> {
        match self.shows_exact_faces() {
            true => self.pick_surface_at(position),
            false => Ok(None),
        }
    }

    fn pick_surface_if_accepted(
        &mut self,
        session: &BeginPickArgs,
        position: [i32; 2],
    ) -> Result<Option<ViewportPickedEvent>, String> {
        match accepts_surfaces(session) {
            true => self.pick_surface_at(position),
            false => Ok(None),
        }
    }

    /// A drawing has no faces, and an assembly in Express Mode has only stored triangles.
    fn shows_exact_faces(&self) -> bool {
        let is_express = |id| self.workspace.is_express_document(id);
        match self.workspace.active_document() {
            Some(document) => match document.kind() {
                DocumentKind::Part => true,
                DocumentKind::Assembly => !is_express(document.id()),
                DocumentKind::Drawing | DocumentKind::Presentation => false,
            },
            None => false,
        }
    }

    /// The first graphic or scan point at `position`, of the kinds that the session accepts.
    fn pick_overlaid_at(
        &mut self,
        session: &BeginPickArgs,
        position: [i32; 2],
    ) -> Result<Option<Overlaid>, String> {
        let graphic = match accepts_kind(session, &[GRAPHICS_KIND]) {
            true => self.overlaid_graphic_at(position)?,
            false => None,
        };
        let scan = match accepts_kind(session, &[SCAN_KIND]) {
            true => self.overlaid_scan_point_at(position)?,
            false => None,
        };
        Ok(graphic.into_iter().chain(scan).min_by(|a, b| {
            let layer = b.on_top.cmp(&a.on_top);
            layer.then(a.distance.total_cmp(&b.distance))
        }))
    }

    fn overlaid_graphic_at(&mut self, position: [i32; 2]) -> Result<Option<Overlaid>, String> {
        let graphic = self.pick_graphic_at(position)?;
        Ok(graphic.map(|(pick, radius)| Overlaid {
            distance: pick.distance,
            radius,
            on_top: pick.on_top,
            event: graphic_event(pick),
        }))
    }

    fn overlaid_scan_point_at(&mut self, position: [i32; 2]) -> Result<Option<Overlaid>, String> {
        let scan = self.pick_scan_point_at(position)?;
        Ok(scan.map(|(event, [distance, radius])| Overlaid {
            event,
            distance,
            radius,
            on_top: false,
        }))
    }

    pub(super) fn pick_surface_at(
        &mut self,
        position: [i32; 2],
    ) -> Result<Option<ViewportPickedEvent>, String> {
        let (ray, spans) = self.view_line_at(position)?;
        self.workspace
            .pick_active_surface([ray.origin, ray.direction], &spans)
            .map_err(|e| e.to_string())
    }

    /// The view line through a pixel, and its parts that no clipping plane or section hides.
    pub(super) fn view_line_at(&self, position: [i32; 2]) -> Result<ViewLine, String> {
        let extent = self.frame.pick.extent.unwrap_or_default();
        let ray = self.current_camera.pixel_ray(position, extent)?;
        let ray = self.view_mirror().model_ray(ray);
        let spans = ray.visible_spans(&self.visible_regions());
        let spans = spans
            .iter()
            .map(|s| ([s.enter, s.leave], s.capped))
            .collect();
        Ok((ray, spans))
    }

    /// Each region that Section View keeps, also clipped by the design view and all live planes.
    fn visible_regions(&self) -> Vec<Vec<ViewClip>> {
        let capped = self.workspace.live_clipping().0.cap_visible;
        let live = self.live_clip_planes();
        let live = live.into_iter().map(|plane| ViewClip { plane, capped });
        let sections = self.design_view_planes().into_iter();
        let sections = sections.map(|plane| ViewClip {
            plane,
            capped: true,
        });
        let live: Vec<ViewClip> = sections.chain(live).collect();
        let mut regions = self.active_section_regions();
        regions.iter_mut().for_each(|region| region.extend(&live));
        regions
    }

    fn show_pick_prompt(&mut self, session: &BeginPickArgs) {
        let prompt = session.prompt.trim();
        if prompt.is_empty() {
            return self.set_pick_status(&format!("Select a {}", wanted_item(session)));
        }
        self.set_pick_status(prompt);
    }

    fn set_pick_status(&mut self, text: &str) {
        self.status_message = text.to_owned();
        self.workspace.set_status_text(text);
    }
}

/// A client that names no kind takes each kind that the viewport draws.
fn accepts_kind(session: &BeginPickArgs, kinds: &[&str]) -> bool {
    let mut accepted = session.accepts.iter().flatten().peekable();
    accepted.peek().is_none() || accepted.any(|kind| kinds.contains(&kind.as_str()))
}

fn accepts_surfaces(session: &BeginPickArgs) -> bool {
    accepts_kind(session, &SURFACE_KINDS)
}

fn wanted_item(session: &BeginPickArgs) -> &'static str {
    if accepts_surfaces(session) {
        return "face";
    }
    match accepts_kind(session, &[GRAPHICS_KIND]) {
        true => "client graphic",
        false => "scan point",
    }
}

/// The position of `point` on the ray, in lengths of its direction.
fn place_on(ray: &ViewRay, point: [f64; 3]) -> f64 {
    let dot = |a: [f64; 3], b: [f64; 3]| -> f64 { a.iter().zip(b).map(|(a, b)| a * b).sum() };
    let offset = std::array::from_fn(|axis| point[axis] - ray.origin[axis]);
    dot(offset, ray.direction) / dot(ray.direction, ray.direction)
}

fn validate_pick(args: &BeginPickArgs) -> Result<(), Error> {
    if args.pick_id.trim().is_empty() {
        return Err(Error(format!(
            "{METHOD_INTERACTION_BEGIN_PICK} pickId {:?}: expected a nonempty name",
            args.pick_id
        )));
    }
    let mut kinds = args.accepts.iter().flatten();
    match kinds.find(|kind| !PICKABLE_KINDS.contains(&kind.as_str())) {
        Some(kind) => Err(Error(format!(
            "{METHOD_INTERACTION_BEGIN_PICK} accepts {kind:?}: expected one of {PICKABLE_KINDS:?}, because the viewport draws no other pickable kind"
        ))),
        None => Ok(()),
    }
}
