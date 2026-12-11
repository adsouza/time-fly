//! A clock face around the viewport. Only the outer ends of its hands are visible,
//! leaving the cloud and the reconstruction caption clear.

use std::f32::consts::TAU;

use bevy::prelude::*;
use bevy::ui::Val2;

use super::{NavigationNotices, ReconstructionMotion};

#[derive(Component)]
pub(super) struct ClockFace;

const MINUTE_TURN_S: f32 = 4.8;

#[derive(Component, Clone, Copy)]
pub(super) enum Hand {
    Minute,
    Hour,
}

impl Hand {
    fn turns(self, minutes: f32) -> f32 {
        match self {
            Self::Minute => minutes,
            Self::Hour => (10.0 + minutes) / 12.0,
        }
    }
}

// Project a ray from twelve o'clock onto a rounded rectangle (a superellipse).
// Percentage coordinates keep the dial on screen as the viewport changes shape.
fn dial_pose(turns: f32) -> (Val, Val, UiTransform) {
    let rotation = Rot2::radians(turns * TAU);
    let ray = rotation * Vec2::NEG_Y;
    let radius = (ray.x.powi(8) + ray.y.powi(8)).powf(-0.125);
    (
        percent(50.0 + 50.0 * radius * ray.x),
        percent(50.0 + 50.0 * radius * ray.y),
        UiTransform {
            translation: Val2::percent(-50, -50),
            rotation,
            ..default()
        },
    )
}

pub(super) fn spawn(overlay: &mut ChildSpawnerCommands) {
    overlay
        .spawn((
            Name::new("Reconstruction clock"),
            ClockFace,
            Pickable::IGNORE,
            GlobalZIndex(-1),
            Node {
                position_type: PositionType::Absolute,
                left: px(24),
                right: px(24),
                top: px(24),
                bottom: px(24),
                ..default()
            },
        ))
        .with_children(|dial| {
            for minute in 0..60 {
                let hour = minute % 5 == 0;
                let (left, top, transform) = dial_pose(minute as f32 / 60.0);
                dial.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left,
                        top,
                        width: px(if hour { 2 } else { 1 }),
                        height: px(if hour { 14 } else { 6 }),
                        ..default()
                    },
                    transform,
                    BackgroundColor(Color::srgba(
                        0.12,
                        0.16,
                        0.20,
                        if hour { 0.66 } else { 0.38 },
                    )),
                    Pickable::IGNORE,
                ));
            }
            for (hand, width, height, fill) in [
                (Hand::Hour, 7, 24, Color::srgb(0.88, 0.64, 0.33)),
                (Hand::Minute, 5, 40, Color::srgb(1.0, 0.93, 0.73)),
            ] {
                let (left, top, transform) = dial_pose(hand.turns(0.0));
                dial.spawn((
                    hand,
                    Node {
                        position_type: PositionType::Absolute,
                        left,
                        top,
                        width: px(width),
                        height: px(height),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    transform,
                    BorderColor::all(Color::srgb(0.17, 0.14, 0.12)),
                    BackgroundColor(fill),
                    Pickable::IGNORE,
                ));
            }
        });
}

pub(super) fn animate(
    notices: Res<NavigationNotices>,
    time: Res<Time<Real>>,
    mut minutes: Local<f32>,
    mut face: Single<&mut Visibility, With<ClockFace>>,
    mut hands: Query<(&Hand, &mut Node, &mut UiTransform, &mut BackgroundColor)>,
) {
    let age = notices
        .age
        .filter(|_| notices.motion != ReconstructionMotion::Dive);
    face.set_if_neq(if age.is_some() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    let Some(to) = age else {
        *minutes = 0.0;
        return;
    };
    // Larger years-before-present values lie further in the past.
    let from = match notices.motion {
        ReconstructionMotion::TimeTravelFrom(age) => age,
        _ => to,
    };
    let step = time.delta_secs().min(0.25) / MINUTE_TURN_S;
    let alpha = if from == to {
        0.72 + 0.28 * (time.elapsed_secs() * 2.5).cos()
    } else {
        *minutes = (*minutes + if to > from { -step } else { step }).rem_euclid(12.0);
        1.0
    };
    for (hand, mut node, mut transform, mut fill) in &mut hands {
        let (left, top, pose) = dial_pose(hand.turns(*minutes));
        if (node.left, node.top) != (left, top) {
            (node.left, node.top) = (left, top);
        }
        transform.set_if_neq(pose);
        if fill.0.alpha() != alpha {
            fill.0.set_alpha(alpha);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::notices::NavNoticeUiPlugin;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;
    use timefly_core::deep_time::YearsBp;

    #[test]
    fn reconstruction_clock_rewinds_advances_and_pulses_in_place() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, NavNoticeUiPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )));
        app.update();

        let minute = |app: &mut App| {
            let world = app.world_mut();
            let (_, node, color) = world
                .query::<(&Hand, &Node, &BackgroundColor)>()
                .iter(world)
                .find(|(hand, ..)| matches!(hand, Hand::Minute))
                .unwrap();
            let Val::Percent(x) = node.left else {
                panic!("expected percent")
            };
            (x, color.0.alpha())
        };
        for (from, to) in [(0., 21_000.), (21_000., 0.), (21_000., 21_000.)] {
            app.insert_resource(NavigationNotices {
                motion: ReconstructionMotion::TimeTravelFrom(YearsBp(from)),
                age: Some(YearsBp(to)),
                ..default()
            });
            app.update();
            let (x1, a1) = minute(&mut app);
            app.update();
            let (x2, a2) = minute(&mut app);
            if from == to {
                assert_eq!((x1, x2), (50., 50.));
                assert_ne!(a1, a2);
            } else if to > from {
                assert!(x2 < x1 && x1 < 50.);
            } else {
                assert!(x2 > x1 && x1 > 50.);
            }
            app.insert_resource(NavigationNotices::default());
            app.update();
        }
    }
}
