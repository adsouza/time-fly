//! The strip laid out by Bevy's UI (with the real fonts and the slider), the variant's input
//! tracking, and the pointer passing through it (key strip plan, Task 1).

mod climb_buttons;
mod hud_rows;
mod sound_panel;
mod tilt_button;

use std::time::Duration;

use bevy::camera::{ComputedCameraValues, RenderTargetInfo};
use bevy::input::ButtonState;
use bevy::input::keyboard::Key;
use bevy::input::mouse::MouseMotion;
use bevy::input::touch::TouchPhase;
use bevy::picking::DefaultPickingPlugins;
use bevy::time::TimeUpdateStrategy;
use bevy::ui::UiGlobalTransform;
use bevy::ui_widgets::SliderDragState;
use bevy::window::{CursorMoved, ExitCondition, PrimaryWindow, WindowEvent, WindowResolution};
use timefly_core::flight::dive::Dive;

use super::*;
use crate::application::dive::DiveState;
use crate::flight_input::{FlightInputPlugin, FlightIntent};
use crate::scene::fonts::UiFontsPlugin;
use crate::ui::bug_shot::{ShotPending, ShotToast, ToastText, ToastUiPlugin};
use crate::ui::credits::CreditsOpen;
use crate::ui::position::{FlyPlace, Place, ShotWorld};
use crate::ui::slider::{SliderRoot, SliderUiPlugin, TimeSlider};
use crate::ui::{FullScreenOverlay, GUTTER_PX, PointerOverUi, track_pointer_over_ui};

const HEIGHT: u32 = 720;
const STEP: Duration = Duration::from_millis(20);

fn place(world: World) -> Place {
    Place {
        world: match world {
            World::Globe => ShotWorld::Globe,
            World::Region | World::OnWater | World::Underwater => ShotWorld::Region,
        },
        lat_deg: 46.5,
        lon_deg: 10.0,
        altitude_m: 2_000.0,
        heading_deg: 0.0,
        look_pitch_deg: 10.0,
        era_years: 0.0,
    }
}

/// The game's UI as the strip meets it: Bevy's UI layout and picking over a `width` × 720
/// window, the embedded fonts, the time slider and the strip, the fly over the globe.
struct Fixture {
    app: App,
    window: Entity,
    width: u32,
    height: u32,
}

impl Fixture {
    fn new(width: u32) -> Self {
        Self::new_sized(width, HEIGHT)
    }

