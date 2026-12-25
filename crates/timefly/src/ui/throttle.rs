//! The speed lines of the HUD column (throttle flight keys, Tasks 6 and 6b): `Cruise 120 m/s`
//! and `Climb 1,600 km/s` (or `Cruise stopped`), between the position readout and the compass
//! rose, with a small chevron before each that points the way the fly moves (up for forward
//! cruise and for climbing, down for backward and descending). The speeds are the fly's
//! **measured** ones ([`MeasuredSpeeds`]; owner, 2026-12-01), whatever moves it, not what the
//! throttles command. They show whenever the position readout shows, refreshed with it twice a
//! second.
//!
//! The UI font has no `▲` or `▼` (the upstream Atkinson Hyperlegible Next has neither, so
//! re-subsetting could not add them), so each chevron is a UI node: a small square with two
//! borders, turned.

use std::time::Duration;

use bevy::math::Rot2;
use bevy::prelude::*;

use super::hud_rows::HudRow;
use super::measured_speed::{MeasuredSpeeds, STOPPED_BELOW_MPS};
use super::position::FlyPlace;
use super::{HUD_READOUT_COLOR, TEXT_COLOR, hud_readout_node};
use crate::scene::fonts::FontRole;

/// How often the lines refresh, with the altitude.
const REFRESH: Duration = Duration::from_millis(500);
/// The chevron's slot, a square (logical pixels), so the text does not shift when the chevron
/// hides for a stopped line.
const SLOT_PX: f32 = 10.0;
/// The chevron's box: a square whose top and left borders make the corner.
const CHEVRON_PX: f32 = 6.0;
/// The chevron's stroke.
const STROKE_PX: f32 = 1.5;
/// Clockwise turn that puts the corner at the top (a chevron pointing up).
const UP_DEGREES: f32 = 45.0;
/// Clockwise turn that puts the corner at the bottom (pointing down).
const DOWN_DEGREES: f32 = 225.0;

/// The way a chevron points.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    /// The clockwise turn that puts the chevron's corner on this side.
    pub fn turn(self) -> Rot2 {
        Rot2::degrees(match self {
            Direction::Up => UP_DEGREES,
            Direction::Right => UP_DEGREES + 90.0,
            Direction::Down => DOWN_DEGREES,
            Direction::Left => DOWN_DEGREES + 90.0,
        })
    }
}

/// A chevron (the font has no arrow glyphs): a `size_px` square whose top and left borders make
/// the corner, turned so the corner points `direction`. Shared by the throttle lines and the
/// key strip's arrow chips (`super::key_strip`).
pub(crate) fn chevron(direction: Direction, size_px: f32, color: Color) -> impl Bundle {
    (
        Node {
            width: px(size_px),
            height: px(size_px),
            border: UiRect {
                top: px(STROKE_PX),
                left: px(STROKE_PX),
                ..default()
            },
            ..default()
        },
        BorderColor::all(color),
        UiTransform::from_rotation(direction.turn()),
        Pickable::IGNORE,
    )
}

/// Which speed a line shows.
#[derive(Component, Copy, Clone, Debug, PartialEq, Eq)]
pub enum ThrottleKind {
    Cruise,
    Climb,
}

impl ThrottleKind {
    /// The line's name.
    pub fn name(self) -> &'static str {
        match self {
            ThrottleKind::Cruise => "Cruise",
            ThrottleKind::Climb => "Climb",
        }
    }

    /// The line's measured speed (m/s, signed).
    fn speed(self, speeds: &MeasuredSpeeds) -> f64 {
        match self {
            ThrottleKind::Cruise => speeds.cruise_mps,
            ThrottleKind::Climb => speeds.climb_mps,
        }
    }
}

/// A speed line's row: the chevron's slot and the text.
#[derive(Component)]
pub(super) struct ThrottleRow;

#[derive(Component)]
struct ThrottleText;

#[derive(Component)]
struct ThrottleChevron;

/// What the update reads and writes on a chevron.
type Chevron = (
    &'static ThrottleKind,
    &'static mut Visibility,
    &'static mut UiTransform,
);

/// A speed as the HUD writes it, in m/s below a thousand and km/s from there: under 10 one
/// decimal, otherwise whole (km/s with `,` thousands separators). The unit is chosen on the
/// rounded value, so `999.7` is `1.0 km/s`, `9.96` is `10 m/s` and `9_996.0` is `10 km/s`.
pub fn speed_text(mps: f64) -> String {
    let mps = if mps.is_finite() { mps.abs() } else { 0.0 };
    let tenth = |v: f64| (v * 10.0).round() / 10.0;
    if tenth(mps) < 10.0 {
        return format!("{:.1} m/s", tenth(mps));
    }
    let whole = mps.round();
    if whole < 1000.0 {
        return format!("{whole} m/s");
    }
    let km = mps / 1000.0;
    if tenth(km) < 10.0 {
        return format!("{:.1} km/s", tenth(km));
    }
    let digits = (km.round() as u64).to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    format!("{out} km/s")
}

