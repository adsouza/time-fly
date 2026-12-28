//! Diving into regions, climbing out of them, and snapshot changes inside one: zoom-and-swap
//! (M3 design §6, §7 and §9; M2 design §6.2; parent spec §5.2, §6.2 and §11).
//!
//! The decision is [`phase`]'s pure [`step_nav`]; this module is the shell. The systems gather →
//! decide → apply:
//!
//! - **Gather** ([`navigate`]): the region state and events, the globe's and the region's fly
//!   (the region's carried onto the globe by [`fly_on_globe`]), `Backspace`, and a time change
//!   while flying ([`carry_crust_position`] carries the camera's crust to the new era, ranked as
//!   the globe draws it, [`SurfaceRanker`]).
//! - **Decide** with [`step_nav`].
//! - **Apply** the [`NavAction`]s to [`FlyState`] and [`GlobeFlightState`] (the placements
//!   reset the chase cameras' smoothing and the globe's drag offset, so neither drifts after a
//!   swap), write `RegionRequested` and `RegionLeaveRequested`, and raise the cloud
//!   ([`NavPhase::cloud_density`], from the state after the actions).
//! - **The slider** waits during a transition ([`hold_slider`]): a change is queued in
//!   [`Navigation::slider`] and the time put back, then applied once on return to flying or the
//!   globe.
//! - **The hop** ([`NavPhase::Hopping`]): the fly's velocity is measured from its motion between
//!   frames (a jump faster than it can fly, [`PLACEMENT_MPS`], is a placement and counts as
//!   none). The neighbour is requested with `RegionRequested { purpose: Neighbour }` and
//!   dropped with `RegionPreloadCancelRequested`; the swap writes `RegionSwapRequested` and carries the
//!   fly in the same frame, and the region swap ([`RegionSwapSystems`]) runs right after
//!   navigation, before the terrain scene and the fly camera, so that frame draws the new
//!   region with the fly in it, under the opaque cloud.
//! - **A resumed flight** ([`ResumeDescent`], set by the restore in
//!   `crate::session::snapshot`) descends over the globe to its saved place while its region
//!   loads. No dive or approach starts under it; a region entered before the cloud is opaque
//!   waits for it ([`Navigation::held_entry`]), then swaps in with the fly at its saved place;
//!   and the caption reads [`RESUME_CAPTION_TEXT`].
//! - **"Descending..."** shows only after a region has been generating for
//!   [`CAPTION_DELAY_S`], and never for a snapshot change. A hop descends nowhere:
//!   once it has held at full cover for its neighbour that long ([`NavPhase::hop_hold_s`]) its own
//!   line shows instead ([`line_shown`]).
//! - **"Reconstructing the world as it was …"** ([`reconstruct_text`]) replaces it, centred, once
//!   a hold inside the opaque cloud (a dive waiting, a snapshot change at full cover) has lasted
//!   [`RECONSTRUCT_DELAY_S`]; it hides the frame the hold ends. A hop held for its neighbour
//!   keeps its date, so its line reads **"Charting the land ahead…"** ([`HOP_PHRASES`]) instead.
//!   So does a region redrawn where it stands because its water came late: **"Filling the rivers
//!   and lakes…"** ([`WATER_PHRASES`]), over a running faucet. Under any of them a smaller line
//!   says what the region is at, "Shaping the ground… 40%" ([`doing_text`]), since on a phone the
//!   first descent holds long enough to look hung.
//! - **"terrain detail unavailable here"** ([`FALLBACK_NOTICE_TEXT`]) shows for
//!   [`FALLBACK_NOTICE_S`] after a region appears (`RegionEntered`, a hop's swap included, or
//!   `RegionSnapshotChanged`) that fell back (a tile it needs is missing or corrupt, so part of
//!   it uses globe-resolution data; the job logged a `warn`).
//!
//! **Only one world draws at a time**: `TerrainSettings::visible` follows
//! [`NavPhase::region_shown`], and the cameras switch (`crate::terrain::RegionViewSystems`)
//! before either world writes the fly's pose, so on a swap frame the pose and the active camera
//! belong to the same world.

use std::sync::Arc;

use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;
use timefly_core::deep_time::YearsBp;
use timefly_core::flight::altitudes::{APPROACH_FORESIGHT_S, APPROACH_MAX_ALTITUDE_KM};
use timefly_core::flight::globe::{GlobeFlight, predicted_dive_point};
use timefly_core::flight::hop::{carry_pose, velocity_at_edges};
use timefly_core::flight::years_here::YearsHere;
use timefly_core::formats::Grid;
use timefly_core::geo::RenderDir;
use timefly_core::geodynamics::{Candidate, CrustModel, PlateIndex, ResolvedPosition};
use timefly_core::globe::{
    DeepSampling, PlateRotations, candidate_land_m, cube_frame_sample, plate_rotations,
    ranking_surface_km,
};
use timefly_core::surface::{FrameSelection, Timeline};
use timefly_core::work::Doing;
use tracing::instrument;

use crate::application::dive::DiveState;
use crate::application::flight::{chase_look_pitch_deg, pitch_for_look_deg};
pub use crate::application::navigation::Navigation;
use crate::application::placement::{Arrival, FlyPlacements, FlyPlacer};
pub use crate::application::schedule::NavigationSystems;
use crate::application::view::{
    CloudDensity, DrawnRegion, HeldCamera, NearObstacles, ObstacleSystems, OpenYears,
    PlantReadiness, TerrainSceneSystems, TerrainSettings, add_cloud_density,
};
use crate::clock::LoadClock;
use crate::data::GlobeData;
use crate::diagnostics::aspects::DiagnosticsAppExt;
use crate::flight_input::{CRUISE_RANGE, FlightIntent, add_flight_input};
use crate::fly_camera::{
    CAMERA_CEILING_M, FLY_CLEARANCE_M, FlyChase, FlyState, FlySystems, MAX_SPEED_MPS,
    flight_surface_m, fly_speed,
};
use crate::globe_flight::{
    GlobeChase, GlobeFlightState, GlobeFlightSystems, GlobeLook, globe_input_for,
};
use crate::region::frames::FrameCache;
use crate::region::{
    ActiveRegion, LargeGenBudget, PendingRegion, RegionEntered, RegionGenerated,
    RegionLeaveRequested, RegionOutcome, RegionPreloadCancelRequested, RegionRequested,
    RegionResult, RegionSnapshotChanged, RegionState, RegionSwapRequested, RegionSwapSystems,
    RegionSystems, RequestId, RequestPurpose,
};
use crate::time::{GlobeTime, GlobeTimeWriter, OLDER_KEY, TimeChangeCause, YOUNGER_KEY, key_step};
use timefly_core::flight::obstacles::clear_height_m;

pub use doing::{doing_text, step_text};
use water_years::Below;
pub use water_years::WaterTables;

pub use timefly_flow::navigate::{
    APPROACH_KEEP_KM, Approach, CLIMB_OUT_M, DIVE_LEAVE_KM, EXPECTED_GEN_S, Fade, FlyControls,
    HOLD_DRIFT, HOLD_MAX_S, HOP_END_MAX_S, HopEdge, NavAction, NavInputs, NavPhase, RETURN_MIN_MPS,
    RETURN_RATE_PER_S, RegionRequest, RegionStage, SNAPSHOT_FADE_S, START_TIMEOUT_S, SliderHold,
    TURN_BACK_INSIDE_M, TimeChange, TimeSelection, World, emerge_altitude_km, emerge_density,
    emerge_height_m, fade_alpha, fly_on_globe, gather_density, gather_elapsed_for, hold_slider,
    region_yaw, return_step_m, same_region, select_time, slider_snaps, step_nav,
};

/// Navigation's floor (m above the drawn surface) for the placements made in a hop's hold, high
/// in the cloud (the swap, a turn back, a place inside): M2/M3's 150 m camera clearance, kept
/// at its value (M4 plan ruling R7). The moves that carry the player's own height (a lift's
/// start, an ease, the return after a hop, the place after a snapshot change) floor at the fly's
/// own [`FLY_CLEARANCE_M`] instead, so a change or a hop while skimming neither pops the fly up
/// to 150 m nor leaves it there (M4 Task 11). The benches' scripted paths keep this floor.
pub const NAV_FLOOR_M: f32 = 150.0;