    fn new_sized(width: u32, height: u32) -> Self {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            TransformPlugin,
            AssetPlugin::default(),
            bevy::image::ImagePlugin::default(),
            bevy::text::TextPlugin,
            bevy::input::InputPlugin,
            WindowPlugin {
                primary_window: None,
                primary_cursor_options: None,
                exit_condition: ExitCondition::DontExit,
                close_when_requested: false,
            },
            bevy::ui::UiPlugin,
            DefaultPickingPlugins,
            // Inherited visibility, which picking and the touch check read.
            bevy::camera::visibility::VisibilityPlugin,
        ))
        // What `UiPlugin`'s image sizing reads (the renderer's plugins add it in the game).
        .init_asset::<bevy::image::TextureAtlasLayout>()
        // What the visibility plugin's mesh systems read (nothing here has a mesh).
        .init_asset::<Mesh>()
        .init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>()
        .add_plugins(UiFontsPlugin)
        .add_plugins((
            crate::time::TimePlugin,
            SliderUiPlugin,
            crate::navigation::TimeSelectionPlugin,
            KeyStripPlugin,
            ToastUiPlugin,
            // The HUD's column with its lines, for the `Ascend` and `Descend` buttons.
            crate::ui::altitude::AltitudeOverlayPlugin,
            crate::ui::throttle::ThrottleOverlayPlugin,
            crate::ui::climb_buttons::ClimbButtonsPlugin,
            crate::ui::hints_tab::HintsTabPlugin,
            crate::ui::tilt_button::TiltButtonPlugin { button: true },
            crate::ui::sound_panel::SoundPanelPlugin,
            crate::ui::caption::CaptionUiPlugin,
        ))
        .add_systems(
            Startup,
            crate::ui::position::spawn_position.after(crate::ui::altitude::spawn_altitude),
        )
        .insert_resource(TimeUpdateStrategy::ManualDuration(STEP))
        .insert_resource(FlyPlace(Some(place(World::Globe))))
        .insert_resource(MacKeys(false));
        let window = app
            .world_mut()
            .spawn((
                Window {
                    resolution: WindowResolution::new(width, height),
                    ..default()
                },
                PrimaryWindow,
            ))
            .id();
        app.world_mut().spawn((Camera2d, Camera::default()));
        let mut fixture = Self {
            app,
            window,
            width,
            height,
        };
        fixture.resize(width);
        fixture.settle();
        fixture
    }

    /// The window and the UI camera's target at `width` × 720 (no renderer computes it here).
    fn resize(&mut self, width: u32) {
        self.width = width;
        let world = self.app.world_mut();
        world
            .get_mut::<Window>(self.window)
            .unwrap()
            .resolution
            .set(width as f32, self.height as f32);
        let mut cameras = world.query::<&mut Camera>();
        for mut camera in cameras.iter_mut(world) {
            camera.computed = ComputedCameraValues {
                target_info: Some(RenderTargetInfo {
                    physical_size: UVec2::new(width, self.height),
                    scale_factor: 1.0,
                }),
                ..default()
            };
        }
    }

    /// Frames for a change to reach the layout (the strip sits on the slider's last layout).
    fn settle(&mut self) {
        for _ in 0..4 {
            self.app.update();
        }
    }

    fn show(&mut self, kind: InputKind, world: World, mac: bool) {
        self.app.insert_resource(LastInput(kind));
        self.app.insert_resource(MacKeys(mac));
        self.app.insert_resource(FlyPlace(Some(place(world))));
        self.app.insert_resource(DiveState {
            dive: if world == World::Underwater {
                Dive::Under { held_s: 0.0 }
            } else {
                Dive::default()
            },
            on_water: world == World::OnWater,
            ..default()
        });
        self.settle();
    }

    fn rect(&self, entity: Entity) -> Rect {
        let world = self.app.world();
        let node = world.get::<ComputedNode>(entity).unwrap();
        let transform = world.get::<UiGlobalTransform>(entity).unwrap();
        let scale = node.inverse_scale_factor;
        Rect::from_center_size(transform.translation * scale, node.size * scale)
    }

    fn rect_of<C: Component>(&mut self) -> Rect {
        let entity = self.single::<C>();
        self.rect(entity)
    }

    fn single<C: Component>(&mut self) -> Entity {
        self.app
            .world_mut()
            .query_filtered::<Entity, With<C>>()
            .single(self.app.world())
            .unwrap()
    }

    /// The strip's hints in order.
    fn hints(&mut self) -> Vec<Entity> {
        let root = self.single::<KeyStrip>();
        let world = self.app.world();
        world
            .get::<Children>(root)
            .map(|children| {
                children
                    .iter()
                    .filter(|e| world.get::<StripHint>(*e).is_some())
                    .collect()
            })
            .unwrap_or_default()
    }

    fn hint_rects(&mut self) -> Vec<Rect> {
        self.hints().into_iter().map(|e| self.rect(e)).collect()
    }

    /// The number of rows the hints lay out in.
    fn rows(&mut self) -> usize {
        let mut tops: Vec<f32> = self.hint_rects().iter().map(|r| r.center().y).collect();
        tops.sort_by(f32::total_cmp);
        tops.dedup_by(|a, b| (*a - *b).abs() < 1.0);
        tops.len()
    }

    /// The hints' bounding box.
    fn row_rect(&mut self) -> Rect {
        self.hint_rects()
            .into_iter()
            .reduce(|a, b| a.union(b))
            .expect("the strip has hints")
    }

    /// Every text under the strip, in order.
    fn texts(&mut self) -> Vec<String> {
        let root = self.single::<KeyStrip>();
        let world = self.app.world();
        let mut out = Vec::new();
        let mut stack = vec![root];
        while let Some(entity) = stack.pop() {
            if let Some(text) = world.get::<Text>(entity) {
                out.push(text.0.clone());
            }
            if let Some(children) = world.get::<Children>(entity) {
                stack.extend(children.iter().rev());
            }
        }
        out
    }

    fn display(&mut self) -> Display {
        let root = self.single::<KeyStrip>();
        self.app.world().get::<Node>(root).unwrap().display
    }

    fn kind(&self) -> InputKind {
        self.app.world().resource::<LastInput>().0
    }

    /// Runs `frames` frames.
    fn run(&mut self, frames: usize) {
        for _ in 0..frames {
            self.app.update();
        }
    }

    fn key(&mut self, key_code: KeyCode, state: ButtonState) {
        let window = self.window;
        self.app.world_mut().write_message(KeyboardInput {
            key_code,
            logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
            state,
            text: None,
            repeat: false,
            window,
        });
        self.app.update();
    }

    fn touch(&mut self, id: u64, phase: TouchPhase, position: Vec2) {
        let window = self.window;
        self.app.world_mut().write_message(TouchInput {
            phase,
            position,
            window,
            force: None,
            id,
        });
        self.app.update();
    }

    /// The cursor moves to `position`, as winit reports it (the message and the window event
    /// picking reads).
    fn cursor(&mut self, position: Vec2) {
        let event = CursorMoved {
            window: self.window,
            position,
            delta: None,
        };
        let world = self.app.world_mut();
        world.write_message(event.clone());
        world.write_message(WindowEvent::CursorMoved(event));
        world
            .get_mut::<Window>(self.window)
            .unwrap()
            .set_cursor_position(Some(position));
        self.app.update();
    }

    fn mouse(&mut self, state: ButtonState, motion: Vec2) {
        self.mouse_button(MouseButton::Left, state, motion);
    }

    fn mouse_button(&mut self, button: MouseButton, state: ButtonState, motion: Vec2) {
        let event = MouseButtonInput {
            button,
            state,
            window: self.window,
        };
        let world = self.app.world_mut();
        world.write_message(event);
        world.write_message(WindowEvent::MouseButtonInput(event));
        if motion != Vec2::ZERO {
            world.write_message(MouseMotion { delta: motion });
        }
        self.app.update();
    }
}

