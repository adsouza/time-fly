//! The fly’s altitude above sea level, sampled twice a second (M3 design §5.3), in the HUD's
//! column in the top-left corner ([`HudColumn`]). The column has where the fly is and how it moves
//! over the ground first, then how high it is and how it climbs (owner, 2026-12-25): the compass
//! rose, the position readout and the `Cruise` line (`super::position`), the altitude, the `Climb`
//! line, and the web's location button (`super::own_place`).
//!
//! Whichever world shows the fly writes [`FlyAltitude`] in its own units: the region in metres
//! (`crate::fly_camera`), the globe in kilometres of true altitude (`crate::globe_flight`).

use std::time::Duration;

pub use crate::application::position::{Altitude, FlyAltitude};
use bevy::prelude::*;

use super::hud_rows::HudRow;
use super::{GUTTER_PX, HUD_READOUT_COLOR, TEXT_COLOR, hud_readout_node};

const REFRESH: Duration = Duration::from_millis(500);
/// Above this altitude (m ASL) the difference between ASL and AGL is negligible, so only
/// `Altitude <m> m` is shown.
const AGL_HIDE_ABOVE_M: f32 = 100_000.0;

#[derive(Component)]
struct AltitudeText;

/// The HUD's column in the top-left corner: the altitude first, then what other plugins add
/// below it (spawned after [`spawn_altitude`]).
#[derive(Component)]
pub struct HudColumn;

pub struct AltitudeOverlayPlugin;

impl Plugin for AltitudeOverlayPlugin {
    #[tracing::instrument(name = "AltitudeOverlayPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<FlyAltitude>()
            .add_systems(Startup, spawn_altitude)
            .add_systems(PostUpdate, update_altitude);
    }
}