/// A placement of the region's fly (a snapshot change, a hop's swap, a region entered) waiting
/// to be lifted clear of the trunks and boulders round it once the plant tiles there have
/// settled ([`clear_placement`]; M4 Task 11).
#[derive(Resource, Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct PlacementClearance {
    pub pending: bool,
}

/// Lifts the fly placed by navigation clear of [`NearObstacles`] once the tiles near it have
/// settled for the region's grid (each obstacle it is in lifts it just over its top,
/// [`clear_height_m`]); the placement then stops waiting.
pub fn clear_placement(
    dive: Option<Res<DiveState>>,
    mut clearance: ResMut<PlacementClearance>,
    tiles: Option<Res<PlantReadiness>>,
    region: Option<Res<ActiveRegion>>,
    near: Option<Res<NearObstacles>>,
    mut placer: FlyPlacer,
    mut events: Option<ResMut<Messages<events::NavigationEvent>>>,
) {
    if !clearance.pending {
        return;
    }
    if let Some(dive) = dive.filter(|d| d.submerged()) {
        // A nymph is put in its water, which has no trunks to be clear of, by the dive.
        clearance.pending = dive.travel_s.is_some();
        return;
    }
    let (Some(tiles), Some(region)) = (tiles, region) else {
        // No region or no plants: nothing to be clear of.
        clearance.pending = false;
        return;
    };
    if !tiles.ready_for(&region.grid) {
        return;
    }
    let obstacles = near.as_deref().map_or(&[][..], |n| &n.0);
    let p = placer.fly().pos_m;
    let y = clear_height_m(p, f64::from(crate::fly_camera::FLY_RADIUS_M), obstacles);
    if y != p.y {
        if let Some(events) = events.as_mut() {
            events.write(events::NavigationEvent::PlacementLifted {
                from_m: p.y,
                to_m: y,
            });
        }
        placer.place_in_region().pos_m.y = y;
    }
    clearance.pending = false;
}

/// [`PlacementClearance`] and [`clear_placement`]: after the obstacles are rebuilt for this
/// frame's placement, before the fly steps.
pub fn add_placement_clearance(app: &mut App) {
    app.init_resource::<PlacementClearance>()
        .init_resource::<FlyPlacements>()
        .add_systems(
            Update,
            clear_placement
                .after(ObstacleSystems)
                .before(FlySystems::Step),
        );
}

/// "Descending..." shows only once a region has been generating this long (design §6.1).
pub const CAPTION_DELAY_S: f64 = 1.0;
/// The caption's text, with the owner's three full stops.
pub const CAPTION_TEXT: &str = "Descending...";
/// The caption while a resumed flight descends to its saved place (the owner's wording,
/// 2026-12-14).
pub const RESUME_CAPTION_TEXT: &str = "Descending to your previous location\u{2026}";
/// The caption while a view opened from a shared link descends to its place.
pub const SHARED_CAPTION_TEXT: &str = "Descending to the shared location\u{2026}";
/// The caption while the fly descends to where the player is.
pub const OWN_PLACE_CAPTION_TEXT: &str = "Descending to where you are\u{2026}";

/// What a [`ResumeDescent`] descends to, for its caption.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum DescentTo {
    /// Where the player last flew.
    LastFlight,
    /// A view from a shared link.
    SharedView,
    /// Where the player is in the real world.
    OwnPlace,
}

/// A resumed flight, a shared view, or a flight to the player's own place, descending over the
/// globe to its place while its region loads
/// (`timefly_core::flight::resume`). The restore (`crate::session::snapshot`) inserts it
/// when it asks for the region, steps it, and removes it once the fly is placed or the restore
/// gives up.
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct ResumeDescent {
    /// The globe's fly when the descent began.
    pub from: GlobeFlight,
    /// Over the saved place, in the opaque cloud.
    pub to: GlobeFlight,
    /// 0 to 1 ([`timefly_core::flight::resume::descent_progress`]).
    pub progress: f64,
    /// The progress where the descent holds, just above the cloud, until the region is in
    /// ([`timefly_core::flight::resume::hold_progress`]).
    pub hold: f64,
    /// The progress when the region came in: the rest of the descent goes from there.
    pub loaded_at: Option<f64>,
    /// Real seconds since the descent began (the caption waits [`CAPTION_DELAY_S`]).
    pub elapsed_s: f64,
    /// Where the swap puts the region's fly.
    pub arrival: Arrival,
    /// What it descends to.
    pub to_what: DescentTo,
}

impl ResumeDescent {
    /// The descent's caption.
    pub fn caption_text(&self) -> &'static str {
        match self.to_what {
            DescentTo::LastFlight => RESUME_CAPTION_TEXT,
            DescentTo::SharedView => SHARED_CAPTION_TEXT,
            DescentTo::OwnPlace => OWN_PLACE_CAPTION_TEXT,
        }
    }

    /// Whether the descent has outlasted its pace and its region is still not in
    /// ([`timefly_core::flight::resume::descent_overdue`]).
    pub fn overdue(&self) -> bool {
        self.loaded_at.is_none()
            && timefly_core::flight::resume::descent_overdue(
                self.elapsed_s,
                timefly_core::flight::resume::resume_descent_s(),
            )
    }
}

/// Whether a resumed flight (`resuming`) has outlasted its descent's pace (`overdue`,
/// [`timefly_core::flight::resume::descent_overdue`]) and still waits for its region, with its
/// caption up (`caption`): the caption then shows centred, over the dive's hourglass, while the
/// descent eases on above the cloud.
pub fn resume_held(caption: bool, resuming: bool, overdue: bool) -> bool {
    caption && resuming && overdue
}

/// Whether a region entry (`Some(fallback)`, this frame's or one held from before) swaps in
/// now, `(entry to act on, entry still held)`: at once without a resumed descent, and during
/// one only once the frame before drew the cloud opaque (`shown_density`), so the region never
/// pops in over a visible globe.
pub fn resume_entry(
    entry: Option<bool>,
    resuming: bool,
    shown_density: f32,
) -> (Option<bool>, Option<bool>) {
    match entry {
        Some(fallback) if resuming && shown_density < 1.0 => (None, Some(fallback)),
        entry => (entry, None),
    }
}
/// The centred reconstruction line shows only once a hold inside the opaque cloud (a dive
/// generating, a snapshot change waiting for its region, a hop holding for its neighbour) has
/// lasted this long (design §8 A7).
pub const RECONSTRUCT_DELAY_S: f64 = 1.5;
/// The notice for a region that fell back to globe-resolution data (Review Focus 2).
pub const FALLBACK_NOTICE_TEXT: &str = "terrain detail unavailable here";
/// How long the fallback notice shows after the region appears.
pub const FALLBACK_NOTICE_S: f64 = 3.0;
/// The region's fly never flies faster than this (twice its boosted cap): a faster jump between
/// frames is a placement (a swap, a scripted pose), not flight, and gives no velocity.
pub const PLACEMENT_MPS: f32 = 2.0 * CRUISE_RANGE.1 * MAX_SPEED_MPS;

/// Whether ages up to `age` read their directions in the geographic frame (see
/// [`GEOGRAPHIC_FRAME_MAX_YEARS`]).
fn geographic(timeline: &Timeline, age: YearsBp) -> bool {
    age.myr() <= timeline.bridge_myr().0
}

/// Where the crust under `era_dir` at `from` lies at `to`: the era-frame direction to centre
/// the new region on, or `None` when the point is era-fixed at `from` (no valid plate) or that
/// crust is not valid at `to` (parent spec §5.2: the traveller returns to the globe).
///
/// `surface_for_candidate` ranks overlapping plates, as [`CrustModel::resolve`] takes it. Pass
/// the renderer's ranking at `from` ([`SurfaceRanker`]) so the camera is carried with the plate
/// drawn under it (ruling R19, a deliberate change from the plan's signature); `|_| None` falls
/// back to the lowest valid plate ID. Within the geographic frame (both ages up to
/// [`GEOGRAPHIC_FRAME_MAX_YEARS`]) the place stays put: the carry is the identity.
pub fn carry_crust_position(
    timeline: &Timeline,
    crust: &CrustModel,
    era_dir: RenderDir,
    from: YearsBp,
    to: YearsBp,
    surface_for_candidate: impl FnMut(&Candidate) -> Option<f64>,
) -> Option<RenderDir> {
    if geographic(timeline, from) && geographic(timeline, to) {
        return Some(RenderDir(era_dir.0.normalize()));
    }
    let resolved = if geographic(timeline, from) {
        crust.resolve_recent(era_dir, from.myr(), surface_for_candidate)
    } else {
        crust.resolve(era_dir, from.myr(), surface_for_candidate)
    };
    let ResolvedPosition::Tracked(pos) = resolved else {
        return None;
    };
    if geographic(timeline, to) {
        crust.forward_recent(pos, to.myr())
    } else {
        crust.forward(pos, to.myr())
    }
}