/// Whether a measured speed reads `stopped`: slower than [`STOPPED_BELOW_MPS`] (or not a
/// number).
fn stopped(mps: f64) -> bool {
    mps.is_nan() || mps.abs() < STOPPED_BELOW_MPS
}

/// A line for a measured speed (m/s, signed): `Cruise 120 m/s`, or `Cruise stopped` below
/// [`STOPPED_BELOW_MPS`]. The direction is the chevron's, not the text's.
pub fn throttle_line(name: &str, mps: f64) -> String {
    if stopped(mps) {
        format!("{name} stopped")
    } else {
        format!("{name} {}", speed_text(mps))
    }
}

/// The chevron's turn for a measured speed: `None` (hidden) when stopped.
fn chevron_turn(mps: f64) -> Option<Rot2> {
    if stopped(mps) {
        None
    } else if mps > 0.0 {
        Some(Direction::Up.turn())
    } else {
        Some(Direction::Down.turn())
    }
}

pub(super) struct ThrottleOverlayPlugin;

impl Plugin for ThrottleOverlayPlugin {
    #[tracing::instrument(name = "ThrottleOverlayPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<MeasuredSpeeds>()
            .add_systems(PostUpdate, update_throttle_lines);
    }
}

/// Spawns a throttle line (hidden until the place shows) and returns its entity, for the
/// column to place.
pub(super) fn spawn_throttle_line(commands: &mut Commands, kind: ThrottleKind) -> Entity {
    commands
        .spawn((
            Name::new(format!("{} throttle", kind.name())),
            kind,
            ThrottleRow,
            match kind {
                ThrottleKind::Cruise => HudRow::Cruise,
                ThrottleKind::Climb => HudRow::Climb,
            },
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(4),
                ..hud_readout_node()
            },
            BackgroundColor(HUD_READOUT_COLOR),
            Visibility::Hidden,
            Pickable::IGNORE,
            children![
                (
                    Node {
                        width: px(SLOT_PX),
                        height: px(SLOT_PX),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    Pickable::IGNORE,
                    children![(
                        kind,
                        ThrottleChevron,
                        chevron(Direction::Up, CHEVRON_PX, TEXT_COLOR),
                        Visibility::Hidden,
                    )],
                ),
                (
                    kind,
                    ThrottleText,
                    Text::default(),
                    FontRole::Ui.text_font(14.0),
                    TextColor(TEXT_COLOR),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ),
            ],
        ))
        .id()
}