/// Every variant: (input kind, world, Mac keys).
fn variants() -> Vec<(InputKind, World, bool)> {
    let mut all = Vec::new();
    for kind in [InputKind::Keyboard, InputKind::Touch] {
        for world in [
            World::Globe,
            World::Region,
            World::OnWater,
            World::Underwater,
        ] {
            for mac in [false, true] {
                all.push((kind, world, mac));
            }
        }
    }
    all
}

/// The longest variant: Mac keys (`Opt` twice, `Del`) in a region, on the water.
const LONGEST: (InputKind, World, bool) = (InputKind::Keyboard, World::OnWater, true);

/// A window that takes the longest variant on one row.
const WIDE_PX: u32 = 1400;

#[test]
fn the_strip_sits_above_the_slider_in_one_row_in_a_wide_window() {
    let mut f = Fixture::new(WIDE_PX);
    let mut widths = Vec::new();
    for (kind, world, mac) in variants() {
        f.show(kind, world, mac);
        let label = format!("{kind:?} {world:?} mac {mac}");
        assert_eq!(
            f.hints().len(),
            hints(kind, world, mac, KeySet::Unity).len(),
            "{label}"
        );
        assert_eq!(f.rows(), 1, "{label}: one row at {WIDE_PX} px");
        let row = f.row_rect();
        assert!(
            row.min.x >= GUTTER_PX - 0.5 && row.max.x <= WIDE_PX as f32 - GUTTER_PX + 0.5,
            "{label}: {row:?} leaves the gutters"
        );
        assert!(
            (row.center().x - WIDE_PX as f32 / 2.0).abs() < 1.0,
            "{label}: centred, {row:?}"
        );
        let strip = f.rect_of::<KeyStrip>();
        let slider = f.rect_of::<SliderRoot>();
        let gap = slider.min.y - strip.max.y;
        assert!(
            (0.0..=12.0).contains(&gap) && row.max.y <= slider.min.y,
            "{label}: the strip {strip:?} sits on the slider {slider:?} (gap {gap})"
        );
        widths.push((label, row.width()));
    }
    eprintln!("key strip row widths at {WIDE_PX} px: {widths:#?}");
    let longest = widths.iter().map(|(_, w)| *w).fold(0.0_f32, f32::max);
    let (kind, world, mac) = LONGEST;
    let label = format!("{kind:?} {world:?} mac {mac}");
    assert_eq!(
        widths.iter().find(|(l, _)| *l == label).unwrap().1,
        longest,
        "the longest variant is {label}"
    );
}

/// The Minecraft controls' rows fit in one row inside the gutters in a wide window, and follow the
/// mouse's grab.
#[test]
fn the_minecraft_rows_fit_and_follow_the_grab() {
    use crate::flight_input::{ControlScheme, MouseGrab};

    let mut f = Fixture::new(WIDE_PX);
    f.app.insert_resource(ControlScheme::Minecraft);
    for mac in [false, true] {
        for world in [World::Globe, World::Region] {
            for grabbed in [false, true, false] {
                f.app.insert_resource(MouseGrab { grabbed });
                f.show(InputKind::Keyboard, world, mac);
                let label = format!("{world:?} mac {mac} grabbed {grabbed}");
                let keys = KeySet::Minecraft {
                    mouse_grabbed: grabbed,
                };
                assert_eq!(
                    f.hints().len(),
                    hints(InputKind::Keyboard, world, mac, keys).len(),
                    "{label}"
                );
                let texts = f.texts();
                assert!(texts.contains(&"Sprint".to_string()), "{label}: {texts:?}");
                let turn_mod = if mac { "Opt" } else { "Alt" };
                assert!(texts.contains(&"Turn".to_string()), "{label}: {texts:?}");
                assert!(texts.contains(&turn_mod.to_string()), "{label}: {texts:?}");
                assert_eq!(
                    texts.contains(&"Free mouse".to_string()),
                    grabbed,
                    "{label}: {texts:?}"
                );
                assert!(!texts.contains(&"Cruise".to_string()), "{label}: {texts:?}");
                assert_eq!(f.rows(), 1, "{label}: one row at {WIDE_PX} px");
                let row = f.row_rect();
                assert!(
                    row.min.x >= GUTTER_PX - 0.5 && row.max.x <= WIDE_PX as f32 - GUTTER_PX + 0.5,
                    "{label}: {row:?} leaves the gutters"
                );
                assert!(
                    (row.center().x - WIDE_PX as f32 / 2.0).abs() < 1.0,
                    "{label}: {row:?}"
                );
            }
        }
    }
}

