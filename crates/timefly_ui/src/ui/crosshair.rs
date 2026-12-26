//! The crosshair of the Minecraft controls (`--controls=minecraft`): a small `+` at the window's
//! centre while the mouse is grabbed ([`MouseGrab`]), where a right-click flies to. Hidden with
//! the mouse free, and while a bug shot is pending (the scene is captured without it).

use bevy::prelude::*;

use super::bug_shot::ShotPending;
use crate::flight_input::MouseGrab;

/// The crosshair's arms' length and thickness (logical pixels), and the dark edge round them.
const SIZE_PX: f32 = 16.0;
const THICKNESS_PX: f32 = 2.0;
const EDGE_PX: f32 = 1.0;
const COLOR: Color = Color::srgba(0.95, 0.95, 0.97, 0.85);
const EDGE: Color = Color::srgba(0.0, 0.0, 0.0, 0.45);

/// The crosshair's root.
#[derive(Component)]
pub struct Crosshair;

pub struct CrosshairPlugin;

impl Plugin for CrosshairPlugin {
    #[tracing::instrument(name = "CrosshairPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<MouseGrab>()
            .add_systems(Startup, spawn_crosshair)
            .add_systems(PostUpdate, show_crosshair);
    }
}

/// One arm: a bar `size`, centred in the root.
fn arm(size: Vec2) -> impl Bundle {
    let outer = size + Vec2::splat(2.0 * EDGE_PX);
    (
        Node {
            position_type: PositionType::Absolute,
            left: px((SIZE_PX - outer.x) * 0.5),
            top: px((SIZE_PX - outer.y) * 0.5),
            width: px(outer.x),
            height: px(outer.y),
            border: UiRect::all(px(EDGE_PX)),
            ..default()
        },
        BackgroundColor(COLOR),
        BorderColor::all(EDGE),
        Pickable::IGNORE,
    )
}

fn spawn_crosshair(mut commands: Commands) {
    commands.spawn((
        Name::new("Crosshair"),
        Crosshair,
        Node {
            position_type: PositionType::Absolute,
            left: percent(50.0),
            top: percent(50.0),
            width: px(SIZE_PX),
            height: px(SIZE_PX),
            margin: UiRect {
                left: px(-SIZE_PX * 0.5),
                top: px(-SIZE_PX * 0.5),
                ..default()
            },
            display: Display::None,
            ..default()
        },
        Pickable::IGNORE,
        children![
            arm(Vec2::new(SIZE_PX, THICKNESS_PX)),
            arm(Vec2::new(THICKNESS_PX, SIZE_PX)),
        ],
    ));
}

fn show_crosshair(
    grab: Res<MouseGrab>,
    pending: Option<Res<ShotPending>>,
    real: Res<Time<Real>>,
    mut crosshair: Query<&mut Node, With<Crosshair>>,
) {
    let shooting = pending.is_some_and(|p| p.active(real.elapsed_secs_f64()));
    let display = if grab.grabbed && !shooting {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut crosshair {
        if node.display != display {
            node.display = display;
        }
    }
}