/// Spawns the HUD's column with the altitude readout in it.
pub(super) fn spawn_altitude(mut commands: Commands) {
    commands
        .spawn((
            Name::new("HUD column"),
            HudColumn,
            Node {
                position_type: PositionType::Absolute,
                top: px(GUTTER_PX),
                left: px(GUTTER_PX),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                row_gap: px(super::hud_rows::ROW_GAP_PX),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_child((
            Name::new("Altitude readout"),
            AltitudeText,
            HudRow::Altitude,
            Text::default(),
            TextFont::from_font_size(14.0),
            TextColor(TEXT_COLOR),
            hud_readout_node(),
            BackgroundColor(HUD_READOUT_COLOR),
            Visibility::Hidden,
            Pickable::IGNORE,
        ));
}

/// Formats height above ground level (m): one decimal place below 10 m, whole metres above.
fn format_agl_m(agl_m: f32) -> String {
    let agl = if agl_m.is_finite() {
        agl_m.max(0.0)
    } else {
        0.0
    };
    let tenth = (agl * 10.0).round() / 10.0;
    if tenth < 10.0 {
        format!("{tenth:.1} m")
    } else {
        format!("{:.0} m", agl.round())
    }
}

/// The readout's text for an altitude.
pub fn altitude_label(altitude: Altitude) -> String {
    match altitude {
        Altitude::Metres { asl_m, .. } if asl_m >= AGL_HIDE_ABOVE_M => {
            format!("Altitude {asl_m:.0} m")
        }
        Altitude::Metres { asl_m, agl_m } => {
            format!(
                "Altitude {asl_m:.0} m ASL\nHeight {} AGL",
                format_agl_m(agl_m)
            )
        }
        Altitude::Depth(m) => format!("Depth {m:.0} m"),
        Altitude::Kilometres(km) => format!("Altitude {km:.0} km"),
    }
}

fn update_altitude(
    fly: Res<FlyAltitude>,
    time: Res<Time<Real>>,
    mut next_refresh: Local<Duration>,
    mut readout: Single<(&mut Text, &mut Visibility), With<AltitudeText>>,
) {
    let (text, visibility) = &mut *readout;
    let now = time.elapsed();
    if now < *next_refresh {
        return;
    }
    *next_refresh = now + REFRESH;
    let Some(altitude) = fly.0 else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    text.set_if_neq(Text::new(altitude_label(altitude)));
    visibility.set_if_neq(Visibility::Visible);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::time::TimeUpdateStrategy;

    fn overlay_app() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AltitudeOverlayPlugin))
            .init_resource::<FlyAltitude>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                250,
            )));
        app.update();
        let world = app.world_mut();
        let entity = world
            .query_filtered::<Entity, With<AltitudeText>>()
            .single(world)
            .unwrap();
        (app, entity)
    }

    fn text(app: &App, entity: Entity) -> String {
        app.world().get::<Text>(entity).unwrap().0.clone()
    }

    fn visible(app: &App, entity: Entity) -> Visibility {
        *app.world().get::<Visibility>(entity).unwrap()
    }

    fn set(app: &mut App, altitude: Option<Altitude>) {
        app.world_mut().resource_mut::<FlyAltitude>().0 = altitude;
    }

    #[test]
    fn the_overlay_shows_the_flys_altitude() {
        let (mut app, entity) = overlay_app();
        // Nothing shows the fly and no camera is active: hidden.
        assert_eq!(visible(&app, entity), Visibility::Hidden);
        // The region's fly, sampled every half second, showing both ASL and AGL.
        set(
            &mut app,
            Some(Altitude::Metres {
                asl_m: 8_100.6,
                agl_m: 7_500.4,
            }),
        );
        app.update();
        app.update();
        assert_eq!(visible(&app, entity), Visibility::Visible);
        assert_eq!(text(&app, entity), "Altitude 8101 m ASL\nHeight 7500 m AGL");
        set(
            &mut app,
            Some(Altitude::Metres {
                asl_m: 8_200.0,
                agl_m: 2.34,
            }),
        );
        app.update();
        assert_eq!(text(&app, entity), "Altitude 8101 m ASL\nHeight 7500 m AGL");
        app.update();
        assert_eq!(text(&app, entity), "Altitude 8200 m ASL\nHeight 2.3 m AGL");
        // Below 10 m AGL shows one decimal place; 9.96 rounds cleanly to 10 m.
        assert_eq!(
            altitude_label(Altitude::Metres {
                asl_m: 100.0,
                agl_m: 0.5,
            }),
            "Altitude 100 m ASL\nHeight 0.5 m AGL"
        );
        assert_eq!(
            altitude_label(Altitude::Metres {
                asl_m: 100.0,
                agl_m: 9.96,
            }),
            "Altitude 100 m ASL\nHeight 10 m AGL"
        );
        // At and above 100,000 m, only altitude is shown (ASL vs AGL ceases to matter).
        assert_eq!(
            altitude_label(Altitude::Metres {
                asl_m: 100_000.0,
                agl_m: 98_500.0,
            }),
            "Altitude 100000 m"
        );
        assert_eq!(
            altitude_label(Altitude::Metres {
                asl_m: 150_000.0,
                agl_m: 149_200.0,
            }),
            "Altitude 150000 m"
        );
        // The globe's fly, in kilometres.
        set(&mut app, Some(Altitude::Kilometres(1_234.4)));
        app.update();
        app.update();
        assert_eq!(text(&app, entity), "Altitude 1234 km");
        // The fly's altitude wins over a camera's: an active region camera far from the fly is
        // not what the overlay reads.
        app.world_mut().spawn((
            crate::scene::RegionCamera,
            Camera::default(),
            Transform::from_xyz(0.0, 99_999.0, 0.0),
        ));
        set(
            &mut app,
            Some(Altitude::Metres {
                asl_m: 150.0,
                agl_m: 12.0,
            }),
        );
        app.update();
        app.update();
        assert_eq!(text(&app, entity), "Altitude 150 m ASL\nHeight 12 m AGL");
        // Neither world claims it: hidden again.
        set(&mut app, None);
        app.update();
        app.update();
        assert_eq!(visible(&app, entity), Visibility::Hidden);
    }

    #[test]
    fn the_altitude_uses_the_ui_font() {
        use crate::scene::fonts::FontRole;
        let (app, entity) = overlay_app();
        assert_eq!(
            app.world().get::<TextFont>(entity).unwrap().font,
            FontSource::Handle(FontRole::Ui.handle())
        );
    }

    #[test]
    fn a_camera_alone_gives_no_altitude() {
        // Only a world that shows the fly gives a reading: an active globe camera with no fly
        // altitude (no globe flight) leaves the readout hidden.
        let (mut app, entity) = overlay_app();
        app.world_mut().spawn((
            crate::scene::GlobeCamera,
            Camera::default(),
            Transform::from_xyz(0.0, 0.0, 8_000.0),
        ));
        app.update();
        app.update();
        assert_eq!(visible(&app, entity), Visibility::Hidden);
    }
}