#[test]
fn leave_follows_the_world() {
    let mut f = Fixture::new(WIDE_PX);
    for mac in [false, true] {
        let leave = if mac { "Del" } else { "Bksp" };
        for world in [World::Globe, World::Region, World::Globe] {
            f.show(InputKind::Keyboard, world, mac);
            let texts = f.texts();
            let shown = world == World::Region;
            assert_eq!(texts.contains(&"Leave".to_string()), shown, "{world:?}");
            assert_eq!(texts.contains(&leave.to_string()), shown, "{world:?}");
            assert_eq!(f.rows(), 1, "{world:?}");
            let row = f.row_rect();
            assert!(
                (row.center().x - WIDE_PX as f32 / 2.0).abs() < 1.0,
                "{world:?}: {row:?}"
            );
            assert!(row.min.x >= GUTTER_PX - 0.5 && row.max.x <= WIDE_PX as f32 - GUTTER_PX + 0.5);
        }
    }
}

#[test]
fn the_row_wraps_below_its_width_and_unwraps() {
    let mut f = Fixture::new(WIDE_PX);
    let (kind, world, mac) = LONGEST;
    f.show(kind, world, mac);
    assert_eq!(f.rows(), 1);
    f.resize(1000);
    f.settle();
    assert_eq!(f.rows(), 2, "wraps at 1,000 px");
    let row = f.row_rect();
    assert!(
        row.min.x >= GUTTER_PX - 0.5 && row.max.x <= 1000.0 - GUTTER_PX + 0.5,
        "{row:?} overflows"
    );
    let strip = f.rect_of::<KeyStrip>();
    let slider = f.rect_of::<SliderRoot>();
    assert!(strip.max.y <= slider.min.y, "{strip:?} over {slider:?}");
    f.resize(WIDE_PX);
    f.settle();
    assert_eq!(f.rows(), 1, "one row again at {WIDE_PX} px");
}

/// At 1,280 px the globe's hints take one row; a region's, with the flight guide, may take two.
#[test]
fn the_flight_guide_takes_a_region_to_a_second_row_at_most_at_1280() {
    let mut f = Fixture::new(1280);
    for (kind, world, mac) in variants() {
        f.show(kind, world, mac);
        let label = format!("{kind:?} {world:?} mac {mac}");
        let guided = f.texts().contains(&"Flight guide".to_string());
        assert_eq!(
            guided,
            kind == InputKind::Keyboard && world != World::Globe,
            "{label}"
        );
        assert!(f.rows() <= if guided { 2 } else { 1 }, "{label}");
        let row = f.row_rect();
        assert!(
            row.min.x >= GUTTER_PX - 0.5 && row.max.x <= 1280.0 - GUTTER_PX + 0.5,
            "{label}: {row:?} leaves the gutters"
        );
    }
}

#[test]
fn scaling_the_hud_wraps_the_strip_inside_the_scaled_viewport() {
    let mut f = Fixture::new(WIDE_PX);
    let (kind, world, mac) = LONGEST;
    f.show(kind, world, mac);
    assert_eq!(f.rows(), 1);
    f.app.insert_resource(UiScale(1.5));
    f.settle();
    assert!(f.rows() >= 2, "wraps when scaled to 150%");
    let row = f.row_rect();
    let ui_width = WIDE_PX as f32 / 1.5;
    assert!(
        row.min.x >= GUTTER_PX - 0.5 && row.max.x <= ui_width - GUTTER_PX + 0.5,
        "{row:?} overflows {ui_width}"
    );
    let strip = f.rect_of::<KeyStrip>();
    let slider = f.rect_of::<SliderRoot>();
    assert!(strip.max.y <= slider.min.y, "{strip:?} over {slider:?}");
    f.app.insert_resource(UiScale(1.0));
    f.settle();
    assert_eq!(f.rows(), 1, "one row again at 100%");
}

