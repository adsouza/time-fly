//! The fly's place under the altitude (M3 Task 12): the latitude and longitude
//! (`22.87° N  71.42° E`, refreshed with the altitude, twice a second) and below it a small
//! heading-up compass rose: its top is where the fly faces, the N, E, S and W marks turn to show
//! the true directions, and its label gives the heading (`NE 47°`). Both show on the globe and
//! in regions, whichever world shows the fly ([`FlyAltitude`]).
//!
//! [`FlyPlace`] is the fly's place in one struct, also what a bug shot is named by
//! (`super::bug_shot`). It is the **era frame's** latitude and longitude: where the globe draws
//! the place at the era shown, the frame `--region LAT,LON,AGE_YEARS` and `--from-shot` take, so
//! a reading can be typed back in to return there. Today's coordinates of the ground below need
//! the plate model and do not exist for much of a deep era's crust (ocean floor subducted
//! since, era-fixed points), so the readout does not show them. Up to
//! [`GEOGRAPHIC_FRAME_MAX_YEARS`] the era frame *is* today's geographic frame and the two agree;
//! past it the readout is labelled ` (then)`, the place as it lay then.
//!
//! Nothing here allocates per frame: the texts are rebuilt into reused buffers and written only
//! when they change, and the rose's marks move only when the whole-degree heading changes.
//!
//! The `°` is an ordinary character of the UI font (`super::fonts`).

use std::time::Duration;

use bevy::prelude::*;
use timefly_core::deep_time::YearsBp;
#[cfg(test)]
use timefly_core::flight::globe::GlobeFlight;
#[cfg(test)]
use timefly_core::flight::position::compass_bearing_deg;
use timefly_core::flight::position::{
    rose_angle_deg, rose_offset, whole_degrees, write_heading_label, write_lat_lon,
};
#[cfg(test)]
use timefly_core::region::grid::RegionSpec;

use super::altitude::{HudColumn, spawn_altitude};
use super::hud_rows::{HudRow, PLACE_FONT_PX, PLACE_MAX_WIDTH};
use super::throttle::{ThrottleKind, spawn_throttle_line};
use super::{HUD_READOUT_COLOR, TEXT_COLOR, hud_readout_node};
pub use crate::application::position::*;
use crate::scene::fonts::FontRole;

#[cfg(test)]
use crate::fly_camera::chase_look_pitch_deg;

#[cfg(test)]
use crate::globe_flight::{GlobeFlightState, GlobeLook};
#[cfg(test)]
use crate::time::GlobeTime;

/// How often the latitude and longitude refresh, with the altitude.
const REFRESH: Duration = Duration::from_millis(500);
/// Decimal places of the readout (the owner's `22.87° N`).
pub const READOUT_DECIMALS: usize = 2;
/// The label after a readout in an era whose frame is not today's.
pub const THEN_LABEL: &str = " (then)";
/// The rose's box (logical pixels): a ring with the four marks just inside it.
const ROSE_PX: f32 = 46.0;
/// The marks' distance from the rose's centre.
const MARK_RADIUS_PX: f64 = 15.0;
/// Each mark's box, centred on its place.
const MARK_PX: f32 = 12.0;
/// North stands out from the other marks.
const NORTH_COLOR: Color = Color::srgb(1.0, 0.42, 0.34);

/// Appends the readout for `place` to `out`: `22.87° N  71.42° E`, labelled ` (then)` in a
/// past era's frame.
pub fn write_readout(out: &mut String, place: &Place) {
    write_frame_readout(out, place, place.in_a_past_frame());
}

fn write_frame_readout(out: &mut String, place: &Place, past: bool) {
    write_lat_lon(out, place.lat_deg, place.lon_deg, READOUT_DECIMALS);
    if past {
        out.push_str(THEN_LABEL);
    }
}

/// The place's row: a box round its text.
#[derive(Component)]
struct PositionRow;

#[derive(Component)]
pub(super) struct PositionText;

/// One line of readout text in the UI font at `font_size` in `color`.
fn readout_text(font_size: f32, color: Color) -> impl Bundle {
    (
        Text::default(),
        FontRole::Ui.text_font(font_size),
        TextColor(color),
        TextLayout::no_wrap(),
        Pickable::IGNORE,
    )
}

