//! Captions from the chronology (M5 plan, D5; Task 6): one centred line in the lower third, in
//! the narrative serif, naming what happened at the place below the fly.
//!
//! The choice is the core's [`caption_step`]; this plugin is the shell. Each frame it gathers:
//!
//! - **The point and age** from [`FlyPlace`]: the ground below the fly and the era shown (the
//!   region's snapshot in a region, the globe's time on the globe). No place, no captions.
//! - **The stay count**, which goes up on every `RegionEntered` (a dive's arrival and a hop's
//!   swap) and `RegionLeft`.
//! - **The centred line**: while "Descending…" or the reconstruction line shows, or the cloud is
//!   up, captions wait ([`NavigationNotices`]).
//!
//! It then fades the text node: in over [`CAPTION_FADE_IN_S`], held for [`CAPTION_HOLD_S`], out
//! over [`CAPTION_FADE_OUT_S`] ([`caption_alpha`]), on the [`LoadClock`].
//!
//! The place's own names show on the globe and in regions ([`PlaceNames`]). The line shows the most
//! local one, the landmark that the fly is near or the town, while there is no chronology caption.
//! The wider ones, its states, go under the time slider (`super::wider_names`; Tony, 25 December
//! 2026). An occupation's earlier occupiers follow on lines of their own, oldest first, smaller and
//! dimmer (Tony, 17 December 2026). The block sits right above the key strip and grows upward,
//! beside the HUD's column where that reaches it
//! ([`place_caption`]).

use bevy::prelude::*;
use timefly_core::culture::{
    CAPTION_FADE_IN_S, CAPTION_FADE_OUT_S, CAPTION_HOLD_S, CAPTION_OPACITY, CAPTION_TOTAL_S,
    CaptionChange, CaptionInput, CaptionState, Chronology, Regions, caption_step,
};
use timefly_core::deep_time::{StopCatalog, YearsBp};
use timefly_core::geo::latlon_to_geo;

use super::fps::CornerReadout;
pub(super) use super::hud_layout::CAPTION_GAP_PX;
pub use super::hud_layout::CaptionLine;
use super::hud_layout::{ClimbButton, HudRow, SoundButton, SoundPanel, laid_rect};
use super::notices::{DescendingCaption, ReconstructLine};
use super::position::{FlyPlace, ShotWorld};
use super::{GUTTER_PX, TEXT_COLOR};
use crate::clock::{LoadClock, add_load_clock};
use crate::navigation::NavigationNotices;
use crate::region::{RegionEntered, RegionLeft};
use crate::scene::fonts::FontRole;

/// The caption's font size (px): a little under the dive line's 24.
pub const CAPTION_FONT_PX: f32 = 22.0;
/// Where the line sits: this far down the window, in the lower third, above the key strip.
pub const CAPTION_TOP_PERCENT: f32 = 70.0;
/// The geographic line's font size (px).
const GEOGRAPHIC_FONT_PX: f32 = 16.0;
/// The earlier occupiers' lines, against the geographic line.
const HISTORY_SCALE: f32 = 0.8;
const HISTORY_ALPHA: f32 = 0.7;
/// Between the line and what is beside, above or below it (px).
/// What stays clear in the middle, between the line and what is at the top: on a screen too low for
/// that the line goes (owner, 2026-12-25: "always ... some uncluttered space in the center").
const CLEAR_PX: f32 = 48.0;
/// The least width (px) that the line is centred in, beside the HUD's column.
const CENTRED_WIDTH_PX: f32 = 240.0;
/// Between a place's names, as the survey's lines have it.
pub(super) const NAME_SEPARATOR: &str = " · ";
/// How often (s) a settlement is looked for under a moving fly.
const NAME_EVERY_S: f64 = 0.5;

/// The caption's opacity `elapsed_s` after it started: fading in, held at [`CAPTION_OPACITY`],
/// fading out, then 0.
pub fn caption_alpha(elapsed_s: f64) -> f32 {
    let t = elapsed_s.max(0.0);
    let strength = if t < CAPTION_FADE_IN_S {
        t / CAPTION_FADE_IN_S
    } else if t < CAPTION_FADE_IN_S + CAPTION_HOLD_S {
        1.0
    } else {
        (1.0 - (t - CAPTION_FADE_IN_S - CAPTION_HOLD_S) / CAPTION_FADE_OUT_S).max(0.0)
    };
    CAPTION_OPACITY * strength as f32
}

/// The caption line's text.
#[derive(Component)]
pub struct CaptionLineText;