/// Shows the lines with the place, and rewrites them and their chevrons on the refresh tick.
fn update_throttle_lines(
    place: Res<FlyPlace>,
    speeds: Res<MeasuredSpeeds>,
    time: Res<Time<Real>>,
    mut next_refresh: Local<Duration>,
    mut rows: Query<&mut Visibility, With<ThrottleRow>>,
    mut texts: Query<(&ThrottleKind, &mut Text), With<ThrottleText>>,
    mut chevrons: Query<Chevron, (With<ThrottleChevron>, Without<ThrottleRow>)>,
) {
    let shown = if place.0.is_some() {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    for mut visibility in &mut rows {
        visibility.set_if_neq(shown);
    }
    let now = time.elapsed();
    if now < *next_refresh {
        return;
    }
    *next_refresh = now + REFRESH;
    for (kind, mut text) in &mut texts {
        let line = throttle_line(kind.name(), kind.speed(&speeds));
        if text.0 != line {
            text.0 = line;
        }
    }
    for (kind, mut visibility, mut transform) in &mut chevrons {
        match chevron_turn(kind.speed(&speeds)) {
            Some(turn) => {
                visibility.set_if_neq(Visibility::Inherited);
                if transform.rotation != turn {
                    transform.rotation = turn;
                }
            }
            None => {
                visibility.set_if_neq(Visibility::Hidden);
            }
        }
    }
}

/// The HUD column and the speed meter in another module's test app.
#[cfg(test)]
pub(crate) mod test_hud {
    use super::*;
    use crate::ui::altitude::AltitudeOverlayPlugin;
    use crate::ui::measured_speed::MeasuredSpeedPlugin;
    use crate::ui::position::PositionOverlayPlugin;

    /// Adds the altitude, the place, the speed lines and the meter, with what they read.
    pub(crate) fn add_hud(app: &mut App) {
        app.add_plugins((
            AltitudeOverlayPlugin,
            PositionOverlayPlugin,
            ThrottleOverlayPlugin,
            MeasuredSpeedPlugin,
        ))
        .init_resource::<crate::fly_camera::FlyState>()
        .init_resource::<crate::globe_flight::GlobeFlightState>()
        .init_resource::<crate::globe_flight::GlobeLook>()
        .init_resource::<crate::time::GlobeTime>();
    }

    /// The text of `kind`'s line.
    pub(crate) fn hud_line(app: &mut App, kind: ThrottleKind) -> String {
        let world = app.world_mut();
        world
            .query_filtered::<(&ThrottleKind, &Text), With<ThrottleText>>()
            .iter(world)
            .find(|(k, _)| **k == kind)
            .map(|(_, t)| t.0.clone())
            .expect("the line")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::altitude::{Altitude, AltitudeOverlayPlugin, FlyAltitude, HudColumn};
    use crate::ui::position::PositionOverlayPlugin;

    #[test]
    fn speeds_read_as_the_brief_says() {
        for (mps, label) in [
            (0.05, "0.1 m/s"),
            (9.95, "10 m/s"),
            (999.5, "1.0 km/s"),
            (9_950.0, "10 km/s"),
            (0.5, "0.5 m/s"),
            (2.0, "2.0 m/s"),
            (9.96, "10 m/s"),
            (120.4, "120 m/s"),
            (999.4, "999 m/s"),
            (999.7, "1.0 km/s"),
            (4_383.3, "4.4 km/s"),
            (9_996.0, "10 km/s"),
            (1_600_000.0, "1,600 km/s"),
        ] {
            assert_eq!(speed_text(mps), label, "{mps}");
        }
    }

    /// Parses a [`speed_text`] label back to m/s, with half a unit of its last digit (m/s).
    fn parse_speed(label: &str) -> (f64, f64) {
        let (number, unit) = label.split_once(' ').unwrap();
        let digits = number.replace(',', "");
        let decimals = digits.split_once('.').map_or(0, |(_, d)| d.len());
        let value: f64 = digits.parse().unwrap();
        let scale = match unit {
            "m/s" => 1.0,
            "km/s" => 1000.0,
            other => panic!("unit {other:?} in {label:?}"),
        };
        (value * scale, 0.5 * scale / 10f64.powi(decimals as i32))
    }

    proptest::proptest! {
        #[test]
        fn speed_text_parses_back_within_the_shown_precision(
            mps in proptest::prop_oneof![0.05..2_000.0_f64, 0.05..5.0e7_f64],
        ) {
            let label = speed_text(mps);
            let (back, half_unit) = parse_speed(&label);
            proptest::prop_assert!(
                (back - mps).abs() <= half_unit * (1.0 + 1e-9),
                "{mps} -> {label:?} -> {back} (half unit {half_unit})"
            );
            // The unit is the rounded value's: no 1000 m/s, no sub-1 km/s.
            if label.ends_with(" m/s") {
                proptest::prop_assert!(back < 1000.0, "{label:?}");
            } else {
                proptest::prop_assert!(back >= 1000.0, "{label:?}");
            }
        }
    }

    /// Either sign reads its size; the chevron gives the direction.
    #[test]
    fn lines_name_the_speed_whatever_its_sign() {
        for name in ["Cruise", "Climb"] {
            assert_eq!(throttle_line(name, 120.4), format!("{name} 120 m/s"));
            assert_eq!(
                throttle_line(name, -1_600_000.0),
                format!("{name} 1,600 km/s")
            );
            assert_eq!(throttle_line(name, -0.1), format!("{name} 0.1 m/s"));
        }
    }

    #[test]
    fn the_line_reads_stopped_below_the_threshold() {
        for name in ["Cruise", "Climb"] {
            for mps in [0.0, 0.099, -0.099, f64::NAN] {
                assert_eq!(throttle_line(name, mps), format!("{name} stopped"), "{mps}");
            }
        }
    }

    /// The corner turns clockwise a quarter at a time from up: right, down, left.
    #[test]
    fn each_direction_turns_the_corner_to_its_side() {
        assert_eq!(Direction::Up.turn(), Rot2::degrees(45.0));
        assert_eq!(Direction::Right.turn(), Rot2::degrees(135.0));
        assert_eq!(Direction::Down.turn(), Rot2::degrees(225.0));
        assert_eq!(Direction::Left.turn(), Rot2::degrees(315.0));
    }

    #[test]
    fn the_chevron_points_the_way_the_fly_moves() {
        assert_eq!(chevron_turn(0.0), None);
        assert_eq!(chevron_turn(-0.05), None);
        assert_eq!(chevron_turn(f64::NAN), None);
        assert_eq!(chevron_turn(1.0), Some(Rot2::degrees(UP_DEGREES)));
        assert_eq!(chevron_turn(-0.25), Some(Rot2::degrees(DOWN_DEGREES)));
    }

    fn hud_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins((
                AltitudeOverlayPlugin,
                PositionOverlayPlugin,
                ThrottleOverlayPlugin,
            ))
            .init_resource::<crate::fly_camera::FlyState>()
            .init_resource::<crate::globe_flight::GlobeFlightState>()
            .init_resource::<crate::globe_flight::GlobeLook>()
            .init_resource::<crate::time::GlobeTime>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(250),
            ));
        app.update();
        app
    }

    fn line_of(app: &mut App, kind: ThrottleKind) -> (String, Visibility) {
        let world = app.world_mut();
        let text = world
            .query_filtered::<(&ThrottleKind, &Text), With<ThrottleText>>()
            .iter(world)
            .find(|(k, _)| **k == kind)
            .map(|(_, t)| t.0.clone())
            .unwrap();
        let row = world
            .query_filtered::<(&ThrottleKind, &Visibility), With<ThrottleRow>>()
            .iter(world)
            .find(|(k, _)| **k == kind)
            .map(|(_, v)| *v)
            .unwrap();
        (text, row)
    }

    #[test]
    fn the_cruise_line_is_below_the_position_and_the_climb_line_below_the_altitude() {
        let mut app = hud_app();
        let world = app.world_mut();
        let column = world
            .query_filtered::<&Children, With<HudColumn>>()
            .single(world)
            .unwrap();
        let names: Vec<String> = column
            .iter()
            .map(|e| {
                world
                    .get::<Name>(e)
                    .map(|n| n.to_string())
                    .unwrap_or_default()
            })
            .collect();
        assert_eq!(
            names,
            [
                "Compass rose",
                "Position readout",
                "Cruise throttle",
                "Altitude readout",
                "Climb throttle"
            ]
        );
    }

    fn chevron_of(app: &mut App, kind: ThrottleKind) -> (Rot2, Visibility) {
        let world = app.world_mut();
        world
            .query_filtered::<(&ThrottleKind, &UiTransform, &Visibility), With<ThrottleChevron>>()
            .iter(world)
            .find(|(k, ..)| **k == kind)
            .map(|(_, t, v)| (t.rotation, *v))
            .unwrap()
    }

    /// Set the speeds directly (no meter in `hud_app`): each chevron follows its line's sign on
    /// the next refresh.
    #[test]
    fn each_chevron_entity_points_with_its_speed_and_hides_when_stopped() {
        let mut app = hud_app();
        app.world_mut().resource_mut::<FlyAltitude>().0 = Some(Altitude::Kilometres(5_000.0));
        let up = Rot2::degrees(UP_DEGREES);
        let down = Rot2::degrees(DOWN_DEGREES);
        // (cruise, climb) and each chevron's expected state.
        let cases = [
            (150.0, -75.0, Some(up), Some(down)),
            (-50.0, 1.0, Some(down), Some(up)),
            (0.0, 0.0, None, None),
            (2.0, 0.05, Some(up), None),
            (-0.09, -1.0, None, Some(down)),
        ];
        for (cruise_mps, climb_mps, want_cruise, want_climb) in cases {
            let (cruise, climb) = (cruise_mps, climb_mps);
            *app.world_mut().resource_mut::<MeasuredSpeeds>() = MeasuredSpeeds {
                cruise_mps,
                climb_mps,
            };
            // 250 ms frames, a 500 ms refresh.
            app.update();
            app.update();
            for (kind, want) in [
                (ThrottleKind::Cruise, want_cruise),
                (ThrottleKind::Climb, want_climb),
            ] {
                let (rotation, visibility) = chevron_of(&mut app, kind);
                match want {
                    Some(turn) => {
                        assert_eq!(rotation, turn, "{kind:?} at ({cruise}, {climb})");
                        assert_ne!(visibility, Visibility::Hidden, "{kind:?}");
                    }
                    None => assert_eq!(visibility, Visibility::Hidden, "{kind:?}"),
                }
            }
        }
    }

    #[test]
    fn the_lines_follow_the_place_and_the_measured_speeds() {
        let mut app = hud_app();
        assert_eq!(
            line_of(&mut app, ThrottleKind::Cruise).1,
            Visibility::Hidden
        );
        app.world_mut().resource_mut::<FlyAltitude>().0 = Some(Altitude::Kilometres(5_000.0));
        *app.world_mut().resource_mut::<MeasuredSpeeds>() = MeasuredSpeeds {
            cruise_mps: 120.4,
            climb_mps: -1_600_000.0,
        };
        for _ in 0..4 {
            app.update();
        }
        assert_eq!(
            line_of(&mut app, ThrottleKind::Cruise),
            ("Cruise 120 m/s".to_string(), Visibility::Visible)
        );
        assert_eq!(
            line_of(&mut app, ThrottleKind::Climb),
            ("Climb 1,600 km/s".to_string(), Visibility::Visible)
        );
        // A stop shows at the next refresh.
        *app.world_mut().resource_mut::<MeasuredSpeeds>() = MeasuredSpeeds::default();
        app.update();
        app.update();
        assert_eq!(line_of(&mut app, ThrottleKind::Cruise).0, "Cruise stopped");
        assert_eq!(line_of(&mut app, ThrottleKind::Climb).0, "Climb stopped");
        app.world_mut().resource_mut::<FlyAltitude>().0 = None;
        for _ in 0..4 {
            app.update();
        }
        assert_eq!(line_of(&mut app, ThrottleKind::Climb).1, Visibility::Hidden);
    }

    /// The chevrons point the way the fly is measured to move, whatever moves it (here the
    /// globe's fly, moved as navigation's dive and emergence move it), and hide when it stops.
    #[test]
    fn the_chevron_follows_the_measured_direction() {
        use crate::globe_flight::GlobeFlightState;
        use bevy::math::DQuat;

        let mut app = hud_app();
        app.add_plugins(crate::ui::measured_speed::MeasuredSpeedPlugin);
        app.world_mut().resource_mut::<FlyAltitude>().0 = Some(Altitude::Kilometres(5_000.0));
        let up = Some(Rot2::degrees(UP_DEGREES));
        let down = Some(Rot2::degrees(DOWN_DEGREES));
        // Per second: (km of altitude, radians along the heading) and each chevron's state.
        let cases = [
            ((40.0, 0.0), None, up),
            ((-120.0, 0.0), None, down),
            ((0.0, 0.0), None, None),
            ((0.0, 0.05), up, None),
            ((0.0, -0.02), down, None),
            ((15.0, -0.02), down, up),
        ];
        let dt = 0.25; // `hud_app`'s frame
        for ((km_per_s, rad_per_s), want_cruise, want_climb) in cases {
            for _ in 0..4 {
                let mut flight = app.world_mut().resource_mut::<GlobeFlightState>();
                let f = &mut flight.0;
                let turn =
                    DQuat::from_axis_angle(f.dir.cross(f.heading).normalize(), rad_per_s * dt);
                f.dir = (turn * f.dir).normalize();
                f.heading = (turn * f.heading).normalize();
                f.altitude_km += km_per_s * dt;
                app.update();
            }
            for (kind, want) in [
                (ThrottleKind::Cruise, want_cruise),
                (ThrottleKind::Climb, want_climb),
            ] {
                let (rotation, visibility) = chevron_of(&mut app, kind);
                let case = (km_per_s, rad_per_s);
                match want {
                    Some(turn) => {
                        assert_eq!(rotation, turn, "{kind:?} at {case:?}");
                        assert_ne!(visibility, Visibility::Hidden, "{kind:?} at {case:?}");
                    }
                    None => assert_eq!(visibility, Visibility::Hidden, "{kind:?} at {case:?}"),
                }
            }
        }
    }

    /// Design: the readout updates twice a second; the speeds changing every frame must not
    /// rewrite it every frame.
    #[test]
    fn changing_speeds_alone_do_not_rewrite_the_lines_every_frame() {
        let mut app = hud_app();
        app.world_mut().resource_mut::<FlyAltitude>().0 = Some(Altitude::Kilometres(5_000.0));
        for _ in 0..4 {
            app.update();
        }
        // 250 ms frames, a 500 ms refresh: one frame in two is a tick.
        let mut shown = Vec::new();
        for frame in 0..8 {
            app.world_mut().resource_mut::<MeasuredSpeeds>().cruise_mps =
                100.0 * (frame + 1) as f64;
            app.update();
            shown.push(line_of(&mut app, ThrottleKind::Cruise).0);
        }
        shown.dedup();
        assert!(
            shown.len() <= 5, // the stale line, then one rewrite per tick
            "rewritten more than on the ticks: {shown:?}"
        );
    }
}