#[test]
fn the_variant_follows_the_last_input() {
    let mut f = Fixture::new(1280);
    assert_eq!(f.kind(), InputKind::Keyboard, "starts as the keys");
    let p = Vec2::new(300.0, 300.0);
    f.touch(0, TouchPhase::Started, p);
    f.touch(0, TouchPhase::Ended, p);
    assert_eq!(f.kind(), InputKind::Touch);
    f.settle();
    assert!(
        f.texts().contains(&"Forward/back".to_string()),
        "{:?}",
        f.texts()
    );
    f.key(KeyCode::KeyA, ButtonState::Pressed);
    f.key(KeyCode::KeyA, ButtonState::Released);
    assert_eq!(f.kind(), InputKind::Keyboard);
    f.settle();
    assert!(f.texts().contains(&"Orbit".to_string()), "{:?}", f.texts());
    // A mouse, long after a touch, is the keys' variant too.
    f.touch(1, TouchPhase::Started, p);
    f.touch(1, TouchPhase::Ended, p);
    assert_eq!(f.kind(), InputKind::Touch);
    f.run(40); // 0.8 s
    f.mouse(ButtonState::Pressed, Vec2::ZERO);
    assert_eq!(f.kind(), InputKind::Keyboard);
}

#[test]
fn a_tap_does_not_flip_back_to_keyboard_through_its_emulated_mouse_events() {
    let mut f = Fixture::new(1280);
    let p = Vec2::new(500.0, 200.0);
    f.touch(0, TouchPhase::Started, p);
    f.touch(0, TouchPhase::Ended, p);
    // What a browser sends after a tap, at the tap's place, within a few frames.
    f.cursor(p);
    f.mouse(ButtonState::Pressed, Vec2::ZERO);
    f.mouse(ButtonState::Released, Vec2::ZERO);
    f.app.world_mut().write_message(MouseWheel {
        unit: bevy::input::mouse::MouseScrollUnit::Line,
        x: 0.0,
        y: 0.0,
        window: f.window,
        phase: bevy::input::touch::TouchPhase::Moved,
    });
    f.run(5);
    assert_eq!(f.kind(), InputKind::Touch);
    // The guard does not hold back a real mouse later: the same press 0.6 s on flips it.
    f.run(30);
    f.mouse(ButtonState::Pressed, Vec2::ZERO);
    assert_eq!(f.kind(), InputKind::Keyboard);
}

/// A drag that starts over the strip turns the view, by mouse and by touch; the same drag over
/// the slider's track does not (the fixture's picking reaches the camera's UI check).
#[test]
fn a_drag_over_the_strip_turns_the_view() {
    let mut f = Fixture::new(1280);
    f.app
        .add_plugins(FlightInputPlugin)
        .init_resource::<PointerOverUi>()
        .add_systems(
            PreUpdate,
            track_pointer_over_ui.after(bevy::picking::PickingSystems::Last),
        );
    f.show(LONGEST.0, LONGEST.1, LONGEST.2);
    let hints = f.hints();
    let over_strip = f.rect(hints[hints.len() / 2]).center();
    let over_slider = f.rect_of::<TimeSlider>().center();
    let look = |f: &Fixture| f.app.world().resource::<FlightIntent>().look_delta;

    let mouse_drag = |f: &mut Fixture, at: Vec2| {
        f.cursor(at);
        f.run(2);
        f.mouse_button(
            MouseButton::Right,
            ButtonState::Pressed,
            Vec2::new(30.0, 0.0),
        );
        let turned = look(f);
        f.mouse_button(MouseButton::Right, ButtonState::Released, Vec2::ZERO);
        f.run(2);
        turned
    };
    assert_eq!(
        mouse_drag(&mut f, over_slider),
        Vec2::ZERO,
        "the fixture's slider keeps the pointer"
    );
    assert_ne!(
        mouse_drag(&mut f, over_strip),
        Vec2::ZERO,
        "the strip lets it through"
    );

    let touch_drag = |f: &mut Fixture, id: u64, at: Vec2| {
        f.touch(id, TouchPhase::Started, at);
        f.touch(id, TouchPhase::Moved, at + Vec2::new(30.0, 0.0));
        let turned = look(f);
        f.touch(id, TouchPhase::Ended, at + Vec2::new(30.0, 0.0));
        f.run(2);
        turned
    };
    assert_eq!(touch_drag(&mut f, 1, over_slider), Vec2::ZERO);
    assert_ne!(touch_drag(&mut f, 2, over_strip), Vec2::ZERO);
}

#[test]
fn every_strip_node_ignores_the_pointer() {
    let mut f = Fixture::new(1280);
    for (kind, world, mac) in variants() {
        f.show(kind, world, mac);
        let root = f.single::<KeyStrip>();
        let world_ref = f.app.world();
        let mut stack = vec![root];
        let mut nodes = 0;
        while let Some(entity) = stack.pop() {
            nodes += 1;
            let pickable = world_ref.get::<Pickable>(entity);
            assert_eq!(
                pickable,
                Some(&Pickable::IGNORE),
                "{entity} takes the pointer"
            );
            if let Some(children) = world_ref.get::<Children>(entity) {
                stack.extend(children.iter());
            }
        }
        assert!(nodes > 10, "{nodes} nodes");
    }
}