/// Whether "Descending..." shows, `generating_for_s` after the region started generating, or
/// with a hop held at full cover for `hop_hold_s` ([`NavPhase::hop_hold_s`]): either longer
/// than [`CAPTION_DELAY_S`].
pub fn caption_shown(generating_for_s: Option<f64>, hop_hold_s: Option<f32>) -> bool {
    let waited = |s: Option<f64>| s.is_some_and(|s| s > CAPTION_DELAY_S);
    waited(generating_for_s) || waited(hop_hold_s.map(f64::from))
}

/// The line for a long hold: "Reconstructing the world as it was {age}…", the slider's own label
/// for the snapshot being built, or "…as it is today…" for the present.
pub fn reconstruct_text(age: YearsBp) -> String {
    let (lead, date) = reconstruct_phrases(age);
    format!("{lead} {date}")
}

/// The line for a hop held for its neighbour: the date holds, so it names the land ahead, not
/// an age (the world is not being rebuilt as it was, only met further on).
pub const HOP_PHRASES: (&str, &str) = ("Charting the land", "ahead\u{2026}");

/// [`HOP_PHRASES`] as one line.
pub fn hop_text() -> String {
    format!("{} {}", HOP_PHRASES.0, HOP_PHRASES.1)
}

/// The line for a region redrawn at its own date once its rivers and lakes are ready (it was
/// first shown without them, because their pass took too long).
pub const WATER_PHRASES: (&str, &str) = ("Filling the rivers", "and lakes\u{2026}");

/// [`WATER_PHRASES`] as one line.
pub fn water_text() -> String {
    format!("{} {}", WATER_PHRASES.0, WATER_PHRASES.1)
}

/// The centred line's two phrases for a hold building `age`, brought about by `motion`: the line
/// of a hop ([`HOP_PHRASES`]) or of late water ([`WATER_PHRASES`]), which both keep their date,
/// or the reconstruction's ([`reconstruct_phrases`]).
pub fn line_phrases(age: YearsBp, motion: ReconstructionMotion) -> (&'static str, String) {
    match motion {
        ReconstructionMotion::Hop => (HOP_PHRASES.0, HOP_PHRASES.1.into()),
        ReconstructionMotion::LateWater => (WATER_PHRASES.0, WATER_PHRASES.1.into()),
        _ => reconstruct_phrases(age),
    }
}

/// The reconstruction caption's two phrases, which the UI can lay out on separate lines.
pub(crate) fn reconstruct_phrases(age: YearsBp) -> (&'static str, String) {
    if age.0 < 0.5 {
        // The slider's label reads "Present" below this.
        return ("Reconstructing the world as it is", "today…".into());
    }
    (
        "Reconstructing the world as it was",
        format!("{}…", timefly_core::deep_time::format_years_bp(age)),
    )
}

/// The age of the snapshot being built while `phase` holds inside the opaque cloud, or `None`
/// when it does not: a dive waiting for its region, a snapshot change at full cover waiting for
/// its region, or a hop held at full cover for its neighbour (`hop_age`, the time it holds).
pub fn reconstruct_age(phase: &NavPhase, shown_density: f32, hop_age: YearsBp) -> Option<YearsBp> {
    match *phase {
        NavPhase::Diving { snapshot, .. } if shown_density == 1.0 => Some(snapshot),
        NavPhase::ChangingSnapshot {
            fade,
            to,
            placed: false,
            ..
        } if fade.opaque() => Some(to),
        _ => phase.hop_hold_s().map(|_| hop_age),
    }
}

/// When the current hold began, after a frame that is in a hold (`holding`) or is not.
pub fn reconstruct_since(prev: Option<f64>, holding: bool, now_s: f64) -> Option<f64> {
    holding.then(|| prev.unwrap_or(now_s))
}

/// Whether the reconstruction line shows at `now_s`, for a hold begun at `since_s`.
pub fn reconstruct_shown(since_s: Option<f64>, now_s: f64) -> bool {
    since_s.is_some_and(|since| now_s - since > RECONSTRUCT_DELAY_S)
}

/// Whether the centred line shows at `now_s`, for a hold begun at `since_s`: after
/// [`RECONSTRUCT_DELAY_S`] ([`reconstruct_shown`]), or for a hop held at full cover for
/// `hop_hold_s`, from [`CAPTION_DELAY_S`], where "Descending..." would otherwise show; the hop's
/// line ([`HOP_PHRASES`]) takes the caption's place, since a hop descends nowhere.
pub fn line_shown(since_s: Option<f64>, now_s: f64, hop_hold_s: Option<f32>) -> bool {
    reconstruct_shown(since_s, now_s) || caption_shown(None, hop_hold_s)
}

/// When the fallback notice started, after a frame in which a region appeared
/// (`appeared = Some(fallback)`) or none did (`None`): a region that fell back restarts it at
/// `now_s`, one that did not clears it.
pub fn fallback_since(prev: Option<f64>, appeared: Option<bool>, now_s: f64) -> Option<f64> {
    match appeared {
        Some(true) => Some(now_s),
        Some(false) => None,
        None => prev,
    }
}

/// Whether the fallback notice shows at `now_s`, for a notice started at `since_s`, while the
/// region is up (`region_up`: shown and not climbing out).
pub fn fallback_notice_shown(since_s: Option<f64>, now_s: f64, region_up: bool) -> bool {
    region_up && since_s.is_some_and(|since| (0.0..FALLBACK_NOTICE_S).contains(&(now_s - since)))
}

// ---------------------------------------------------------------------------------------------
// The shell

/// Command: the player picked a time: `[` or `]`, or on the slider (a drag frame, a click, a key
/// on the focused slider, or the stop a snapping slider settles on). Navigation decides what it does
/// ([`select_time`]): queued while a transition holds the slider, set otherwise. The resulting
/// `TimeChanged` is the logged event.
#[derive(Message, Copy, Clone, Debug, PartialEq)]
pub struct TimeSelectionRequested {
    pub to: YearsBp,
    pub cause: TimeChangeCause,
}

/// The system that applies [`TimeSelectionRequested`]: before navigation, so a pick lands in
/// the frame it is made. The slider's systems that send picks order themselves before it.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TimeSelectionSystems;

/// The time-selection command and its handler. [`RegionNavigationPlugin`] adds it; an app
/// with the slider but no navigation (a UI test) adds it alone.
pub struct TimeSelectionPlugin;

impl Plugin for TimeSelectionPlugin {
    #[tracing::instrument(name = "TimeSelectionPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.add_message::<TimeSelectionRequested>().add_systems(
            Update,
            (
                step_time_on_keys.before(TimeSelectionSystems),
                select_times
                    .in_set(TimeSelectionSystems)
                    .before(NavigationSystems),
            ),
        );
    }
}

/// `[` and `]` pick the next stop. During a transition, which holds the time shown, they go on
/// from the change already waiting for its end: each press is one stop, and a press back takes
/// one off.
fn step_time_on_keys(
    open: Option<Res<OpenYears>>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    nav: Option<Res<Navigation>>,
    time: Res<GlobeTime>,
    mut picks: MessageWriter<TimeSelectionRequested>,
) {
    let Some(keys) = keys else { return };
    let from = nav
        .and_then(|n| n.queued_time())
        .unwrap_or_else(|| time.years());
    let (older, younger) = (keys.just_pressed(OLDER_KEY), keys.just_pressed(YOUNGER_KEY));
    let to = match open.as_deref() {
        // Under the water the closed years are passed over.
        Some(OpenYears(years)) if *years != YearsHere::Every => (older != younger)
            .then(|| years.next(from, older))
            .flatten(),
        _ => key_step(from, older, younger),
    };
    if let Some(to) = to {
        let cause = TimeChangeCause::Key;
        picks.write(TimeSelectionRequested { to, cause });
    }
}

