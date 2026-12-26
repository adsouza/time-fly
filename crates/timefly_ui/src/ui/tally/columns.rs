//! The tally's page as columns: as many whole ones as the window holds, moved sideways by the
//! wheel, by the bar under the page, or one at a time by the arrow beside each end of the bar and
//! by the left and right arrow keys.

use bevy::input::mouse::MouseScrollPixelsPerLine;
use bevy::math::Rot2;
use bevy::picking::events::{PointerClick, PointerScroll};
use bevy::prelude::*;
use bevy::ui_widgets::{ControlOrientation, Scrollbar, ScrollbarThumb};

use super::{DIM_COLOR, MODIFIERS, TallyOpen, show_tally};
use crate::ui::{PANEL_COLOR, TEXT_COLOR};

/// The least width of a column (four fit a window 1280 px wide), and the gap to the next.
const MIN_COLUMN_PX: f32 = 286.0;
const COLUMN_GAP_PX: f32 = 24.0;
/// How thick the scroll bar is, and how short its thumb may get.
const BAR_PX: f32 = 6.0;
const THUMB_PX: f32 = 40.0;
/// An arrow's button, and its head: two sides of a square, turned.
const BUTTON_PX: f32 = 32.0;
const HEAD_PX: f32 = 10.0;
const STROKE_PX: f32 = 2.0;
/// How strongly an arrow shows with a column to move to, and without.
const LIVE_ALPHA: f32 = 0.85;
const SPENT_ALPHA: f32 = 0.2;
/// How fast a slide closes in on its column (1/s): it is there in a quarter of a second.
const SLIDE_PER_S: f32 = 16.0;
/// Closer than this (px) to a column's edge is at it.
const AT_EDGE_PX: f32 = 0.5;

/// The node the page is built in.
#[derive(Component)]
pub(super) struct TallyPage {
    /// The width of its columns.
    pub column_px: f32,
    /// Where it is sliding to.
    slide_to: Option<f32>,
}

/// The row under the page: the bar between the arrows.
#[derive(Component)]
struct ScrollRow;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum Arrow {
    Left,
    Right,
}

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (fit_columns, slide_by_keys, slide_page, show_scroll_row)
            .chain()
            .after(show_tally)
            .run_if(|open: Res<TallyOpen>| open.0),
    );
}

impl TallyPage {
    /// From one column's left edge to the next one's.
    fn pitch_px(&self) -> f32 {
        self.column_px + COLUMN_GAP_PX
    }

    /// Slides on by the column before or after the one at the left, or the one it is sliding to.
    fn slide(&mut self, arrow: Arrow, scroll_px: f32, hidden_px: f32) {
        let from = self.slide_to.unwrap_or(scroll_px);
        let next = next_column_px(from, self.pitch_px(), arrow);
        self.slide_to = Some(next.clamp(0.0, hidden_px));
    }
}

/// The width of a column when whole ones fill `page_px`.
fn column_px(page_px: f32) -> f32 {
    let columns = ((page_px + COLUMN_GAP_PX) / (MIN_COLUMN_PX + COLUMN_GAP_PX)).floor();
    let columns = columns.max(1.0);
    (page_px + COLUMN_GAP_PX) / columns - COLUMN_GAP_PX
}

/// The nearest column's edge before or after `from_px`.
fn next_column_px(from_px: f32, pitch_px: f32, arrow: Arrow) -> f32 {
    let columns = match arrow {
        Arrow::Left => ((from_px - AT_EDGE_PX) / pitch_px).ceil() - 1.0,
        Arrow::Right => ((from_px + AT_EDGE_PX) / pitch_px).floor() + 1.0,
    };
    columns * pitch_px
}

/// How far the page can scroll.
fn hidden_px(page: &ComputedNode) -> f32 {
    ((page.content_size().x - page.size().x) * page.inverse_scale_factor).max(0.0)
}