/// The earlier occupiers below the geographic line, one per line.
#[derive(Component)]
pub struct CaptionHistoryText;

/// What the caption shell keeps: the core's state, the stay count, and the caption showing
/// (its text and start time).
#[derive(Resource, Clone, Debug, Default)]
pub struct Captions {
    pub state: Option<CaptionState>,
    pub stay: u32,
    pub showing: Option<(String, f64)>,
    /// What the place was, but for where, when a caption was last looked for, and when that was.
    looked: Option<(Looked, f64)>,
    /// Whether the line names the place rather than an event.
    geographic: bool,
    /// Whether a centred line or the cloud is up.
    pub(super) busy: bool,
    /// Whether the line shows the place's names over anything else, one being tapped.
    pub(super) tapped: bool,
    /// Whether the screen is too low for the place's name above the slider.
    pub(super) no_room: bool,
}

/// The landmark the fly is near, the town under it and the states that is in, the most local
/// first: `Colosseum`, `Rome`, `Lazio`, `Italy`.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct PlaceNames(pub(super) Vec<String>);

/// What the caption line shows of them: `Colosseum`.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct PlaceLine(pub(super) String);

/// The age, the stay, whether a centred line is up, and the world.
type Looked = (u64, u32, bool, ShotWorld);

/// How often (s) a place where nothing shows is asked for a caption: the search goes through every
/// landmark, wall and canal, and a fly takes minutes to cross a region.
const LOOK_EVERY_S: f64 = 0.25;

impl Captions {
    /// Whether to look for a caption now: always when more than the position has changed.
    fn looks(&mut self, now: Looked, now_s: f64) -> bool {
        let waits = self.showing.is_none()
            && self.looked.is_some_and(|(then, at)| {
                then == now && (0.0..LOOK_EVERY_S).contains(&(now_s - at))
            });
        if !waits {
            self.looked = Some((now, now_s));
        }
        !waits
    }
}

pub struct CaptionUiPlugin;

impl Plugin for CaptionUiPlugin {
    #[tracing::instrument(name = "CaptionUiPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        add_load_clock(app);
        super::wider_names::install(app);
        app.add_message::<RegionEntered>()
            .add_message::<RegionLeft>()
            .init_resource::<Captions>()
            .init_resource::<PlaceNames>()
            .init_resource::<PlaceLine>()
            .init_resource::<FlyPlace>()
            .add_systems(Startup, spawn_caption)
            // After the worlds write the fly's place (`Update`).
            .add_systems(
                PostUpdate,
                (
                    name_the_place,
                    super::wider_names::show_wider_names,
                    update_caption,
                    place_caption,
                )
                    .chain()
                    .after(crate::globe::political::PoliticalCaptionUpdate),
            );
    }
}

/// The box round the place's names, as round the HUD's other lines.
fn names_node(display: Display) -> Node {
    Node {
        display,
        padding: UiRect::horizontal(px(8)),
        border_radius: BorderRadius::all(px(6)),
        ..default()
    }
}

fn spawn_caption(mut commands: Commands) {
    commands
        .spawn((
            Name::new("Caption line"),
            CaptionLine,
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: percent(CAPTION_TOP_PERCENT),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                // The last occupiers go where there is no room for them.
                overflow: Overflow::clip_y(),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|line| {
            line.spawn((
                CaptionLineText,
                names_node(Display::Flex),
                BackgroundColor(Color::NONE),
                Text::new(""),
                FontRole::Narrative.text_font(CAPTION_FONT_PX),
                TextLayout::justify(Justify::Center),
                TextColor(TEXT_COLOR.with_alpha(0.0)),
                Pickable::IGNORE,
            ));
            line.spawn((
                CaptionHistoryText,
                names_node(Display::None),
                BackgroundColor(super::HUD_READOUT_COLOR),
                Text::new(""),
                crate::scene::fonts::map_font(GEOGRAPHIC_FONT_PX * HISTORY_SCALE),
                TextLayout::justify(Justify::Center),
                TextColor(TEXT_COLOR.with_alpha(HISTORY_ALPHA)),
                Pickable::IGNORE,
            ));
        });
}

/// The chronology's line: at its place in the lower third, or above a strip that wraps past it.
/// `below` is where the strip starts.
fn caption_top(viewport: f32, below: f32, line: f32) -> f32 {
    (viewport * CAPTION_TOP_PERCENT / 100.)
        .min(below - line - CAPTION_GAP_PX)
        .max(0.)
}

type BusyLine = (
    Or<(With<DescendingCaption>, With<ReconstructLine>)>,
    Without<CaptionLine>,
    Without<CaptionHistoryText>,
);
type LineNode = (With<CaptionLine>, Without<CaptionHistoryText>);
type HistoryText = (
    With<CaptionHistoryText>,
    Without<CaptionLine>,
    Without<CaptionLineText>,
);

/// What the core needs to know of `place` to caption it.
fn caption_input<'a>(
    place: super::position::Place,
    wall: &'a crate::landmarks::wall_scene::WallData,
) -> CaptionInput<'a> {
    CaptionInput {
        chron: Chronology::shipped(),
        regions: Regions::shipped(),
        stops: StopCatalog::shipped(),
        geo: latlon_to_geo(place.lat_deg, place.lon_deg),
        age: YearsBp(place.era_years),
        stay: 0,
        in_region: place.world == ShotWorld::Region,
        centred_line_busy: false,
        now_s: 0.0,
        wall: wall.sections(),
        canals: Some(crate::region::canals::courses()),
    }
}