/// Applies the player's time picks in order: [`select_time`] against the slider's hold.
/// Without navigation there is no hold, so a pick sets the time.
fn select_times(
    open: Option<Res<OpenYears>>,
    mut picks: MessageReader<TimeSelectionRequested>,
    mut nav: Option<ResMut<Navigation>>,
    mut time: GlobeTimeWriter,
) {
    for pick in picks.read() {
        if open.as_ref().is_some_and(|o| !o.0.open(pick.to)) {
            // The nymph's water isn't there in that year.
            time.refresh_display();
            continue;
        }
        let hold = nav.as_ref().map_or_else(SliderHold::default, |n| n.slider);
        match select_time(hold, time.years(), pick.to) {
            TimeSelection::Queue(hold) => {
                if let Some(nav) = nav.as_mut() {
                    nav.slider = hold;
                }
                // Put the held thumb and label back in PostUpdate.
                time.refresh_display();
            }
            TimeSelection::Set(to) => time.set(to, pick.cause),
            // Put a snapping slider's preview back.
            TimeSelection::Same => time.refresh_display(),
        }
    }
}

pub struct RegionNavigationPlugin;

impl Plugin for RegionNavigationPlugin {
    #[tracing::instrument(name = "RegionNavigationPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        add_flight_input(app);
        crate::clock::add_load_clock(app);
        add_cloud_density(app);
        add_placement_clearance(app);
        app.add_plugins(TimeSelectionPlugin)
            .init_resource::<Navigation>()
            .init_resource::<NavigationNotices>()
            .init_resource::<HopRequest>()
            .init_resource::<OpenYears>()
            .init_resource::<WaterTables>()
            .add_domain_event::<NavPhaseChanged>()
            .add_structured_domain_event(events::NavigationEvent::log)
            .add_message::<RegionOutcome>()
            .init_resource::<TerrainSettings>()
            .init_resource::<GlobeFlightState>()
            .init_resource::<GlobeLook>()
            .init_resource::<FlyState>()
            .add_systems(Update, water_years::read_years.before(TimeSelectionSystems))
            .add_systems(
                Update,
                navigate
                    .in_set(NavigationSystems)
                    // After the region job, so a region it inserts (through commands) is seen
                    // in the same frame; before the terrain, so camera and terrain move together.
                    .after(RegionSystems)
                    .before(TerrainSceneSystems)
                    .before(GlobeFlightSystems::Step),
            )
            // A hop's swap lands in the frame navigation asks for it: before the terrain scene
            // and either fly moves.
            .configure_sets(
                Update,
                RegionSwapSystems
                    .after(NavigationSystems)
                    .before(TerrainSceneSystems)
                    .before(FlySystems::Step)
                    .before(GlobeFlightSystems::Step),
            );
    }
}

/// Ranks [`CrustModel::resolve`] candidates at a deep snapshot exactly as the globe draws them
/// (ruling R19): the renderer's ranking ([`candidate_land_m`]) over that snapshot's PaleoDEM
/// bracket, read from its cube frames.
pub struct SurfaceRanker {
    sampling: DeepSampling,
    rotations: Vec<PlateRotations>,
    frames: [Arc<Grid>; 2],
}

impl SurfaceRanker {
    /// The ranker at `age`, or `None` in the geographic frame (no ranking: the carry is the
    /// identity there, or the geographic surface is common to every candidate) or when a frame
    /// is not at hand. `frame(slot)` gives a decoded frame file by image slot.
    pub fn new(
        timeline: &Timeline,
        crust: &CrustModel,
        age: YearsBp,
        mut frame: impl FnMut(u32) -> Option<Arc<Grid>>,
    ) -> Option<SurfaceRanker> {
        if geographic(timeline, age) {
            return None;
        }
        let bracket = match timeline.select_frames(age.myr()) {
            FrameSelection::Recent(_) => return None,
            FrameSelection::Deep(deep) | FrameSelection::Bridge { deep, .. } => deep,
        };
        let sampling = DeepSampling::from_bracket(timeline, age.myr(), &bracket);
        let slot = |e: usize| timeline.frames()[sampling.endpoints[e].frame].image_slot;
        let frames = [frame(slot(0))?, frame(slot(1))?];
        let table = crust.rotations();
        let rotations = (0..table.plate_ids.len() as u32)
            .map(|p| plate_rotations(table, PlateIndex(p), &sampling))
            .collect();
        Some(SurfaceRanker {
            sampling,
            rotations,
            frames,
        })
    }

    /// The ranking surface of `candidate` at `era_dir`: what the resolve callback returns.
    pub fn rank(
        &self,
        crust: &CrustModel,
        candidate: &Candidate,
        era_dir: RenderDir,
    ) -> Option<f64> {
        candidate_land_m(
            crust,
            candidate,
            era_dir,
            &self.sampling,
            &self.rotations,
            |e, d| cube_frame_sample(&self.frames[e], d).elevation_m,
        )
        .map(ranking_surface_km)
    }
}

/// The time change to act on, if the time differs from the snapshot the view expects.
fn gather_time_change(
    phase: &NavPhase,
    time: YearsBp,
    region: Option<&ActiveRegion>,
    fly: &FlyState,
    (globe, frames): (Option<&GlobeData>, Option<&FrameCache>),
    below: Option<Below>,
    refresh: bool,
) -> Option<TimeChange> {
    let region = region?;
    let snapshot = region.grid.spec.snapshot;
    let expected = match *phase {
        NavPhase::Flying => snapshot,
        // Only while the region shown is still the old one: the camera's position is in its
        // frame.
        NavPhase::ChangingSnapshot {
            to,
            requested,
            placed: false,
            ..
        } if !same_region(region.frame.center, snapshot, requested, to) => to,
        _ => return None,
    };
    if time == expected && !refresh {
        return None;
    }
    let (x, z) = (fly.pos_m.x, fly.pos_m.z);
    let ground = surface_m(&region.grid, x, z);
    let camera_dir = region.frame.local_to_dir(x, z);
    // A late continental pass refreshes the same era around the fly. Reuse the
    // snapshot transition so the camera keeps its heading and height above the new surface.
    if refresh {
        return Some(TimeChange {
            to: snapshot,
            carried: Some(camera_dir),
            agl_m: fly.pos_m.y as f32 - ground,
        });
    }
    let on_crust = || {
        let g = globe?;
        let ranker = SurfaceRanker::new(&g.timeline, &g.crust, snapshot, |slot| {
            frames.and_then(|f| f.peek(slot))
        });
        if ranker.is_none() && !geographic(&g.timeline, snapshot) {
            debug!(
                snapshot_years = snapshot.0,
                "the snapshot's frames are not cached; overlaps carry with the lowest plate ID"
            );
        }
        carry_crust_position(&g.timeline, &g.crust, camera_dir, snapshot, time, |c| {
            ranker
                .as_ref()
                .and_then(|r| r.rank(&g.crust, c, camera_dir))
        })
    };
    let carried = match below {
        Some(below) => below.carried(camera_dir, time, on_crust),
        None => on_crust(),
    };
    Some(TimeChange {
        to: time,
        carried,
        agl_m: fly.pos_m.y as f32 - ground,
    })
}

/// The two flies, and the chase state their placements reset.
#[derive(SystemParam)]
struct Flies<'w> {
    intent: ResMut<'w, FlightIntent>,
    throttles: crate::flight_input::ThrottleControl<'w>,
    /// Both flies; each placement goes through it, so the HUD's speed meter skips the jump.
    placer: FlyPlacer<'w>,
    look: ResMut<'w, GlobeLook>,
    fly_chase: Option<ResMut<'w, FlyChase>>,
    globe_chase: Option<ResMut<'w, GlobeChase>>,
    clearance: ResMut<'w, PlacementClearance>,
}

/// Only the latest hop can turn the fly back. Older jobs can finish while retargeting.
#[derive(Resource, Default)]
struct HopRequest(Option<RequestId>);