/// The rose's row: the rose and its label.
#[derive(Component)]
struct RoseRow;

/// One of the rose's direction marks, at its true bearing (degrees).
#[derive(Component)]
struct RoseMark(f64);

#[derive(Component)]
pub(super) struct HeadingText;

pub(super) struct PositionOverlayPlugin;

impl Plugin for PositionOverlayPlugin {
    #[tracing::instrument(name = "PositionOverlayPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        crate::application::position::install(app);
        app.add_systems(Startup, spawn_position.after(spawn_altitude))
            .add_systems(
                PostUpdate,
                (
                    update_readout.after(crate::globe::political::PoliticalCaptionUpdate),
                    update_rose,
                ),
            );
    }
}

pub(super) fn spawn_position(mut commands: Commands, column: Single<Entity, With<HudColumn>>) {
    let mark = |letter: &'static str, bearing: f64| {
        let color = if bearing == 0.0 {
            NORTH_COLOR
        } else {
            TEXT_COLOR.with_alpha(0.8)
        };
        (
            RoseMark(bearing),
            Node {
                position_type: PositionType::Absolute,
                width: px(MARK_PX),
                height: px(MARK_PX),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
            children![(
                Text::new(letter),
                FontRole::UiBold.text_font(10.0),
                TextColor(color),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            )],
        )
    };
    let readout = commands
        .spawn((
            Name::new("Position readout"),
            PositionRow,
            HudRow::Place,
            Node {
                max_width: PLACE_MAX_WIDTH,
                align_items: AlignItems::FlexStart,
                // The last lines go where there is no room for them (`super::hud_rows`).
                overflow: Overflow::clip(),
                ..hud_readout_node()
            },
            BackgroundColor(HUD_READOUT_COLOR),
            Visibility::Hidden,
            Pickable::IGNORE,
            children![(
                PositionText,
                Text::default(),
                crate::scene::fonts::map_font(PLACE_FONT_PX),
                TextColor(TEXT_COLOR),
                Pickable::IGNORE,
            )],
        ))
        .id();
    let label = commands
        .spawn((HeadingText, readout_text(13.0, TEXT_COLOR)))
        .id();
    let rose = commands
        .spawn((
            Name::new("Compass rose"),
            RoseRow,
            HudRow::Compass,
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(6),
                ..hud_readout_node()
            },
            BackgroundColor(HUD_READOUT_COLOR),
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            row.spawn((
                Node {
                    width: px(ROSE_PX),
                    height: px(ROSE_PX),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BorderColor::all(TEXT_COLOR.with_alpha(0.35)),
                BackgroundColor(super::PANEL_COLOR.with_alpha(0.35)),
                Pickable::IGNORE,
            ))
            .with_children(|rose| {
                // The fly's heading: a tick at the top, fixed.
                rose.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(ROSE_PX / 2.0 - 2.0),
                        top: px(-1),
                        width: px(2),
                        height: px(6),
                        ..default()
                    },
                    BackgroundColor(TEXT_COLOR),
                    Pickable::IGNORE,
                ));
                rose.spawn(mark("N", 0.0));
                rose.spawn(mark("E", 90.0));
                rose.spawn(mark("S", 180.0));
                rose.spawn(mark("W", 270.0));
            });
        })
        .add_child(label)
        .id();
    let cruise = spawn_throttle_line(&mut commands, ThrottleKind::Cruise);
    let climb = spawn_throttle_line(&mut commands, ThrottleKind::Climb);
    commands
        .entity(*column)
        .add_children(&[readout, cruise, climb, rose]);
}