#[test]
fn hidden_with_the_hud_and_in_benches() {
    let mut f = Fixture::new(1280);
    assert_eq!(f.display(), Display::Flex, "shown with the fly's place");
    // No world shows the fly: the HUD's readouts hide, and the strip with them.
    f.app.insert_resource(FlyPlace(None));
    f.settle();
    assert_eq!(f.display(), Display::None);
    f.app.insert_resource(FlyPlace(Some(place(World::Region))));
    f.settle();
    assert_eq!(f.display(), Display::Flex);
    // Under the credits.
    f.app.insert_resource(CreditsOpen(true));
    f.settle();
    assert_eq!(f.display(), Display::None);
    f.app.insert_resource(CreditsOpen(false));
    f.settle();
    assert_eq!(f.display(), Display::Flex);
    // Under a full-screen overlay while it shows (the status overlay hides itself by display).
    let overlay = f
        .app
        .world_mut()
        .spawn((FullScreenOverlay, Node::default()))
        .id();
    f.settle();
    assert_eq!(f.display(), Display::None);
    f.app.world_mut().get_mut::<Node>(overlay).unwrap().display = Display::None;
    f.settle();
    assert_eq!(f.display(), Display::Flex);
    f.app.world_mut().despawn(overlay);
    // In the benches.
    f.app.insert_resource(NoKeyStrip);
    f.settle();
    assert_eq!(f.display(), Display::None);
}

/// The game's overlays carry the marker: the globe's status overlay and the crash notice.
#[test]
fn the_status_overlay_is_a_full_screen_overlay() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, crate::ui::status::StatusUiPlugin));
    app.update();
    let marked = app
        .world_mut()
        .query_filtered::<(), (
            With<crate::ui::status::StatusOverlay>,
            With<FullScreenOverlay>,
        )>()
        .iter(app.world())
        .count();
    assert_eq!(marked, 1);
}

#[test]
fn the_web_starts_as_touch_on_a_coarse_pointer_only() {
    assert_eq!(initial_kind(true, false), InputKind::Touch);
    assert_eq!(initial_kind(false, true), InputKind::Keyboard);
    assert_eq!(initial_kind(true, true), InputKind::Keyboard);
    assert_eq!(initial_kind(false, false), InputKind::Keyboard);
}

#[test]
fn the_chips_are_the_ui_colours_made_translucent() {
    use crate::ui::{PANEL_COLOR, TEXT_COLOR};
    assert_eq!(
        CHIP_FILL,
        PANEL_COLOR.with_alpha(crate::ui::slider::IDLE_OPACITY)
    );
    assert_eq!(CHIP_OUTLINE, TEXT_COLOR.with_alpha(0.3));
}

// ---- The time-key hint (key strip plan, Task 2) ----

use super::time_hint::{
    HINT_FADE_IN_S, HINT_FADE_OUT_S, HINT_HOLD_S, TimeHint, TimeKeysLearned, hint_alpha,
};

#[test]
fn the_hint_alpha_follows_the_drag_and_the_release() {
    let table: [(Option<f32>, Option<f32>, f32); 8] = [
        (Some(0.0), None, 0.0),
        (Some(0.1), None, 0.5),
        (Some(0.2), None, 1.0),
        (Some(10.0), None, 1.0),
        (Some(10.0), Some(1.9), 1.0),
        (Some(10.0), Some(2.25), 0.5),
        (Some(10.0), Some(2.6), 0.0),
        (None, None, 0.0),
    ];
    for (start, release, want) in table {
        let got = hint_alpha(start, release);
        assert!(
            (got - want).abs() < 1e-5,
            "start {start:?}, release {release:?}: {got} != {want}"
        );
    }
    assert_eq!(
        (HINT_FADE_IN_S, HINT_HOLD_S, HINT_FADE_OUT_S),
        (0.2, 2.0, 0.5)
    );
    // A release before the fade-in ends lets it finish fading in (the hold follows).
    let early = hint_alpha(Some(0.1), Some(0.0));
    assert!((early - 0.5).abs() < 1e-5, "{early}");
}

impl Fixture {
    fn drag_slider(&mut self, dragging: bool) {
        let slider = self.single::<TimeSlider>();
        self.app
            .world_mut()
            .get_mut::<SliderDragState>(slider)
            .unwrap()
            .dragging = dragging;
    }

    fn hint_display(&mut self) -> Display {
        let hint = self.single::<TimeHint>();
        self.app.world().get::<Node>(hint).unwrap().display
    }

    /// The text alpha of the hint's words, and every colour's alpha under it.
    fn hint_alphas(&mut self) -> Vec<f32> {
        let root = self.single::<TimeHint>();
        let world = self.app.world();
        let mut out = Vec::new();
        let mut stack = vec![root];
        while let Some(entity) = stack.pop() {
            if let Some(text) = world.get::<TextColor>(entity) {
                out.push(text.0.alpha());
            }
            if let Some(background) = world.get::<BackgroundColor>(entity) {
                out.push(background.0.alpha());
            }
            if let Some(children) = world.get::<Children>(entity) {
                stack.extend(children.iter());
            }
        }
        out
    }