/// Domain event: the navigation phase changed kind (a dive began, the views swapped, a hop
/// started...). Logged by its registration (spec §20), not by hand.
#[derive(Message, Copy, Clone, Debug, PartialEq)]
pub struct NavPhaseChanged {
    pub from: NavPhase,
    pub to: NavPhase,
}

/// What navigation writes.
#[derive(SystemParam)]
struct NavWriters<'w> {
    requests: MessageWriter<'w, RegionRequested>,
    phases: MessageWriter<'w, NavPhaseChanged>,
    hop: ResMut<'w, HopRequest>,
    left: MessageWriter<'w, RegionLeaveRequested>,
    cancels: MessageWriter<'w, RegionPreloadCancelRequested>,
    swaps: MessageWriter<'w, RegionSwapRequested>,
    events: MessageWriter<'w, events::NavigationEvent>,
    terrain: ResMut<'w, TerrainSettings>,
    large_budget: Option<ResMut<'w, LargeGenBudget>>,
    outlook: Option<ResMut<'w, crate::region::early::FlightOutlook>>,
    cloud: ResMut<'w, CloudDensity>,
}

/// While present, a recovered water fit does not rebuild the region at its own date: a
/// scripted run (the region bench) measures one terrain build for its whole path. The run
/// inserts it and removes it once it has its summary.
#[derive(Resource, Default)]
pub struct HoldWaterRefresh;

/// What navigation reads of the region and the globe.
#[derive(SystemParam)]
struct NavWorld<'w> {
    hold_water_refresh: Option<Res<'w, HoldWaterRefresh>>,
    hydro: Option<Res<'w, crate::hydro::HydroCache>>,
    hydro_settings: Option<Res<'w, crate::hydro::HydroSettings>>,
    provenance: Option<Res<'w, crate::region::RegionProvenance>>,
    held_camera: Option<Res<'w, HeldCamera>>,
    dive: Option<Res<'w, DiveState>>,
    open_years: Res<'w, OpenYears>,
    water_tables: Res<'w, WaterTables>,
    resume: Option<Res<'w, ResumeDescent>>,
    region_state: Res<'w, State<RegionState>>,
    globe: Option<Res<'w, GlobeData>>,
    region: Option<Res<'w, ActiveRegion>>,
    frames: Option<Res<'w, FrameCache>>,
    /// The terrain on screen: during a snapshot change (or a climb out of one) it can still be
    /// the old region after `ActiveRegion` became the new one, and the fly's local position is
    /// in its frame.
    scene: Option<Res<'w, DrawnRegion>>,
    /// A neighbour ready for a hop.
    pending: Option<Res<'w, PendingRegion>>,
    /// The regions the worker keeps made around the one shown.
    kept: Option<Res<'w, crate::region::early::KeptRegions>>,
    /// What the region in flight is at.
    doing: Option<Res<'w, crate::region::RegionDoing>>,
}

impl NavWorld<'_> {
    /// Whether the fly is under the water, or on its way: a hop and a climb to the globe wait
    /// until it is back in the air.
    fn diving(&self) -> bool {
        self.dive.as_ref().is_some_and(|d| d.holds_navigation())
    }

    /// Whether the time shown is held after `phase`: during a transition, and while the fly goes
    /// under the water or comes up.
    fn holds_time(&self, phase: &NavPhase) -> bool {
        phase.holds_time() || self.dive.as_ref().is_some_and(|d| d.dive.crossing())
    }

    /// Whether the fly stays in the region it is in: for a held camera, and under the water but
    /// for `change`, another year.
    fn stays_put(&self, phase: &NavPhase, change: Option<&TimeChange>) -> bool {
        let swims_on = self.diving() && phase.is_flying() && change.is_none();
        self.held_camera.is_some() || swims_on
    }

    /// `slider` without a waiting year that is closed to the nymph.
    fn only_open(&self, slider: SliderHold) -> SliderHold {
        SliderHold {
            queued: slider.queued.filter(|to| self.open_years.0.open(*to)),
            ..slider
        }
    }

    /// The nymph's water, for a time change under it.
    fn below(&self) -> Option<Below<'_>> {
        let swims = self.dive.as_ref().is_some_and(|d| d.swims());
        swims.then_some(Below {
            years: &self.open_years.0,
            tables: &self.water_tables,
        })
    }

    fn water_observation(&self, time: YearsBp) -> timefly_flow::navigate::WaterObservation {
        let generated = self
            .provenance
            .as_ref()
            .map(|p| (p.spec, p.hydrology.clone()));
        timefly_flow::navigate::WaterObservation {
            active: self.region.as_ref().map(|r| r.grid.spec),
            ready: generated.as_ref().is_some_and(|(spec, _)| {
                self.hydro.as_ref().is_some_and(|c| {
                    matches!(c.status(spec.snapshot), crate::hydro::HydroStatus::Ready(_))
                })
            }),
            generated,
            enabled: self.hydro_settings.as_ref().is_some_and(|s| s.enabled),
            held: self.hold_water_refresh.is_some(),
            time,
        }
    }
}

/// The fly's velocity from its last position (none on a still frame, or past what placement
/// moves it: a jump, not flight).
fn measured_velocity(last: Option<Vec2>, xz: Vec2, dt_s: f32) -> Vec2 {
    match last {
        Some(last) if dt_s > 0.0 => Some((xz - last) / dt_s),
        _ => None,
    }
    .filter(|v| v.length() <= PLACEMENT_MPS)
    .unwrap_or(Vec2::ZERO)
}

/// Where the fly heads: along its flight, or where it faces if it hardly moves.
fn heading(velocity_mps: Vec2, yaw: f32) -> Vec2 {
    const HOVERS_MPS: f32 = 1.0;
    if velocity_mps.length() > HOVERS_MPS {
        return velocity_mps;
    }
    let (s, c) = yaw.sin_cos();
    Vec2::new(-s, -c)
}

/// When generation started, while the region is generating.
fn generating_since(state: RegionState, since: Option<f64>, now_s: f64) -> Option<f64> {
    match (state, since) {
        (RegionState::Generating, None) => Some(now_s),
        (RegionState::Generating, since) => since,
        _ => None,
    }
}

/// Whether the fly climbs to the globe now that the player asks for it (`leave`) or did under the
/// water: the climb waits there until the fly is back in the air.
fn climbs_away(nav: &mut Navigation, leave: bool, diving: bool) -> bool {
    let leaves = leave || nav.leaves_water;
    nav.leaves_water = leaves && nav.phase.is_flying() && diving;
    leaves && !nav.leaves_water
}

/// What brought about the hold of `phase`, entered from `before`; `held` is what the last frame
/// named. Keeps the original region's age (`snapshot`) through the swap. A queued slider pick
/// belongs to the next trip, and a dive remains a descent even if it snaps the slider. `refresh`
/// is a region redrawn for its late water.
fn reconstruction_motion(
    before: NavPhase,
    phase: NavPhase,
    refresh: bool,
    snapshot: Option<YearsBp>,
    held: ReconstructionMotion,
) -> ReconstructionMotion {
    match (before, phase) {
        (_, NavPhase::Diving { .. }) => ReconstructionMotion::Dive,
        (NavPhase::Flying, NavPhase::ChangingSnapshot { .. }) if refresh => {
            ReconstructionMotion::LateWater
        }
        (NavPhase::Flying, NavPhase::ChangingSnapshot { .. }) => snapshot.map_or(
            ReconstructionMotion::SameEra,
            ReconstructionMotion::TimeTravelFrom,
        ),
        (_, NavPhase::ChangingSnapshot { .. }) => held,
        (_, NavPhase::Hopping { .. }) => ReconstructionMotion::Hop,
        _ => ReconstructionMotion::SameEra,
    }
}