fn step_chronology(
    captions: &mut Captions,
    place: Option<super::position::Place>,
    busy: bool,
    now_s: f64,
    wall: &crate::landmarks::wall_scene::WallData,
) {
    if let Some(place) = place {
        let stay = captions.stay;
        if !captions.looks((place.era_years.to_bits(), stay, busy, place.world), now_s) {
            return;
        }
        let input = CaptionInput {
            stay,
            centred_line_busy: busy,
            now_s,
            ..caption_input(place, wall)
        };
        let state = captions
            .state
            .take()
            .unwrap_or_else(|| CaptionState::new(input.age, stay));
        let (change, next) = caption_step(&input, &state);
        captions.state = Some(next);
        match change {
            CaptionChange::Show(c) => captions.showing = Some((c.text, now_s)),
            CaptionChange::Cancel => captions.showing = None,
            CaptionChange::None => {}
        }
    } else {
        captions.showing = None;
    }

    if captions
        .showing
        .as_ref()
        .is_some_and(|(_, start)| now_s - start >= CAPTION_TOTAL_S)
    {
        captions.showing = None;
    }
}

fn sync_caption_history(node: &mut Node, text: &mut Text, earlier: &[String]) {
    let display = if earlier.is_empty() {
        Display::None
    } else {
        Display::Flex
    };
    if node.display != display {
        node.display = display;
    }
    if text.0.lines().ne(earlier.iter().map(String::as_str)) {
        text.0 = earlier.join("\n");
    }
}

fn sync_caption_text(
    t: &mut Text,
    color: &mut TextColor,
    font: &mut TextFont,
    back: &mut BackgroundColor,
    line: &str,
    geographic: bool,
    alpha: f32,
) {
    if geographic != (back.0 != Color::NONE) {
        *font = if geographic {
            crate::scene::fonts::map_font(GEOGRAPHIC_FONT_PX)
        } else {
            FontRole::Narrative.text_font(CAPTION_FONT_PX)
        };
        back.0 = if geographic {
            super::HUD_READOUT_COLOR
        } else {
            Color::NONE
        };
    }
    if t.0 != line {
        t.0.clear();
        t.0.push_str(line);
    }
    let want = TEXT_COLOR.with_alpha(if geographic { 1. } else { alpha });
    if color.0 != want {
        color.0 = want;
    }
}