    fn hint_texts(&mut self) -> Vec<String> {
        let root = self.single::<TimeHint>();
        let world = self.app.world();
        let mut out = Vec::new();
        let mut stack = vec![root];
        while let Some(entity) = stack.pop() {
            if let Some(text) = world.get::<Text>(entity) {
                out.push(text.0.clone());
            }
            if let Some(children) = world.get::<Children>(entity) {
                stack.extend(children.iter().rev());
            }
        }
        out
    }
}

#[test]
fn the_hint_shows_while_dragging() {
    let mut f = Fixture::new(1280);
    assert_eq!(f.hint_display(), Display::None, "hidden before a drag");
    f.drag_slider(true);
    f.run(3);
    assert_eq!(f.hint_display(), Display::Flex);
    // (Text nodes also carry a transparent background: only the drawn colours count.)
    let early: Vec<f32> = f.hint_alphas().into_iter().filter(|a| *a > 0.0).collect();
    assert!(
        !early.is_empty() && early.iter().all(|a| *a < 0.8),
        "fading in: {early:?}"
    );
    f.run(15); // 0.3 s in
    let texts = f.hint_texts();
    for want in ["[", "Older", "]", "Newer"] {
        assert!(texts.contains(&want.to_string()), "{want} in {texts:?}");
    }
    // The words reach their steady alpha.
    let full = f.hint_alphas();
    assert!(
        full.iter().any(|a| (*a - 0.8).abs() < 1e-3),
        "steady text alpha: {full:?}"
    );
    // Held 2 s after the release, then gone.
    f.drag_slider(false);
    f.run(90); // 1.8 s
    assert_eq!(f.hint_display(), Display::Flex, "holds after the release");
    f.run(60); // 3.0 s
    assert_eq!(f.hint_display(), Display::None, "fades out");
    // A second drag shows it again.
    f.drag_slider(true);
    f.run(15);
    assert_eq!(f.hint_display(), Display::Flex);
}

#[test]
fn a_second_drag_resumes_the_hint_fade() {
    let mut f = Fixture::new(1280);
    let peak = |f: &mut Fixture| f.hint_alphas().into_iter().fold(0.0, f32::max);
    f.drag_slider(true);
    f.run(15);
    let full = peak(&mut f);
    f.drag_slider(false);
    f.run(114);
    let fading = peak(&mut f);
    assert!(fading > 0.0 && fading < full * 0.75);
    f.drag_slider(true);
    f.run(1);
    let resumed = peak(&mut f);
    assert!((resumed - fading).abs() < full * 0.1);
    f.run(2);
    assert!(peak(&mut f) > resumed);
    f.run(15);
    assert_eq!(peak(&mut f), full);
}

#[test]
fn no_hint_after_a_bracket_key() {
    for key in [KeyCode::BracketLeft, KeyCode::BracketRight] {
        let mut f = Fixture::new(1280);
        f.key(key, ButtonState::Pressed);
        f.key(key, ButtonState::Released);
        assert!(f.app.world().resource::<TimeKeysLearned>().0, "{key:?}");
        f.drag_slider(true);
        f.run(15);
        assert_eq!(f.hint_display(), Display::None, "{key:?}: no hint");
    }
    // Another key does not count.
    let mut f = Fixture::new(1280);
    f.key(KeyCode::KeyA, ButtonState::Pressed);
    f.key(KeyCode::KeyA, ButtonState::Released);
    assert!(!f.app.world().resource::<TimeKeysLearned>().0);
    f.drag_slider(true);
    f.run(15);
    assert_eq!(f.hint_display(), Display::Flex);
}

#[test]
fn no_hint_in_the_touch_variant() {
    let mut f = Fixture::new(1280);
    f.show(InputKind::Touch, World::Globe, false);
    f.drag_slider(true);
    f.run(15);
    assert_eq!(f.hint_display(), Display::None);
    // Back to the keys: the drag in progress shows it.
    f.app.insert_resource(LastInput(InputKind::Keyboard));
    f.run(15);
    assert_eq!(f.hint_display(), Display::Flex);
}

#[test]
fn the_hint_hides_where_the_strip_hides() {
    let mut f = Fixture::new(1280);
    f.drag_slider(true);
    f.run(15);
    assert_eq!(f.hint_display(), Display::Flex);
    f.app.insert_resource(CreditsOpen(true));
    f.run(3);
    assert_eq!(f.hint_display(), Display::None, "under the credits");
    f.app.insert_resource(CreditsOpen(false));
    f.app.insert_resource(FlyPlace(None));
    f.run(3);
    assert_eq!(f.hint_display(), Display::None, "with the HUD hidden");
    f.app.insert_resource(FlyPlace(Some(place(World::Globe))));
    f.app.insert_resource(NoKeyStrip);
    f.run(3);
    assert_eq!(f.hint_display(), Display::None, "in a bench");
}