/// Refreshes the readout twice a second, rebuilding its text in a reused buffer.
#[expect(
    clippy::too_many_arguments,
    reason = "flight readout and its optional surveys"
)]
fn update_readout(
    place: Res<FlyPlace>,
    time: Res<Time<Real>>,
    globe: Option<Res<crate::data::GlobeData>>,
    settlements: Option<Res<crate::settlement::SettlementTiles>>,
    geo: Option<Res<crate::globe::political::FlightCaption>>,
    mut next_refresh: Local<Duration>,
    mut scratch: Local<String>,
    mut text: Single<&mut Text, With<PositionText>>,
    mut visibility: Single<&mut Visibility, With<PositionRow>>,
) {
    let now = time.elapsed();
    if now < *next_refresh {
        return;
    }
    *next_refresh = now + REFRESH;
    let Some(place) = place.0 else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    scratch.clear();
    let past = globe.as_ref().map_or_else(
        || place.in_a_past_frame(),
        |g| YearsBp(place.era_years).myr() > g.timeline.bridge_myr().0,
    );
    write_frame_readout(&mut scratch, &place, past);
    let fallback = || {
        settlements
            .as_ref()
            .filter(|_| place.world == ShotWorld::Region)
            .and_then(|s| s.settlement_name_near(&place))
    };
    if let Some(name) = geo
        .as_ref()
        .and_then(|g| g.place.as_deref())
        .or_else(fallback)
    {
        scratch.push_str(" · ");
        scratch.push_str(name);
    }
    if place.world == ShotWorld::Globe
        && let Some(g) = geo
        && !g.jurisdictions.is_empty()
    {
        scratch.push('\n');
        scratch.push_str(&g.jurisdictions);
        for earlier in &g.history {
            scratch.push('\n');
            scratch.push_str(earlier);
        }
    }
    set_text(&mut text, &scratch);
    visibility.set_if_neq(Visibility::Visible);
}

/// Turns the rose's marks and rewrites its label when the whole-degree heading changes.
fn update_rose(
    place: Res<FlyPlace>,
    mut shown: Local<Option<u32>>,
    mut scratch: Local<String>,
    mut row: Single<&mut Visibility, With<RoseRow>>,
    mut marks: Query<(&RoseMark, &mut Node)>,
    mut label: Single<&mut Text, With<HeadingText>>,
) {
    let Some(place) = place.0 else {
        row.set_if_neq(Visibility::Hidden);
        *shown = None;
        return;
    };
    row.set_if_neq(Visibility::Visible);
    let degrees = whole_degrees(place.heading_deg);
    if *shown == Some(degrees) {
        return;
    }
    *shown = Some(degrees);
    let heading = f64::from(degrees);
    let centre = f64::from(ROSE_PX) / 2.0 - 1.0;
    let half = f64::from(MARK_PX) / 2.0;
    for (mark, mut node) in &mut marks {
        let (dx, dy) = rose_offset(rose_angle_deg(mark.0, heading), MARK_RADIUS_PX);
        let (left, top) = (
            px((centre + dx - half) as f32),
            px((centre + dy - half) as f32),
        );
        if node.left != left || node.top != top {
            node.left = left;
            node.top = top;
        }
    }
    scratch.clear();
    write_heading_label(&mut scratch, heading);
    set_text(&mut label, &scratch);
}

