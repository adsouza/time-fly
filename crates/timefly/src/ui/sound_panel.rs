//! The touchscreens' sound controls (owner, 2026-12-24): a loudspeaker at the top centre, below
//! `Enable tilt to steer` while that shows, that opens an upright slider each for the ambient sound
//! (the music with it) and the sound effects. Its waves go when nothing is heard.
//!
//! It shows with the other touch controls, on a launch that makes sound. Another tap on it closes
//! the sliders, and so does a touch anywhere else.
use bevy::asset::RenderAssetUsages;
use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::window::PrimaryWindow;

use super::climb_buttons::{PILL_HEIGHT_PX, REACH_PX, TouchControls, set_display};
use super::fps::CornerReadout;
use super::hud_rows::{HudRow, laid_rect};
use super::key_strip::KeyStrip;
use super::tilt_button::{self, TiltButton};
use super::{BlocksCamera, GUTTER_PX, HUD_READOUT_COLOR, PANEL_COLOR, TEXT_COLOR};
use crate::audio::mix::VOLUME_STEPS;
use crate::audio::{SoundKind, SoundLevels};
use crate::device_tilt::is_sideways;
use crate::scene::fonts::FontRole;

pub(super) const BUTTON_WIDTH_PX: f32 = 44.0;
/// Where the buttons at the top centre start: high enough to end above the corner's second readout.
pub(super) const TOP_PX: f32 = 8.0;
const ICON_PX: f32 = 18.0;
const ICON_TEXELS: u32 = 72;
/// Between the button and what is above and below it.
pub(super) const GAP_PX: f32 = 6.0;
/// Where the lower of the two buttons at the top centre ends.
pub(super) const ENDS_PX: f32 = TOP_PX + 2.0 * PILL_HEIGHT_PX + GAP_PX;
/// On a lower screen the loudspeaker goes to the right of the tilt button, to leave the middle of
/// the screen clear.
const BESIDE_BELOW_HEIGHT_PX: f32 = 300.0;
/// Between the button and what is beside it.
const BESIDE_GAP_PX: f32 = 4.0;
/// The lowest sideways screen where the sliders fit between the button and the time slider.
const SLIDERS_BELOW_HEIGHT_PX: f32 = 373.0;
const FONT_PX: f32 = 13.0;
/// A slider's width: both fit between the readouts on a phone held upright.
const COLUMN_PX: f32 = 56.0;
const PANEL_WIDTH_PX: f32 = 2.0 * COLUMN_PX + 4.0;
const RAIL_PX: f32 = 100.0;
const RAIL_WIDTH_PX: f32 = 4.0;
const THUMB_PX: f32 = 18.0;
/// What takes a finger above and below the rail.
const RAIL_ENDS_PX: f32 = 14.0;

const KINDS: [SoundKind; 2] = [SoundKind::Ambient, SoundKind::Effects];

/// Owner, 2026-12-24.
pub(super) const fn label(kind: SoundKind) -> &'static str {
    match kind {
        SoundKind::Ambient => "Ambient sound",
        SoundKind::Effects => "Sound effects",
    }
}

/// Whether the sliders are open.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct SoundPanelOpen(pub(super) bool);

#[derive(Component)]
struct SoundRoot;

#[derive(Component)]
pub(super) struct SoundButton;

#[derive(Component)]
pub(super) struct SoundPanel;

/// The loudspeaker, by whether it shows while something is heard.
#[derive(Component)]
struct Speaker {
    heard: bool,
}

/// What takes the finger for `kind`'s slider.
#[derive(Component, Clone, Copy)]
pub(super) struct Track(pub(super) SoundKind);

#[derive(Component)]
struct Fill(SoundKind);

#[derive(Component)]
pub(super) struct Thumb(pub(super) SoundKind);

pub(super) struct SoundPanelPlugin;

impl Plugin for SoundPanelPlugin {
    #[tracing::instrument(name = "SoundPanelPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<SoundPanelOpen>()
            .add_message::<TouchInput>()
            .add_systems(Startup, spawn)
            .add_systems(Update, close_on_a_touch_elsewhere)
            .add_systems(
                PostUpdate,
                (show, place, show_levels)
                    .chain()
                    .before(bevy::ui::UiSystems::Prepare),
            );
    }
}