/// The page, and the row that moves it, under the screen's title.
pub(super) fn spawn_page(screen: &mut ChildSpawnerCommands) {
    let page = screen
        .spawn((
            TallyPage {
                column_px: MIN_COLUMN_PX,
                slide_to: None,
            },
            ScrollPosition::default(),
            Node {
                width: percent(100),
                flex_grow: 1.0,
                flex_basis: px(0),
                min_height: px(0),
                overflow: Overflow::scroll_x(),
                flex_direction: FlexDirection::Column,
                flex_wrap: FlexWrap::Wrap,
                align_content: AlignContent::FlexStart,
                column_gap: px(COLUMN_GAP_PX),
                ..default()
            },
        ))
        .observe(scroll_sideways)
        .id();
    screen
        .spawn((
            ScrollRow,
            Visibility::Hidden,
            Node {
                width: percent(100),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                column_gap: px(12),
                ..default()
            },
        ))
        .with_children(|row| {
            spawn_arrow(row, Arrow::Left);
            row.spawn((
                Scrollbar::new(page, ControlOrientation::Horizontal, THUMB_PX),
                Node {
                    flex_grow: 1.0,
                    height: px(BAR_PX),
                    ..default()
                },
            ))
            .with_child((
                ScrollbarThumb {
                    border_radius: BorderRadius::all(px(BAR_PX / 2.0)),
                    ..default()
                },
                BackgroundColor(DIM_COLOR.with_alpha(0.5)),
            ));
            spawn_arrow(row, Arrow::Right);
        });
}

