//! A fixed hourglass for dives, and for a resumed flight whose region is late
//! (time steps have their own, `time_glass`). The upper sand maps the Southern Hemisphere and feeds
//! the Northern Hemisphere below. Both use the game's present-day coastline mask.

use bevy::prelude::*;

use super::{NavigationNotices, ReconstructionMotion, notice_image, show_node};

const TILE_PX: u32 = 240;
const COLUMNS: u32 = 8;
const BUILDUP_FRAMES: u64 = 20;
const STREAM_FRAMES: u64 = 12;
const FPS: f64 = 12.0;

#[derive(Component)]
pub(super) struct Hourglass;

#[derive(Component)]
pub(super) struct DiveColumn;

fn frame_rect(frame: u32) -> Rect {
    let origin = UVec2::new(frame % COLUMNS, frame / COLUMNS) * TILE_PX;
    Rect::from_corners(origin.as_vec2(), (origin + TILE_PX).as_vec2())
}

pub(super) fn node(images: Option<&mut Assets<Image>>) -> impl Bundle {
    let sprite = images.map_or_else(ImageNode::default, |images| {
        ImageNode::new(notice_image(
            images,
            include_bytes!("../../../images/hourglass.png"),
        ))
    });
    (
        Name::new("Dive hourglass"),
        Hourglass,
        Node {
            display: Display::None,
            width: px(TILE_PX),
            height: px(TILE_PX),
            max_width: Val::VMin(48.0),
            max_height: Val::VMin(48.0),
            ..default()
        },
        ImageNode {
            rect: Some(frame_rect(0)),
            ..sprite
        },
        Pickable::IGNORE,
    )
}

pub(super) fn animate(
    notices: Res<NavigationNotices>,
    time: Res<Time<Real>>,
    mut start: Local<Option<f64>>,
    mut hourglass: Single<(&mut Node, &mut ImageNode), With<Hourglass>>,
    mut column: Single<&mut Node, (With<DiveColumn>, Without<Hourglass>)>,
) {
    let shown = (notices.age.is_some() && notices.motion == ReconstructionMotion::Dive)
        || notices.resume_held;
    // Give the caption and its picture (a dive's glass, a time step's, or late water's faucet)
    // room to centre together above the flight controls.
    let pictured = shown
        || super::time_glass::step_shown(&notices).is_some()
        || super::faucet::shown(&notices);
    let bounds = if pictured {
        (px(0), percent(12))
    } else {
        (percent(40), Val::Auto)
    };
    if (column.top, column.bottom) != bounds {
        (column.top, column.bottom) = bounds;
    }
    let (node, image) = &mut *hourglass;
    show_node(node, shown);
    if !shown {
        *start = None;
        return;
    }
    let now = time.elapsed_secs_f64();
    let elapsed = now - *start.get_or_insert(now);
    let tick = (elapsed * FPS) as u64;
    let frame = if tick < BUILDUP_FRAMES {
        tick
    } else {
        BUILDUP_FRAMES + (tick - BUILDUP_FRAMES) % STREAM_FRAMES
    };
    let rect = Some(frame_rect(frame as u32));
    if image.rect != rect {
        image.rect = rect;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::notices::{NavNoticeUiPlugin, clock::ClockFace};
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;
    use timefly_core::deep_time::YearsBp;

    #[test]
    fn dive_hourglass_advances_only_during_a_visible_dive_and_restarts() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, NavNoticeUiPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )));
        let state = |app: &mut App| {
            let world = app.world_mut();
            let clock = *world
                .query_filtered::<&Visibility, With<ClockFace>>()
                .single(world)
                .unwrap();
            let (node, image) = world
                .query_filtered::<(&Node, &ImageNode), With<Hourglass>>()
                .single(world)
                .unwrap();
            (clock, node.display, image.rect.unwrap())
        };
        app.insert_resource(NavigationNotices {
            motion: ReconstructionMotion::Dive,
            ..default()
        });
        app.update();
        assert_eq!(
            state(&mut app),
            (Visibility::Hidden, Display::None, frame_rect(0))
        );
        app.world_mut().resource_mut::<NavigationNotices>().age = Some(YearsBp(21_000.));
        app.update();
        assert_eq!(
            state(&mut app),
            (Visibility::Hidden, Display::Flex, frame_rect(0))
        );
        app.update();
        assert_eq!(state(&mut app).2, frame_rect(1));
        app.world_mut().resource_mut::<NavigationNotices>().motion =
            ReconstructionMotion::TimeTravelFrom(YearsBp(0.));
        app.update();
        let (clock, glass, _) = state(&mut app);
        assert_eq!((clock, glass), (Visibility::Inherited, Display::None));
        app.world_mut().resource_mut::<NavigationNotices>().motion = ReconstructionMotion::Dive;
        app.update();
        assert_eq!(
            state(&mut app),
            (Visibility::Hidden, Display::Flex, frame_rect(0))
        );
    }
}