/// Writes `value` into `text` if it differs, reusing the text's buffer (a rewritten text
/// lays out again).
fn set_text(text: &mut Mut<Text>, value: &str) {
    if text.0 != value {
        text.0.clear();
        text.0.push_str(value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fly_camera::FlyState;
    use bevy::time::TimeUpdateStrategy;
    use timefly_core::geo::{geo_to_render, latlon_to_geo};

    fn hud_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins((
                super::super::altitude::AltitudeOverlayPlugin,
                PositionOverlayPlugin,
            ))
            .init_resource::<FlyState>()
            .init_resource::<GlobeFlightState>()
            .init_resource::<GlobeLook>()
            .init_resource::<GlobeTime>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                250,
            )));
        app.update();
        app
    }

    fn readout(app: &mut App) -> (String, Visibility) {
        let world = app.world_mut();
        let visibility = *world
            .query_filtered::<&Visibility, With<PositionRow>>()
            .single(world)
            .unwrap();
        let text = world
            .query_filtered::<&Text, With<PositionText>>()
            .single(world)
            .unwrap();
        (text.0.clone(), visibility)
    }

    fn heading(app: &mut App) -> String {
        let world = app.world_mut();
        let text = world
            .query_filtered::<&Text, With<HeadingText>>()
            .single(world)
            .unwrap();
        text.0.clone()
    }

    /// The north mark's centre relative to the rose's centre (x right, y down).
    fn north_mark(app: &mut App) -> (f32, f32) {
        let world = app.world_mut();
        let (_, node) = world
            .query::<(&RoseMark, &Node)>()
            .iter(world)
            .find(|(m, _)| m.0 == 0.0)
            .unwrap();
        let (Val::Px(left), Val::Px(top)) = (node.left, node.top) else {
            panic!("marks are placed in pixels");
        };
        let c = ROSE_PX / 2.0 - 1.0 - MARK_PX / 2.0;
        (left - c, top - c)
    }

    #[test]
    fn the_hud_shows_the_place_and_turns_the_rose() {
        let mut app = hud_app();
        assert_eq!(readout(&mut app).1, Visibility::Hidden);
        // Over the globe at 22.87° N 71.42° E, heading north-east at the present.
        let mut flight = GlobeFlight::start(22.8712, 71.4234);
        flight.altitude_km = 5_000.0;
        let east = flight.heading.cross(flight.dir).normalize();
        flight.heading = (flight.heading * 47f64.to_radians().cos()
            + east * 47f64.to_radians().sin())
        .normalize();
        let bearing = compass_bearing_deg(flight.dir, flight.heading);
        assert!((bearing - 47.0).abs() < 1e-6, "{bearing}");
        app.world_mut().resource_mut::<GlobeFlightState>().0 = flight;
        app.world_mut().resource_mut::<FlyAltitude>().0 = Some(Altitude::Kilometres(5_000.0));
        app.update();
        app.update();
        assert_eq!(
            readout(&mut app),
            ("22.87° N  71.42° E".to_string(), Visibility::Visible)
        );
        assert_eq!(heading(&mut app), "NE 47°");
        // Heading-up: north is 47° anticlockwise of the top.
        let (x, y) = north_mark(&mut app);
        let (sx, sy) = rose_offset(-47.0, MARK_RADIUS_PX);
        assert!(
            (x - sx as f32).abs() < 1e-3 && (y - sy as f32).abs() < 1e-3,
            "({x}, {y})"
        );
        // A deep era: the same place in that era's frame, labelled.
        app.insert_resource(GlobeTime::at(YearsBp(250.0e6)));
        app.update();
        app.update();
        assert_eq!(readout(&mut app).0, "22.87° N  71.42° E (then)");
        // Neither world shows the fly: hidden.
        app.world_mut().resource_mut::<FlyAltitude>().0 = None;
        app.update();
        app.update();
        assert_eq!(readout(&mut app).1, Visibility::Hidden);
    }

    #[test]
    fn the_marks_are_bold_and_the_readouts_use_the_ui_font() {
        use crate::scene::fonts::{FontRole, font_of};
        let mut app = hud_app();
        for letter in ["N", "E", "S", "W"] {
            assert_eq!(
                font_of(&mut app, letter),
                FontSource::Handle(FontRole::UiBold.handle()),
                "{letter}"
            );
        }
        let world = app.world_mut();
        let fonts: Vec<FontSource> = world
            .query_filtered::<&TextFont, Or<(With<PositionText>, With<HeadingText>)>>()
            .iter(world)
            .map(|f| f.font.clone())
            .collect();
        assert_eq!(fonts.len(), 2);
        assert!(fonts.contains(&FontSource::Handle(FontRole::Ui.handle())));
        assert!(fonts.contains(&crate::scene::fonts::map_font(14.).font));
    }

    #[test]
    fn a_region_place_reads_the_frame_at_the_fly() {
        let spec = RegionSpec::new(
            geo_to_render(latlon_to_geo(-22.0, -18.0)),
            YearsBp(250e6),
            1,
        );
        let fly = FlyState {
            pos_m: bevy::math::DVec3::new(0.0, 8_100.0, 0.0),
            yaw: -std::f32::consts::FRAC_PI_2,
            pitch: -20f32.to_radians(),
            ..Default::default()
        };
        let place = region_place(&fly, &spec);
        assert!((place.lat_deg + 22.0).abs() < 1e-9 && (place.lon_deg + 18.0).abs() < 1e-9);
        // (An f32 quarter turn is 4e-8 rad off: 2.5e-6°.)
        assert!(
            (place.heading_deg - 90.0).abs() < 1e-4,
            "yaw −90° faces east"
        );
        assert_eq!(place.altitude_m, 8_100.0);
        assert_eq!(place.era_years, 250e6);
        assert!(place.in_a_past_frame());
        assert!((place.look_pitch_deg - chase_look_pitch_deg(fly.pitch)).abs() < 1e-12);
    }
}