/// An arrow's button. Its head is drawn from a box, as the UI font has no such glyph.
fn spawn_arrow(row: &mut ChildSpawnerCommands, arrow: Arrow) {
    let (name, degrees, towards) = match arrow {
        Arrow::Left => ("Tally: a column left", -135.0, -1.0),
        Arrow::Right => ("Tally: a column right", 45.0, 1.0),
    };
    row.spawn((
        Name::new(name),
        arrow,
        Node {
            width: px(BUTTON_PX),
            height: px(BUTTON_PX),
            flex_shrink: 0.0,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        BackgroundColor(PANEL_COLOR),
    ))
    .with_child((
        Node {
            width: px(HEAD_PX),
            height: px(HEAD_PX),
            // The turned corner stands off the box's middle.
            left: px(-towards * HEAD_PX / 4.0),
            border: UiRect {
                top: px(STROKE_PX),
                right: px(STROKE_PX),
                ..default()
            },
            ..default()
        },
        BorderColor::all(TEXT_COLOR),
        UiTransform::from_rotation(Rot2::degrees(degrees)),
        Pickable::IGNORE,
    ))
    .observe(
        move |_: On<PointerClick>,
              mut pages: Query<(&mut TallyPage, &ComputedNode, &ScrollPosition)>| {
            for (mut page, node, position) in &mut pages {
                page.slide(arrow, position.x, hidden_px(node));
            }
        },
    );
}

/// The page is only wider than the window, never taller, so a wheel's turn moves it sideways as
/// a sideways swipe does.
fn scroll_sideways(
    mut scroll: On<PointerScroll>,
    mut pages: Query<(&mut TallyPage, &ComputedNode, &mut ScrollPosition)>,
    line_px: Res<MouseScrollPixelsPerLine>,
) {
    if let Ok((mut page, node, mut position)) = pages.get_mut(scroll.event_target()) {
        scroll.propagate(false);
        page.slide_to = None;
        let delta = scroll.to_pixels(&line_px);
        position.x = (position.x - delta.x - delta.y).clamp(0.0, hidden_px(node));
    }
}

/// Fills the window with whole columns, so that a slide of one ends as it began. The column at
/// the left stays there.
fn fit_columns(
    mut pages: Query<(
        &mut TallyPage,
        &ComputedNode,
        &mut ScrollPosition,
        Option<&Children>,
    )>,
    mut nodes: Query<&mut Node>,
) {
    for (mut page, node, mut position, blocks) in &mut pages {
        let width_px = node.size().x * node.inverse_scale_factor;
        let fitted_px = column_px(width_px);
        if width_px <= 0.0 || (fitted_px - page.column_px).abs() < 0.1 {
            continue;
        }
        let before_px = page.pitch_px();
        page.column_px = fitted_px;
        page.slide_to = None;
        position.x *= page.pitch_px() / before_px;
        for &block in blocks.into_iter().flatten() {
            if let Ok(mut block) = nodes.get_mut(block) {
                block.width = px(fitted_px);
            }
        }
    }
}

/// The left and right arrow keys do as the arrows do; with a modifier they are the browser's.
fn slide_by_keys(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut pages: Query<(&mut TallyPage, &ComputedNode, &ScrollPosition)>,
) {
    let Some(keys) = keys.filter(|k| !k.any_pressed(MODIFIERS)) else {
        return;
    };
    for (key, arrow) in [
        (KeyCode::ArrowLeft, Arrow::Left),
        (KeyCode::ArrowRight, Arrow::Right),
    ] {
        if keys.just_pressed(key) {
            for (mut page, node, position) in &mut pages {
                page.slide(arrow, position.x, hidden_px(node));
            }
        }
    }
}

fn slide_page(mut pages: Query<(&mut TallyPage, &mut ScrollPosition)>, time: Res<Time<Real>>) {
    let closed = 1.0 - (-SLIDE_PER_S * time.delta_secs()).exp();
    for (mut page, mut position) in &mut pages {
        let Some(to) = page.slide_to else {
            continue;
        };
        if (to - position.x).abs() < AT_EDGE_PX {
            position.x = to;
            page.slide_to = None;
        } else {
            position.x += (to - position.x) * closed;
        }
    }
}

/// Shows the row while there is more than the window holds, and dims the arrow with no column
/// left to move to.
fn show_scroll_row(
    pages: Query<(&ComputedNode, &ScrollPosition), With<TallyPage>>,
    mut rows: Query<&mut Visibility, With<ScrollRow>>,
    arrows: Query<(&Arrow, &Children)>,
    mut heads: Query<&mut BorderColor>,
) {
    let Ok((node, position)) = pages.single() else {
        return;
    };
    let hidden_px = hidden_px(node);
    for mut row in &mut rows {
        row.set_if_neq(if hidden_px > AT_EDGE_PX {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for (arrow, children) in &arrows {
        let left_px = match arrow {
            Arrow::Left => position.x,
            Arrow::Right => hidden_px - position.x,
        };
        let alpha = if left_px > AT_EDGE_PX {
            LIVE_ALPHA
        } else {
            SPENT_ALPHA
        };
        let color = BorderColor::all(TEXT_COLOR.with_alpha(alpha));
        for &head in children {
            if let Ok(mut head) = heads.get_mut(head) {
                head.set_if_neq(color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_columns_fill_the_window() {
        for page_px in [286.0, 330.0, 596.0, 1216.0, 1376.0, 2496.0] {
            let column = column_px(page_px);
            assert!(column >= MIN_COLUMN_PX, "{page_px}: {column}");
            let columns = (page_px + COLUMN_GAP_PX) / (column + COLUMN_GAP_PX);
            assert!((columns - columns.round()).abs() < 1e-3, "{page_px}");
        }
        assert_eq!(column_px(1216.0), 286.0);
        // A phone narrower than a column gets one its own width.
        assert_eq!(column_px(250.0), 250.0);
    }

    #[test]
    fn a_slide_is_one_column_and_evens_out_a_page_left_between_two() {
        use Arrow::{Left, Right};
        assert_eq!(next_column_px(0.0, 310.0, Right), 310.0);
        assert_eq!(next_column_px(620.2, 310.0, Right), 930.0);
        assert_eq!(next_column_px(619.8, 310.0, Left), 310.0);
        assert_eq!(next_column_px(400.0, 310.0, Right), 620.0);
        assert_eq!(next_column_px(400.0, 310.0, Left), 310.0);
    }

    /// A page three columns wide in a window of one.
    fn app() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(TallyOpen(true));
        plugin(&mut app);
        app.add_systems(Startup, |mut commands: Commands| {
            commands.spawn(Node::default()).with_children(spawn_page);
        });
        app.update();
        let mut pages = app
            .world_mut()
            .query_filtered::<(Entity, &mut ComputedNode), With<TallyPage>>();
        let (page, mut node) = pages.single_mut(app.world_mut()).unwrap();
        node.size = Vec2::new(286.0, 400.0);
        node.content_size = Vec2::new(906.0, 400.0);
        node.inverse_scale_factor = 1.0;
        (app, page)
    }

    /// Where the page comes to rest.
    fn rest_px(app: &mut App, page: Entity) -> f32 {
        for _ in 0..200 {
            std::thread::sleep(std::time::Duration::from_millis(2));
            app.update();
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .clear();
        }
        app.world().get::<ScrollPosition>(page).unwrap().x
    }

    fn press(app: &mut App, key: KeyCode) {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(key);
        keys.press(key);
    }

    #[test]
    fn the_arrow_keys_slide_a_column_each_and_stop_at_the_ends() {
        let (mut app, page) = app();
        press(&mut app, KeyCode::ArrowLeft);
        assert_eq!(rest_px(&mut app, page), 0.0);
        for rest in [310.0, 620.0, 620.0] {
            press(&mut app, KeyCode::ArrowRight);
            assert_eq!(rest_px(&mut app, page), rest);
        }
        press(&mut app, KeyCode::ArrowLeft);
        assert_eq!(rest_px(&mut app, page), 310.0);
    }

    #[test]
    fn a_second_press_on_the_way_adds_a_column() {
        let mut page = TallyPage {
            column_px: 286.0,
            slide_to: None,
        };
        page.slide(Arrow::Right, 0.0, 2000.0);
        page.slide(Arrow::Right, 40.0, 2000.0);
        assert_eq!(page.slide_to, Some(620.0));
    }
}