/// Gathers input, events and the region; decides with [`step_nav`]; applies the actions and
/// the phase's view (which camera, the cloud, the caption).
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn navigate(
    mut nav: ResMut<Navigation>,
    real: Res<Time<Real>>,
    clock: Res<LoadClock>,
    world: NavWorld,
    mut events: (
        MessageReader<RegionEntered>,
        MessageReader<RegionGenerated>,
        MessageReader<RegionSnapshotChanged>,
        MessageReader<RegionOutcome>,
    ),
    mut time: GlobeTimeWriter,
    mut flies: Flies,
    mut out: NavWriters,
    mut trace: Option<ResMut<crate::application::simulation::SimulationTrace>>,
    mut notices: ResMut<NavigationNotices>,
) {
    let now_s = real.elapsed_secs_f64();
    let dt_s = real.delta_secs();
    let state = *world.region_state.get();
    let region = world.region.as_deref();
    // The terrain drawn, which the fly's local position is in.
    let shown_grid = world
        .scene
        .as_deref()
        .map(|s| &s.grid)
        .or(region.map(|r| &r.grid));
    let shown_frame = shown_grid.map(|g| g.spec.frame());
    let p = flies.placer.fly().pos_m;
    let ground_m = shown_grid.map_or(0.0, |g| surface_m(g, p.x, p.z));

    // The slider waits during a transition: a change since last frame is queued and put back.
    // It waits for the fly to be under the water, or back in the air, too.
    let holding = world.holds_time(&nav.phase);
    let waiting = world.only_open(nav.slider);
    let (held, slider) = hold_slider(holding, time.years(), waiting);
    if let Some(trace) = trace.as_deref_mut() {
        trace.time(holding, time.years(), waiting, (held, slider));
    }
    time.set(held, TimeChangeCause::Held);
    nav.slider = slider;

    // Gather.
    // The last region entered, and whether it fell back.
    // A resumed descent holds the entry until the cloud is opaque ([`resume_entry`]).
    let resuming = world.resume.is_some() && nav.phase == NavPhase::Globe;
    let (entered_fallback, held_entry) = resume_entry(
        events
            .0
            .read()
            .last()
            .map(|e| e.fallback)
            .or(nav.held_entry),
        resuming,
        nav.density,
    );
    nav.held_entry = held_entry;
    if resuming && nav.approach.is_some() {
        // The descent's own region request superseded the approach's.
        nav.approach = None;
    }
    let entered = entered_fallback.is_some();
    let generated = events.1.read().last().copied();
    let changed = events.2.read().count() > 0;
    let flight = *flies.placer.globe();
    let pending = world.pending.as_deref().and_then(|p| p.region.as_ref());
    // Navigation's rules run in f32: hops and fades need no finer than centimetres.
    let xz = p.xz().as_vec2();
    let measured = measured_velocity(nav.last_fly_m, xz, dt_s);
    // Held at the field's edge (`FlyControls::confined`), the fly does not move out of it: what
    // the player asks for counts there on that axis, so pressing out of the edge, straight or at
    // an angle (sliding along it), still starts a hop.
    let wish = wish_mps(
        &flies.intent.movement,
        flies.placer.fly().yaw,
        p.y as f32 - ground_m,
    );
    let velocity = velocity_at_edges(xz, measured, wish);
    let vertical = flies.intent.movement.move_local.y
        + flies
            .intent
            .scroll_move_at(chase_look_pitch_deg(flies.placer.fly().pitch))
            .1;
    let water = world.water_observation(time.years());
    let refresh = water.refresh(nav.phase) && !world.diving();
    let climb_key = climbs_away(&mut nav, flies.intent.leave, world.diving());
    let time_change = gather_time_change(
        &nav.phase,
        time.years(),
        region,
        flies.placer.fly(),
        (world.globe.as_deref(), world.frames.as_deref()),
        world.below(),
        refresh,
    );
    let inputs = NavInputs {
        now_s,
        load_s: clock.elapsed_s,
        dt_s,
        region_state: state.into(),
        time: time.years(),
        climb_key,
        entered,
        generated: generated.map(|g| (g.spec.center, g.spec.snapshot)),
        region_centre: region.map(|r| r.frame.center),
        region_snapshot: region.map(|r| r.grid.spec.snapshot),
        held_camera: world.stays_put(&nav.phase, time_change.as_ref()),
        time_change,
        globe_altitude_km: flight.altitude_km,
        globe_dir: RenderDir(flight.dir),
        globe_heading: flight.heading,
        globe_dive: globe_dive(
            nav.phase,
            state,
            &flight,
            flies.look.offset_deg,
            &flies.intent,
        ),
        approach: nav.approach,
        region_height_m: flies.placer.fly().pos_m.y as f32,
        shown_density: nav.density,
        region_ground_m: ground_m,
        region_pos_m: xz,
        region_vel_mps: velocity,
        neighbour: pending.map(|r| (r.frame.center, r.grid.spec.snapshot)),
        made: world
            .kept
            .as_deref()
            .map(|k| k.centres())
            .unwrap_or_default(),
        preload_failed: events.3.read().any(|event| {
            Some(event.id) == out.hop.0 && !matches!(event.result, RegionResult::Preloaded(_))
        }),
        vertical_held: vertical != 0.0,
        descending: vertical < 0.0,
        time_queued: nav.slider.queued.is_some(),
        fields_settling: world
            .scene
            .as_deref()
            .is_some_and(|scene| scene.holds_cloud),
        resuming: world.resume.is_some(),
        region_fly: shown_frame.map(|frame| {
            fly_on_globe(
                &frame,
                flies.placer.fly().pos_m.x,
                flies.placer.fly().pos_m.z,
                flies.placer.fly().yaw,
            )
        }),
    };
    nav.generating_since = generating_since(state, nav.generating_since, now_s);
    // A region that appeared: entered (a hop's swap included, whose `RegionGenerated` came at
    // the preload) or changed snapshot.
    let appeared =
        entered_fallback.or_else(|| changed.then(|| generated.is_some_and(|g| g.fallback)));
    nav.fallback_since = fallback_since(nav.fallback_since, appeared, now_s);

    // Decide.
    let before = nav.phase;
    let (phase, actions) = step_nav(before, &inputs);
    if let Some(trace) = trace.as_deref_mut() {
        trace.navigation(before, inputs, phase, &actions);
    }

    // Apply.
    let ease = Ease { dt_s, ground_m };
    for action in &actions {
        nav.approach = approach_after(nav.approach, action, clock.elapsed_s);
    }
    let arrival = world.resume.as_deref().map(|d| d.arrival);
    for action in actions {
        apply_action(
            action, ease, region, pending, arrival, &mut time, &mut flies, &mut out,
        );
    }
    if std::mem::discriminant(&phase) != std::mem::discriminant(&before) {
        out.phases.write(NavPhaseChanged {
            from: before,
            to: phase,
        });
    }
    nav.phase = phase;
    // Entering a transition holds the time it starts at; leaving one applies a queued change.
    let holding = world.holds_time(&phase);
    let (shown_time, slider) = hold_slider(holding, time.years(), nav.slider);
    let hold = timefly_flow::navigate::hold_terrain(phase);
    if let Some(mut trace) = trace {
        trace.terrain(before, water, refresh, phase, hold);
        trace.time(holding, time.years(), nav.slider, (shown_time, slider));
    }
    time.set(shown_time, TimeChangeCause::Held);
    nav.slider = slider;

    let shown = phase.region_shown();
    if out.terrain.visible != shown {
        out.terrain.visible = shown;
    }
    if out.terrain.hold_swap != hold {
        out.terrain.hold_swap = hold;
    }
    // The cloud from the state after the actions: a swap frame is judged in the new world.
    let after = NavInputs {
        globe_altitude_km: flies.placer.globe().altitude_km,
        region_height_m: flies.placer.fly().pos_m.y as f32,
        ..inputs
    };
    let density = phase.cloud_density(&after);
    out.cloud.raise(density);
    let fly_xz = flies.placer.fly().pos_m.xz().as_vec2();
    if nav.last_fly_m != Some(fly_xz) {
        nav.last_fly_m = Some(fly_xz);
    }
    if nav.density != density {
        nav.density = density;
    }
    let large = phase.allows_large_gen_budget(&after);
    if let Some(mut budget) = out.large_budget.take()
        && budget.0 != large
    {
        budget.0 = large;
    }
    if let Some(mut outlook) = out.outlook.take() {
        let free = phase == NavPhase::Flying && !world.diving();
        outlook.0 = free.then(|| (xz, heading(velocity, flies.placer.fly().yaw)));
    }
    let climbing = matches!(phase, NavPhase::Climbing { .. });
    // A region generating, or a hop held at full cover for its neighbour (design §6 "Holding":
    // a neighbour's job never enters `RegionState::Generating`).
    // A long hold inside the opaque cloud names the age being built, in place of the caption.
    let building = reconstruct_age(&phase, nav.density, time.years());
    let since = reconstruct_since(nav.reconstruct_since, building.is_some(), now_s);
    if nav.reconstruct_since != since {
        nav.reconstruct_since = since;
    }
    let show_reconstruct = !climbing && line_shown(since, now_s, phase.hop_hold_s());
    // A hop's hold shows its own line ([`line_shown`]), never "Descending...".
    // A resumed descent names the place it descends to, from the caption's delay.
    let resume_caption = world
        .resume
        .as_deref()
        .filter(|_| phase == NavPhase::Globe)
        .map(|d| (d.elapsed_s, d.caption_text()));
    // Nor does a snapshot change descend: its fly stays where it is.
    let changing = matches!(phase, NavPhase::ChangingSnapshot { .. });
    let show_caption = !climbing
        && !changing
        && !show_reconstruct
        && caption_shown(
            nav.generating_since
                .map(|since| now_s - since)
                .or(resume_caption.map(|(elapsed_s, _)| elapsed_s)),
            None,
        );
    let show_notice = fallback_notice_shown(nav.fallback_since, now_s, shown && !climbing);
    let motion = reconstruction_motion(
        before,
        phase,
        refresh,
        inputs.region_snapshot,
        notices.motion,
    );
    let centred = resume_held(
        show_caption,
        resume_caption.is_some(),
        world.resume.as_deref().is_some_and(ResumeDescent::overdue),
    );
    let age = building.filter(|_| show_reconstruct);
    notices.set_if_neq(NavigationNotices {
        caption: show_caption,
        notice: show_notice,
        age,
        motion,
        clouded: nav.density > 0.0,
        resuming: resume_caption.map(|(_, text)| text),
        resume_held: centred.then(|| time.years()),
        doing: world
            .doing
            .as_ref()
            .and_then(|doing| doing.0)
            .filter(|_| age.is_some() || centred),
    });
}

