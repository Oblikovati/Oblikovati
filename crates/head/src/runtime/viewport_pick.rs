// SPDX-License-Identifier: GPL-2.0-only
//! Asynchronous viewport picks: `interaction.beginPick`, `interaction.cancelPick`, and the
//! `viewport.picked` events that answer them.

use super::{DesktopRuntime, part_panels::point_hits_any_widget};
use oblikovati_api::{Error, wire::*};
use oblikovati_viewport::{ViewClip, ViewRay};
use oblikovati_workspace::{DocumentFiles, decode_wire_arguments, encode_wire_reply};

/// The live viewport draws no client graphics and no point cloud, thus only faces can be picked.
const PICKABLE_KINDS: [&str; 2] = ["face", "surface"];
const DEFAULT_PROMPT: &str = "Select a face";

/// A view line and its visible parts `[enter, leave]`; true when a section cap closes the part.
pub(super) type ViewLine = (ViewRay, Vec<([f64; 2], bool)>);

/// The active pick session and the events that no client has received yet.
#[derive(Default)]
pub(super) struct ViewportPickState {
    session: Option<BeginPickArgs>,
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
        match self.pick_surface_at(position) {
            Ok(Some(pick)) => self.finish_pick(&session, pick),
            Ok(None) => self.set_pick_status("No face at this point. Select a face."),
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
        self.set_pick_status(if prompt.is_empty() {
            DEFAULT_PROMPT
        } else {
            prompt
        });
    }

    fn set_pick_status(&mut self, text: &str) {
        self.status_message = text.to_owned();
        self.workspace.set_status_text(text);
    }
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