fn spawn(mut commands: Commands, mut images: Option<ResMut<Assets<Image>>>) {
    commands
        .spawn((
            Name::new("Sound controls"),
            SoundRoot,
            GlobalZIndex(11),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|root| {
            spawn_button(root, images.as_deref_mut());
            root.spawn((
                Name::new("Sound sliders"),
                SoundPanel,
                BlocksCamera,
                Pickable::default(),
                Node {
                    // The button's reach is above it.
                    margin: UiRect::top(px(GAP_PX - REACH_PX.y)),
                    // The rail's lower end has its own.
                    padding: UiRect::new(px(2), px(2), px(8), px(0)),
                    border_radius: BorderRadius::all(px(8)),
                    display: Display::None,
                    ..default()
                },
                // On a narrow phone it lies over the HUD's lines.
                BackgroundColor(PANEL_COLOR.with_alpha(1.0)),
            ))
            .with_children(|panel| {
                for kind in KINDS {
                    spawn_slider(panel, kind);
                }
            });
        });
}

fn spawn_button(root: &mut ChildSpawnerCommands, mut images: Option<&mut Assets<Image>>) {
    root.spawn((
        Name::new("Sound button"),
        SoundButton,
        BlocksCamera,
        Pickable::default(),
        Node {
            padding: UiRect::axes(px(REACH_PX.x), px(REACH_PX.y)),
            ..default()
        },
    ))
    .with_children(|button| {
        button
            .spawn((
                Node {
                    width: px(BUTTON_WIDTH_PX),
                    height: px(PILL_HEIGHT_PX),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(px(PILL_HEIGHT_PX / 2.0)),
                    ..default()
                },
                BackgroundColor(HUD_READOUT_COLOR),
                Pickable::IGNORE,
            ))
            .with_children(|pill| {
                for heard in [true, false] {
                    let icon = images.as_deref_mut().map_or_else(ImageNode::default, |i| {
                        ImageNode::new(i.add(speaker(heard))).with_color(TEXT_COLOR)
                    });
                    pill.spawn((
                        Speaker { heard },
                        icon,
                        Node {
                            width: px(ICON_PX),
                            height: px(ICON_PX),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ));
                }
            });
    })
    .observe(|_: On<PointerClick>, mut open: ResMut<SoundPanelOpen>| open.0 = !open.0);
}

fn spawn_slider(panel: &mut ChildSpawnerCommands, kind: SoundKind) {
    panel
        .spawn((
            Node {
                width: px(COLUMN_PX),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|column| {
            column.spawn((
                Text::new(label(kind)),
                FontRole::Ui.text_font(FONT_PX),
                TextColor(TEXT_COLOR),
                // One word to a line.
                TextLayout::justify(Justify::Center),
                Pickable::IGNORE,
            ));
            column
                .spawn((
                    Track(kind),
                    Pickable::default(),
                    Node {
                        width: percent(100),
                        height: px(RAIL_PX + 2.0 * RAIL_ENDS_PX),
                        ..default()
                    },
                ))
                .with_children(|track| {
                    let bar = |height: f32| Node {
                        position_type: PositionType::Absolute,
                        left: px((COLUMN_PX - RAIL_WIDTH_PX) * 0.5),
                        bottom: px(RAIL_ENDS_PX),
                        width: px(RAIL_WIDTH_PX),
                        height: px(height),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    };
                    track.spawn((
                        bar(RAIL_PX),
                        BackgroundColor(TEXT_COLOR.with_alpha(0.3)),
                        Pickable::IGNORE,
                    ));
                    track.spawn((
                        Fill(kind),
                        bar(0.0),
                        BackgroundColor(TEXT_COLOR),
                        Pickable::IGNORE,
                    ));
                    track.spawn((
                        Thumb(kind),
                        Node {
                            position_type: PositionType::Absolute,
                            left: px((COLUMN_PX - THUMB_PX) * 0.5),
                            bottom: px(RAIL_ENDS_PX - THUMB_PX * 0.5),
                            width: px(THUMB_PX),
                            height: px(THUMB_PX),
                            border_radius: BorderRadius::MAX,
                            ..default()
                        },
                        BackgroundColor(TEXT_COLOR),
                        Pickable::IGNORE,
                    ));
                })
                .observe(
                    |on: On<PointerPress>, tracks: Tracks, levels: SoundLevels| {
                        slide(on.event_target(), on.pointer.position, &tracks, levels);
                    },
                )
                .observe(|on: On<PointerDrag>, tracks: Tracks, levels: SoundLevels| {
                    slide(on.event_target(), on.pointer.position, &tracks, levels);
                });
        });
}

type Tracks<'w, 's> = Query<
    'w,
    's,
    (
        &'static Track,
        &'static ComputedNode,
        &'static UiGlobalTransform,
    ),
>;

fn slide(track: Entity, at: Vec2, tracks: &Tracks, mut levels: SoundLevels) {
    let Ok((&Track(kind), laid, place)) = tracks.get(track) else {
        return;
    };
    let middle = place.translation.y * laid.inverse_scale_factor;
    levels.set(kind, level_at(middle - at.y));
}

/// The level for a finger `up` px above a slider's middle.
fn level_at(up: f32) -> u8 {
    let along = (up / RAIL_PX + 0.5).clamp(0.0, 1.0);
    (along * f32::from(VOLUME_STEPS)).round() as u8
}

type ButtonOrPanel = Or<(With<SoundButton>, With<SoundPanel>)>;

fn close_on_a_touch_elsewhere(
    mut touches: MessageReader<TouchInput>,
    controls: Query<(&ComputedNode, &UiGlobalTransform), ButtonOrPanel>,
    mut open: ResMut<SoundPanelOpen>,
) {
    for touch in touches.read() {
        let on_it = controls.iter().any(|(node, place)| {
            node.size.x > 0.0
                && node.contains_point(*place, touch.position / node.inverse_scale_factor)
        });
        if touch.phase == TouchPhase::Started && !on_it {
            open.set_if_neq(SoundPanelOpen(false));
        }
    }
}

type RootNode = (
    With<SoundRoot>,
    Without<SoundPanel>,
    Without<TiltButton>,
    Without<KeyStrip>,
);

type PanelNode = (With<SoundPanel>, Without<TiltButton>, Without<KeyStrip>);

fn show(
    touch: TouchControls,
    levels: SoundLevels,
    mut open: ResMut<SoundPanelOpen>,
    mut root: Single<&mut Node, RootNode>,
    mut panel: Single<&mut Node, PanelNode>,
) {
    let shown = touch.show() && levels.level(SoundKind::Effects).is_some();
    if !shown {
        open.set_if_neq(SoundPanelOpen(false));
    }
    set_display(&mut root, shown);
    set_display(&mut panel, open.0);
}

/// The middle and the top of the button's pill on a phone held upright, between the `column`'s
/// first line and the `corner`'s first readout, or where they leave no room (with the phone's text
/// set large) in the corner, below its readouts.
fn upright_place(width: f32, column: &[Rect], corner: &[Rect]) -> Vec2 {
    let pill_ends = TOP_PX + PILL_HEIGHT_PX;
    let first = |rects: &[Rect]| {
        let beside = rects
            .iter()
            .filter(|r| !r.is_empty() && r.min.y < pill_ends);
        beside.copied().reduce(|a, b| a.union(b))
    };
    let room = |end: f32| end + BESIDE_GAP_PX + BUTTON_WIDTH_PX * 0.5;
    let least = first(column).map_or(0.0, |r| room(r.max.x));
    let most = width - first(corner).map_or(0.0, |r| room(width - r.min.x));
    if least <= most {
        return Vec2::new((width * 0.5).clamp(least, most), TOP_PX);
    }
    let below = corner.iter().map(|r| r.max.y).fold(0.0, f32::max);
    Vec2::new(
        width - GUTTER_PX - BUTTON_WIDTH_PX * 0.5,
        below.max(pill_ends) + GAP_PX,
    )
}

type Laid = (
    &'static ComputedNode,
    &'static UiGlobalTransform,
    &'static InheritedVisibility,
);

fn place(
    window: Query<&Window, With<PrimaryWindow>>,
    tilt: Query<&Node, With<TiltButton>>,
    column: Query<Laid, With<HudRow>>,
    corner: Query<Laid, With<CornerReadout>>,
    mut root: Single<&mut Node, RootNode>,
    mut panel: Single<&mut Node, PanelNode>,
) {
    let Ok(window) = window.single() else {
        return;
    };
    let width = window.width();
    let sideways = is_sideways(window);
    let tilt = tilt.iter().find(|n| n.display != Display::None);
    let seen = |(laid, at, seen): (&ComputedNode, &UiGlobalTransform, &InheritedVisibility)| {
        seen.get().then(|| laid_rect(laid, at))
    };
    let beside_tilt = |left: f32| {
        let x = left + REACH_PX.x + tilt_button::WIDTH_PX + GAP_PX;
        let readouts = corner.iter().filter_map(seen);
        let readouts = readouts.filter(|r| !r.is_empty() && r.min.y < TOP_PX + PILL_HEIGHT_PX);
        let end = readouts.map(|r| r.min.x).fold(width, f32::min);
        let low = window.height() < BESIDE_BELOW_HEIGHT_PX;
        (low && x + BUTTON_WIDTH_PX + BESIDE_GAP_PX <= end)
            .then_some(Vec2::new(x + BUTTON_WIDTH_PX * 0.5, TOP_PX))
    };
    let mut on_its_own = tilt.is_none();
    let pill = match tilt.map(|n| n.left) {
        Some(Val::Px(left)) if let Some(pill) = beside_tilt(left) => {
            on_its_own = true;
            pill
        }
        // Under the middle of the tilt button, wherever that is.
        Some(Val::Px(left)) => Vec2::new(
            left + REACH_PX.x + tilt_button::WIDTH_PX * 0.5,
            TOP_PX + PILL_HEIGHT_PX + GAP_PX,
        ),
        _ if sideways => Vec2::new(width * 0.5, TOP_PX),
        _ => {
            let column: Vec<_> = column.iter().filter_map(seen).collect();
            let corner: Vec<_> = corner.iter().filter_map(seen).collect();
            upright_place(width, &column, &corner)
        }
    };
    // The button is in the middle of the root.
    let off = 2.0 * pill.x - width;
    let (left, right) = (off.max(0.0), (-off).max(0.0));
    let top = pill.y - REACH_PX.y;
    if (root.top, root.left, root.right) != (px(top), px(left), px(right)) {
        (root.top, root.left, root.right) = (px(top), px(left), px(right));
    }
    // On a low screen the sliders go beside the buttons.
    let aside = if sideways && window.height() < SLIDERS_BELOW_HEIGHT_PX {
        let buttons = if on_its_own {
            BUTTON_WIDTH_PX
        } else {
            tilt_button::WIDTH_PX
        };
        let beside = pill.x + buttons * 0.5 + GAP_PX - left;
        (PositionType::Absolute, px(beside), px(TOP_PX - top))
    } else {
        let half = PANEL_WIDTH_PX * 0.5 + BESIDE_GAP_PX;
        let middle = pill.x.clamp(half, (width - half).max(half));
        (PositionType::Relative, px(middle - pill.x), auto())
    };
    if (panel.position_type, panel.left, panel.top) != aside {
        (panel.position_type, panel.left, panel.top) = aside;
    }
}

type FillNode = (With<Fill>, Without<Thumb>, Without<Speaker>);

fn show_levels(
    levels: SoundLevels,
    mut fills: Query<(&Fill, &mut Node), FillNode>,
    mut thumbs: Query<(&Thumb, &mut Node), Without<Speaker>>,
    mut speakers: Query<(&Speaker, &mut Node)>,
) {
    let along = |kind| {
        let level = f32::from(levels.level(kind).unwrap_or(0));
        RAIL_PX * level / f32::from(VOLUME_STEPS)
    };
    for (&Fill(kind), mut node) in &mut fills {
        let height = px(along(kind));
        if node.height != height {
            node.height = height;
        }
    }
    for (&Thumb(kind), mut node) in &mut thumbs {
        let bottom = px(RAIL_ENDS_PX + along(kind) - THUMB_PX * 0.5);
        if node.bottom != bottom {
            node.bottom = bottom;
        }
    }
    let heard = KINDS.iter().any(|&kind| along(kind) > 0.0);
    for (speaker, mut node) in &mut speakers {
        set_display(&mut node, speaker.heard == heard);
    }
}

/// A loudspeaker, with two waves while it is `heard` (the UI font has no such glyph).
fn speaker(heard: bool) -> Image {
    /// Texels an edge fades over.
    const SOFT: f32 = 1.2;
    let scale = 24.0 / ICON_TEXELS as f32;
    let mut rgba = Vec::with_capacity((ICON_TEXELS * ICON_TEXELS * 4) as usize);
    for y in 0..ICON_TEXELS {
        for x in 0..ICON_TEXELS {
            // On a square of 24, its middle at the origin.
            let at = (Vec2::new(x as f32, y as f32) + 0.5) * scale - 12.0;
            // How far inside a part of it this is.
            let body = (at.x + 10.0).min(-5.0 - at.x).min(3.0 - at.y.abs());
            let cone = (at.x + 6.0).min(-at.x).min(at.x + 9.0 - at.y.abs());
            let from = at - Vec2::new(-1.0, 0.0);
            let wave = |radius: f32| {
                let ahead = from.x - from.y.abs();
                (1.0 - (from.length() - radius).abs()).min(ahead)
            };
            let mut inside = body.max(cone);
            if heard {
                inside = inside.max(wave(5.0)).max(wave(9.5));
            }
            let alpha = (inside / (scale * SOFT) + 0.5).clamp(0.0, 1.0);
            rgba.extend_from_slice(&[255, 255, 255, (alpha * 255.0) as u8]);
        }
    }
    Image::new(
        Extent3d {
            width: ICON_TEXELS,
            height: ICON_TEXELS,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}