/// Whether the fly is inside an underground metro station or a dark subway tunnel.
fn in_metro(
    underground: Option<&crate::application::view::Underground>,
    fly: Option<bevy::math::DVec3>,
) -> bool {
    let Some(u) = underground else {
        return false;
    };
    u.dark || fly.is_some_and(|p| u.stations.contains(p))
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn update_caption(
    place: Res<FlyPlace>,
    fly_eye: crate::application::flight::FlyEye,
    underground: Option<Res<crate::application::view::Underground>>,
    geography: Option<Res<crate::globe::political::FlightCaption>>,
    named: Res<PlaceLine>,
    clock: Res<LoadClock>,
    notices: Option<Res<NavigationNotices>>,
    mut entered: MessageReader<RegionEntered>,
    mut left: MessageReader<RegionLeft>,
    lines: Query<&Node, BusyLine>,
    mut captions: ResMut<Captions>,
    mut node: Query<&mut Node, LineNode>,
    mut history: Query<(&mut Node, &mut Text), HistoryText>,
    mut text: Query<
        (
            &mut Text,
            &mut TextColor,
            &mut TextFont,
            &mut BackgroundColor,
        ),
        With<CaptionLineText>,
    >,
    wall: crate::landmarks::wall_scene::WallData,
) {
    let moves = entered.read().count() + left.read().count();
    captions.stay = captions.stay.wrapping_add(moves as u32);
    let now_s = clock.elapsed_s;

    let metro = in_metro(underground.as_deref(), fly_eye.spot().map(|s| s.pos_m));
    let busy =
        notices.is_some_and(|n| n.clouded) || lines.iter().any(|n| n.display != Display::None);
    // Whose coast this is takes the big tables, which the web game's globe doesn't wait for.
    let told = place.0.filter(|_| timefly_core::packed::all_in());
    step_chronology(&mut captions, told, busy || metro, now_s, &wall);

    let alpha = captions
        .showing
        .as_ref()
        .map_or(0.0, |(_, start)| caption_alpha(now_s - start));
    let named = (!busy && place.0.is_some() && !named.0.is_empty()).then_some(named.0.as_str());
    let geographic = named.is_some() && (captions.tapped || captions.showing.is_none());
    captions.geographic = geographic;
    captions.busy = busy;
    let earlier = geography
        .as_ref()
        .filter(|_| geographic)
        .map_or(&[][..], |g| g.history.as_slice());
    let event = captions.showing.as_ref().map(|(s, _)| s.as_str());
    let line = event.filter(|_| !geographic).or(named);
    if let Ok(mut node) = node.single_mut() {
        let display = if line.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
    if let Ok((mut node, mut t)) = history.single_mut() {
        sync_caption_history(&mut node, &mut t, earlier);
    }
    if let (Ok((mut t, mut color, mut font, mut back)), Some(line)) = (text.single_mut(), line) {
        sync_caption_text(
            &mut t, &mut color, &mut font, &mut back, line, geographic, alpha,
        );
    }
}

/// Writes [`PlaceNames`]: at once when the survey's names change, and twice a second for a
/// landmark, or a settlement that the survey doesn't name.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn name_the_place(
    fly: Res<FlyPlace>,
    fly_eye: crate::application::flight::FlyEye,
    underground: Option<Res<crate::application::view::Underground>>,
    geography: Option<Res<crate::globe::political::FlightCaption>>,
    settlement: Option<Res<crate::scene::NearbySettlement>>,
    wall: crate::landmarks::wall_scene::WallData,
    clock: Res<LoadClock>,
    mut last: Local<Option<(f64, bool)>>,
    mut names: ResMut<PlaceNames>,
) {
    let now_s = clock.elapsed_s;
    let metro = in_metro(underground.as_deref(), fly_eye.spot().map(|s| s.pos_m));
    let waits = last.is_some_and(|(then, was_metro)| {
        was_metro == metro && (0.0..NAME_EVERY_S).contains(&(now_s - then))
    });
    if waits && !geography.as_ref().is_some_and(Res::is_changed) {
        return;
    }
    *last = Some((now_s, metro));
    let low = fly.0.filter(|p| p.world == ShotWorld::Region);
    let landmark = (!metro)
        .then(|| low.and_then(|place| caption_input(place, &wall).landmark()))
        .flatten();
    let settlement = || {
        low?;
        settlement.as_ref()?.0.as_deref()
    };
    let town = geography
        .as_ref()
        .and_then(|g| g.place.as_deref())
        .or_else(settlement);
    let states = geography.as_ref().map_or("", |g| g.jurisdictions.as_str());
    names.set_if_neq(PlaceNames(place_names(landmark.as_deref(), town, states)));
}

/// The `landmark`, the `town` and the `states` that is in, each name once.
fn place_names(landmark: Option<&str>, town: Option<&str>, states: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let states = states.split(NAME_SEPARATOR).filter(|name| !name.is_empty());
    for name in landmark.into_iter().chain(town).chain(states) {
        if names.iter().all(|earlier| earlier != name) {
            names.push(name.to_owned());
        }
    }
    names
}

type StripParts = (
    &'static Node,
    &'static ComputedNode,
    &'static UiGlobalTransform,
    &'static Visibility,
);
type LaidParts = (
    &'static ComputedNode,
    &'static UiGlobalTransform,
    &'static InheritedVisibility,
);
type Strip = (With<super::hud_layout::KeyStrip>, Without<CaptionLine>);
type ColumnPart = (Or<(With<HudRow>, With<ClimbButton>)>, Without<CaptionLine>);
type TopPart = (
    Or<(With<SoundButton>, With<CornerReadout>)>,
    Without<CaptionLine>,
);
type LinePlace = (
    &'static mut Node,
    &'static mut Visibility,
    &'static ComputedNode,
    &'static UiGlobalTransform,
    &'static bevy::ui::ComputedUiRenderTargetInfo,
    &'static Children,
);

/// Places the line above the key strip, between the HUD's parts as last laid out.
fn place_caption(
    mut captions: ResMut<Captions>,
    strip: Query<StripParts, Strip>,
    column: Query<LaidParts, ColumnPart>,
    top: Query<LaidParts, TopPart>,
    sliders: Query<LaidParts, (With<SoundPanel>, Without<CaptionLine>)>,
    texts: Query<&ComputedNode, Without<CaptionLine>>,
    mut line: Query<LinePlace, With<CaptionLine>>,
) {
    let Ok((mut node, mut visibility, laid, at, target, children)) = line.single_mut() else {
        return;
    };
    let screen = target.logical_size();
    if node.display == Display::None || screen.y <= 0.0 {
        return;
    }
    let below = strip.iter().find(|s| s.0.display != Display::None);
    let below = below.map(|(_, laid, at, visibility)| {
        let strip = laid_rect(laid, at);
        // The HUD's column may have taken the strip's room.
        if *visibility == Visibility::Hidden {
            strip.max.y
        } else {
            strip.min.y
        }
    });
    let below = below.filter(|y| *y > 0.0);
    let shown = |(laid, at, seen): (&ComputedNode, &UiGlobalTransform, &InheritedVisibility)| {
        Some(laid_rect(laid, at)).filter(|rect| seen.get() && !rect.is_empty())
    };

    let height = laid.size.y.max(laid.content_size.y) * laid.inverse_scale_factor;
    let (mut from, mut max_height) = match below {
        Some(below) if captions.geographic => (below - CAPTION_GAP_PX - height, auto()),
        Some(below) => {
            let height = height.max(CAPTION_FONT_PX * 1.3);
            (caption_top(screen.y, below, height), auto())
        }
        None => (screen.y * CAPTION_TOP_PERCENT / 100., auto()),
    };
    let ceiling = top.iter().filter_map(shown).map(|r| r.max.y);
    let ceiling = ceiling.fold(0.0, f32::max) + CLEAR_PX;
    let end = from + height;
    let mut hidden = false;
    if from < ceiling && captions.geographic {
        // The names stay, with as many whole lines of the occupiers as there is room for.
        let first = children.iter().find_map(|child| texts.get(child).ok());
        let names = first.map_or(height, |laid| laid.size.y * laid.inverse_scale_factor);
        let occupier = GEOGRAPHIC_FONT_PX * HISTORY_SCALE * 1.2;
        let spare = end - ceiling - names;
        let room = names + (spare / occupier).floor().max(0.0) * occupier;
        (from, max_height) = (end - room, px(room));
        // On the lowest screens there is no room for them. The names below the slider say it all.
        hidden = spare < 0.0;
    }
    if captions.geographic && captions.no_room != hidden {
        captions.no_room = hidden;
    }

    let beside = column.iter().filter_map(shown);
    let beside = beside.filter(|r| r.max.y > from && r.min.y < end);
    let left = beside.map(|r| r.max.x + CAPTION_GAP_PX);
    let left = left.fold(GUTTER_PX, f32::max);
    // Centred where it has enough room to wrap in, or needs less than there is.
    let centred = screen.x - left * 2.0;
    let parts = children.iter().filter_map(|child| texts.get(child).ok());
    let parts = parts.map(|part| part.size * part.inverse_scale_factor);
    let size = parts.fold(Vec2::ZERO, |size, laid| {
        Vec2::new(
            size.x.max(laid.x),
            if size.y > 0.0 { size.y } else { laid.y },
        )
    });
    let one_line = size.y < GEOGRAPHIC_FONT_PX * 2.0;
    let right = if centred >= CENTRED_WIDTH_PX || (one_line && size.x <= centred) {
        left
    } else {
        GUTTER_PX
    };
    let place = (px(left), px(right), px(from), max_height);
    if (node.left, node.right, node.top, node.max_height) != place {
        (node.left, node.right, node.top, node.max_height) = place;
    }
    // The volume sliders open over it.
    let line = laid_rect(laid, at);
    let covered = sliders.iter().filter_map(shown);
    let covered = covered.into_iter().any(|r| !r.intersect(line).is_empty());
    visibility.set_if_neq(if hidden || covered {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    });
}

#[cfg(test)]
mod tests;