/// Which journey brought the player into the reconstruction cloud.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum ReconstructionMotion {
    Dive,
    TimeTravelFrom(YearsBp),
    /// A hop to the neighbouring region at the same date: its line names the land ahead
    /// ([`HOP_PHRASES`]), not an age.
    Hop,
    /// The region redrawn at its own date once its late water pass is ready
    /// ([`WATER_PHRASES`]).
    LateWater,
    #[default]
    SameEra,
}

/// The notice model navigation publishes each frame: which overlay lines show. Presentation
/// (`ui::notices`) draws it; navigation draws nothing itself.
#[derive(Resource, Default, PartialEq)]
pub struct NavigationNotices {
    /// "Descending..." ([`CAPTION_TEXT`]), or the text of `resuming`.
    pub caption: bool,
    /// "terrain detail unavailable here" ([`FALLBACK_NOTICE_TEXT`]).
    pub notice: bool,
    /// The age the reconstruction line names ([`reconstruct_text`]), while it shows.
    pub age: Option<YearsBp>,
    /// What brought the hold about; a hop's line, and late water's, name no age ([`line_phrases`]).
    pub motion: ReconstructionMotion,
    /// Whether navigation's cloud covers any of the view (its density is above zero).
    pub clouded: bool,
    /// A resumed flight or a shared view descends to its saved place: the caption that names it
    /// ([`ResumeDescent::caption_text`]).
    pub resuming: Option<&'static str>,
    /// A resumed flight has outlasted its descent's pace and still waits for its region (the
    /// descent eases on above the cloud): its line shows centred, with the hourglass at the age
    /// it descends to, held here.
    pub resume_held: Option<YearsBp>,
    /// What the region waited for is at, while a centred line shows ([`doing_text`]).
    pub doing: Option<Doing>,
}

/// Where the globe's fly, holding this frame's controls, reaches the dive and in how many
/// seconds ([`predicted_dive_point`]): only on the globe with no region, and low enough for an
/// approach.
fn globe_dive(
    phase: NavPhase,
    state: RegionState,
    flight: &GlobeFlight,
    look_offset_deg: f64,
    intent: &FlightIntent,
) -> Option<(RenderDir, f64)> {
    if phase != NavPhase::Globe
        || state != RegionState::Globe
        || flight.altitude_km > APPROACH_MAX_ALTITUDE_KM
    {
        return None;
    }
    let look_down =
        timefly_core::flight::chase::globe_view_pitches_deg(flight.altitude_km, look_offset_deg).1;
    let (input, _) = globe_input_for(intent, look_down);
    predicted_dive_point(
        *flight,
        input.forward,
        input.strafe,
        input.climb + input.scroll_climb,
        APPROACH_FORESIGHT_S,
    )
    .map(|(dir, s)| (RenderDir(dir), s))
}

/// The approach the shell keeps after `action`: an approach request starts or moves it, any
/// other request (the dive's, which adopts it, or another region's) and its cancel end it.
fn approach_after(approach: Option<Approach>, action: &NavAction, now_s: f64) -> Option<Approach> {
    match *action {
        NavAction::Request(r) if r.purpose == RequestPurpose::Approach => Some(Approach {
            centre: r.era_dir,
            snapshot: r.snapshot,
            since_s: now_s,
        }),
        NavAction::Request(_) | NavAction::CancelApproach => None,
        _ => approach,
    }
}

/// Frame time and the ground below the region fly for [`NavAction::EaseFly`].
#[derive(Copy, Clone, Debug)]
struct Ease {
    dt_s: f32,
    ground_m: f32,
}

/// Places the fly at the region's start, or where the descent to it `arrival` ends (it comes out
/// of the cloud there).
fn place_at_start(flies: &mut Flies, region: Option<&ActiveRegion>, arrival: Option<Arrival>) {
    let fly = match (arrival, region) {
        (Some(Arrival::At(fly)), _) => Some(fly),
        (Some(arrival), Some(region)) => Some(arrival.fly(&region.grid)),
        (None, Some(region)) => Some(FlyState::start(&region.grid)),
        (_, None) => None,
    };
    let placed = flies.placer.place_in_region();
    if let Some(fly) = fly {
        *placed = fly;
    }
    flies.clearance.pending = true;
    reset_fly_chase(flies);
}

/// Places the fly on the globe, heading along the surface, with the look and chase reset.
fn place_on_globe(flies: &mut Flies, dir: RenderDir, heading: DVec3, altitude_km: f64) {
    let dir = dir.0.normalize();
    let tangent = heading - dir * dir.dot(heading);
    let heading = tangent
        .try_normalize()
        .unwrap_or_else(|| GlobeFlight::start(0.0, 0.0).heading);
    *flies.placer.place_on_globe() = GlobeFlight {
        dir,
        heading,
        altitude_km,
    };
    if flies.look.offset_deg != 0.0 {
        flies.look.offset_deg = 0.0;
    }
    if let Some(chase) = flies.globe_chase.as_mut() {
        chase.reset();
    }
}