#[test]
fn the_hint_sits_above_the_centre() {
    for (width, height) in [(1280, 720), (700, 720), (1280, 600)] {
        let mut f = Fixture::new_sized(width, height);
        f.drag_slider(true);
        f.run(15);
        let rect = f.rect_of::<TimeHint>();
        assert!(rect.height() > 0.0, "{rect:?} laid out");
        assert!(
            rect.max.y < height as f32 / 2.0,
            "{rect:?} reaches the window's centre"
        );
        // Clear of the centred reconstruct line (40 % down) too.
        assert!(rect.max.y <= height as f32 * 0.4, "{rect:?} overlaps it");
        assert!(
            (rect.center().x - width as f32 / 2.0).abs() < 1.0,
            "centred {rect:?}"
        );
    }
}

#[test]
fn every_hint_node_ignores_the_pointer() {
    let mut f = Fixture::new(1280);
    let root = f.single::<TimeHint>();
    let world = f.app.world();
    let mut stack = vec![root];
    let mut nodes = 0;
    while let Some(entity) = stack.pop() {
        if world.get::<Node>(entity).is_some() {
            nodes += 1;
            assert_eq!(world.get::<Pickable>(entity), Some(&Pickable::IGNORE));
        }
        if let Some(children) = world.get::<Children>(entity) {
            stack.extend(children.iter());
        }
    }
    assert!(nodes > 6, "{nodes} nodes");
}

/// The path the toast names after a shot (long, so it spans the window).
const TOAST_TEXT: &str = "Saved /Users/someone/Pictures/Time Fly/timefly_20261130-120000_46.500N_10.000E_2000m_h000_p10_0y_globe.png";

impl Fixture {
    /// Shows the toast now and lays it out.
    fn show_toast(&mut self) {
        let now = self.app.world().resource::<Time<Real>>().elapsed_secs_f64();
        self.app
            .world_mut()
            .resource_mut::<ShotToast>()
            .show(TOAST_TEXT.to_string(), now);
        self.run(6);
    }
}

/// F12 with the strip showing: the toast clears the strip, one row and two (bug shot toast
/// vs the key strip, final review).
#[test]
fn the_toast_clears_the_strip_in_one_row_and_two() {
    for width in [1280, 1000] {
        let mut f = Fixture::new(width);
        let strip_before = f.rect_of::<KeyStrip>();
        f.show_toast();
        let strip = f.rect_of::<KeyStrip>();
        let toast = f.rect_of::<ToastText>();
        let root = f.single::<KeyStrip>();
        assert_eq!(
            f.app.world().get::<Node>(root).unwrap().display,
            Display::Flex
        );
        assert!(toast.height() > 0.0, "{toast:?} laid out");
        assert!(
            toast.intersect(strip).is_empty(),
            "{width}: toast {toast:?} overlaps strip {strip:?} (before {strip_before:?})"
        );
        assert!(
            toast.max.y <= strip.min.y,
            "{width}: the toast is above the strip"
        );
        // The toast draws over the strip's layer, not under it.
        let toast_root = f.single::<crate::ui::bug_shot::ToastRoot>();
        assert!(
            f.app
                .world()
                .get::<GlobalZIndex>(toast_root)
                .is_some_and(|z| z.0 > 0),
            "{width}: a global z-index above the strip"
        );
    }
    // With the strip hidden the toast keeps its place above the slider.
    let mut f = Fixture::new(1280);
    f.app.insert_resource(NoKeyStrip);
    f.show_toast();
    let slider = f.rect_of::<SliderRoot>();
    let toast = f.rect_of::<ToastText>();
    assert!(toast.max.y <= slider.min.y, "{toast:?} over {slider:?}");
}

/// The strip hides while a bug shot is pending (so it is not in the picture) and returns
/// after the capture.
#[test]
fn the_strip_hides_while_a_shot_is_pending() {
    let mut f = Fixture::new(1280);
    let display = |f: &mut Fixture| {
        let strip = f.single::<KeyStrip>();
        f.app.world().get::<Node>(strip).unwrap().display
    };
    assert_eq!(display(&mut f), Display::Flex);
    let now = f.app.world().resource::<Time<Real>>().elapsed_secs_f64();
    f.app.insert_resource(ShotPending(Some(now)));
    f.run(3);
    assert_eq!(display(&mut f), Display::None, "pending");
    f.app.insert_resource(ShotPending(None));
    f.run(3);
    assert_eq!(display(&mut f), Display::Flex, "after the capture");
    // A shot that never resolves gives up (as the toast does) and the strip returns.
    f.app.insert_resource(ShotPending(Some(now)));
    f.run(3);
    assert_eq!(display(&mut f), Display::None);
    f.run(300);
    assert_eq!(display(&mut f), Display::Flex, "given up");
}