/// Applies one action. `pending` is the neighbour ready for a hop's swap; `arrival`,
/// where a descent ends in the region it enters ([`ResumeDescent::arrival`]).
#[instrument(level = "debug", skip_all, fields(?action))]
#[expect(
    clippy::too_many_arguments,
    reason = "the frame's state each action may need"
)]
fn apply_action(
    action: NavAction,
    ease: Ease,
    region: Option<&ActiveRegion>,
    pending: Option<&ActiveRegion>,
    arrival: Option<Arrival>,
    time: &mut GlobeTimeWriter,
    flies: &mut Flies,
    out: &mut NavWriters,
) {
    match action {
        NavAction::StopThrottles => {
            flies.throttles.stop();
            flies.intent.movement.move_local.y = 0.0;
            flies.intent.movement.move_local.z = 0.0;
        }
        NavAction::SnapTime(to) => {
            time.set(to, TimeChangeCause::Snap);
        }
        NavAction::Request(request) => {
            out.requests.write(request.into());
        }
        NavAction::Leave | NavAction::CancelRequest => {
            out.left.write(RegionLeaveRequested);
        }
        NavAction::PlaceAtStart => place_at_start(flies, region, arrival),
        NavAction::PlaceAfterChange { agl_m } => {
            if let Some(region) = region {
                let ground = surface_m(&region.grid, 0.0, 0.0);
                let y = f64::from((ground + agl_m).min(CAMERA_CEILING_M)).max(fly_floor_m(
                    Some(region),
                    0.0,
                    0.0,
                    ground,
                ));
                flies.placer.place_in_region().pos_m = DVec3::new(0.0, y, 0.0);
            } else {
                flies.placer.place_in_region();
            }
            flies.clearance.pending = true;
        }
        NavAction::PlaceInRegion {
            yaw,
            height_m,
            pos_m,
        } => {
            let pitch = if f64::from(height_m)
                >= timefly_core::flight::altitudes::CHASE_OVERHEAD_MIN_AGL_M
            {
                pitch_for_look_deg(timefly_core::flight::chase::CHASE_OVERHEAD_DEG).to_radians()
            } else {
                FlyState::default().pitch
            };
            *flies.placer.place_in_region() = FlyState {
                pos_m: DVec3::new(f64::from(pos_m.x), f64::from(height_m), f64::from(pos_m.y)),
                yaw,
                pitch,
                ..default()
            };
            flies.clearance.pending = true;
            reset_fly_chase(flies);
        }
        NavAction::PlaceOnGlobe {
            dir,
            heading,
            altitude_km,
        } => place_on_globe(flies, dir, heading, altitude_km),
        NavAction::EaseFly { vertical_mps } => {
            let p = flies.placer.fly().pos_m;
            let y = (p.y + f64::from(vertical_mps * ease.dt_s))
                .min(f64::from(CAMERA_CEILING_M))
                .max(fly_floor_m(region, p.x, p.z, ease.ground_m));
            if y != p.y {
                flies.placer.fly_mut().pos_m.y = y;
            }
        }
        NavAction::SetGlobeAltitude { altitude_km } => {
            flies.placer.globe_mut().altitude_km = altitude_km;
        }
        NavAction::Preload(era_dir) => {
            if let Some(region) = region {
                let id = out.requests.write(RegionRequested {
                    era_dir,
                    snapshot: region.grid.spec.snapshot,
                    purpose: RequestPurpose::Neighbour,
                });
                out.hop.0 = Some(RequestId(id.id));
            }
        }
        NavAction::CancelPreload => {
            out.hop.0 = None;
            out.cancels.write(RegionPreloadCancelRequested);
        }
        NavAction::CancelApproach => {
            out.cancels.write(RegionPreloadCancelRequested);
        }
        NavAction::LiftTo { height_m } => {
            let p = flies.placer.fly().pos_m;
            let y = f64::from(height_m.min(CAMERA_CEILING_M)).max(fly_floor_m(
                region,
                p.x,
                p.z,
                ease.ground_m,
            ));
            if y != flies.placer.fly().pos_m.y {
                flies.placer.fly_mut().pos_m.y = y;
            }
        }
        NavAction::SwapToNeighbour => {
            let (Some(old), Some(new)) = (region, pending) else {
                out.events.write(events::NavigationEvent::SwapIgnored);
                return;
            };
            flies.throttles.cross_clouds();
            flies.intent.movement.move_local.z = -flies.throttles.cruise();
            flies.intent.movement.move_local.y = 0.0;
            let p = flies.placer.fly().pos_m;
            let (q, yaw) = carry_pose(&old.frame, &new.frame, p, flies.placer.fly().yaw);
            let ground = surface_m(&new.grid, q.x, q.z);
            let y = (f64::from(ground) + (p.y - f64::from(ease.ground_m)))
                .min(f64::from(CAMERA_CEILING_M))
                .max(f64::from(ground + NAV_FLOOR_M));
            let fly = flies.placer.place_in_region();
            fly.pos_m = DVec3::new(q.x, y, q.z);
            fly.yaw = yaw;
            flies.clearance.pending = true;
            reset_fly_chase(flies);
            out.swaps.write(RegionSwapRequested);
            out.events.write(events::NavigationEvent::Swapped {
                from: old.grid.spec.center,
                to: new.grid.spec.center,
                x_m: q.x,
                z_m: q.z,
            });
        }
        NavAction::ReturnToAgl { agl_m } => {
            let p = flies.placer.fly().pos_m;
            let y = p.y;
            let agl = y - f64::from(ease.ground_m);
            let to = (y + return_step_m(agl, f64::from(agl_m), f64::from(ease.dt_s)))
                .min(f64::from(CAMERA_CEILING_M))
                .max(fly_floor_m(region, p.x, p.z, ease.ground_m));
            if to != y {
                flies.placer.fly_mut().pos_m.y = to;
            }
        }
        NavAction::TurnBack { pos_m, yaw } => {
            let fly = flies.placer.place_in_region();
            fly.pos_m.x = f64::from(pos_m.x);
            fly.pos_m.z = f64::from(pos_m.y);
            // Facing into the field along the hop's axis (not `yaw + π`: a fly already facing in,
            // or along the edge, would face out).
            fly.yaw = yaw;
            if let Some(region) = region {
                let ground = surface_m(&region.grid, f64::from(pos_m.x), f64::from(pos_m.y));
                fly.pos_m.y = fly.pos_m.y.max(f64::from(ground + NAV_FLOOR_M));
            }
            flies.clearance.pending = true;
            reset_fly_chase(flies);
            out.events.write(events::NavigationEvent::TurnedBack {
                x_m: pos_m.x,
                z_m: pos_m.y,
            });
        }
        NavAction::PlaceInside { pos_m } => {
            let fly = flies.placer.place_in_region();
            fly.pos_m.x = f64::from(pos_m.x);
            fly.pos_m.z = f64::from(pos_m.y);
            if let Some(region) = region {
                let ground = surface_m(&region.grid, f64::from(pos_m.x), f64::from(pos_m.y));
                fly.pos_m.y = fly.pos_m.y.max(f64::from(ground + NAV_FLOOR_M));
            }
            flies.clearance.pending = true;
            reset_fly_chase(flies);
            out.events
                .write(events::NavigationEvent::TurnedBackInCloud {
                    x_m: pos_m.x,
                    z_m: pos_m.y,
                });
        }
    }
}

/// The horizontal velocity (m/s, `(x, z)`) the player asks of the region's fly heading `yaw`,
/// `agl_m` above the ground: as [`crate::fly_camera::fly_step`] would move it, unheld.
fn wish_mps(keys: &crate::fly_camera::KeyInput, yaw: f32, agl_m: f32) -> Vec2 {
    let m = crate::flight_input::clamp_axes(keys.move_local);
    let world = Quat::from_rotation_y(yaw) * Vec3::new(m.x, 0.0, m.z);
    let dir = Vec2::new(world.x, world.z).normalize_or_zero();
    dir * fly_speed(agl_m) * m.x.abs().max(m.z.abs())
}

/// The fly's own floor at region-local `(x, z)` for navigation's moves of it (review fix
/// round 1): the drawn surface the fly steps over ([`flight_surface_m`]: the drawn ground with
/// its detail relief, or the water) plus [`FLY_CLEARANCE_M`]; over `ground_m` (the blended
/// surface) with no region.
fn fly_floor_m(region: Option<&ActiveRegion>, x: f64, z: f64, ground_m: f32) -> f64 {
    let surface = region.map_or(f64::from(ground_m), |r| {
        flight_surface_m(&r.grid, &timefly_core::terrain::LodSettings::region(), x, z)
    });
    surface + f64::from(FLY_CLEARANCE_M)
}

/// The surface navigation reckons the region's fly's height over (pre-merge check, M4 Task 11):
/// the one the fly flies over and is floored on ([`flight_surface_m`]: LOD 0's drawn ground
/// with its detail relief, or the water), so a height kept or returned to (a snapshot change's,
/// a hop's) means the same over relief as the fly's own floor does, and a hop's return can
/// arrive at a height its floor allows.
fn surface_m(grid: &timefly_core::region::grid::RegionGrid, x: f64, z: f64) -> f32 {
    flight_surface_m(grid, &timefly_core::terrain::LodSettings::region(), x, z) as f32
}

/// Resets the region chase camera's smoothing, so it starts at the new pose.
fn reset_fly_chase(flies: &mut Flies) {
    if let Some(chase) = flies.fly_chase.as_mut() {
        chase.reset();
    }
}

mod doing;
mod events;
#[cfg(test)]
mod tests;
pub mod water_years;
