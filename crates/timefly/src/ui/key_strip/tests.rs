//! The strip laid out by Bevy's UI (with the real fonts and the slider), the variant's input
//! tracking, and the pointer passing through it (key strip plan, Task 1).

use std::time::Duration;

use bevy::camera::{ComputedCameraValues, RenderTargetInfo};
use bevy::input::ButtonState;
use bevy::input::keyboard::Key;
use bevy::input::mouse::MouseMotion;
use bevy::input::touch::TouchPhase;
use bevy::picking::DefaultPickingPlugins;
use bevy::time::TimeUpdateStrategy;
use bevy::ui::UiGlobalTransform;
use bevy::window::{CursorMoved, ExitCondition, PrimaryWindow, WindowEvent, WindowResolution};

use super::*;
use crate::flight_input::{FlightInputPlugin, FlightIntent};
use crate::ui::credits::CreditsOpen;
use crate::ui::fonts::UiFontsPlugin;
use crate::ui::position::{FlyPlace, Place, ShotWorld};
use crate::ui::slider::{SliderRoot, SliderUiPlugin, TimeSlider};
use crate::ui::{FullScreenOverlay, GUTTER_PX, PointerOverUi, track_pointer_over_ui};

const HEIGHT: u32 = 720;
const STEP: Duration = Duration::from_millis(20);

fn place(world: World) -> Place {
    Place {
        world: match world {
            World::Globe => ShotWorld::Globe,
            World::Region => ShotWorld::Region,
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
}

impl Fixture {
    fn new(width: u32) -> Self {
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
        .add_plugins((crate::time::TimePlugin, SliderUiPlugin, KeyStripPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(STEP))
        .insert_resource(FlyPlace(Some(place(World::Globe))))
        .insert_resource(MacKeys(false));
        let window = app
            .world_mut()
            .spawn((
                Window {
                    resolution: WindowResolution::new(width, HEIGHT),
                    ..default()
                },
                PrimaryWindow,
            ))
            .id();
        app.world_mut().spawn((Camera2d, Camera::default()));
        let mut fixture = Self { app, window, width };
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
            .set(width as f32, HEIGHT as f32);
        let mut cameras = world.query::<&mut Camera>();
        for mut camera in cameras.iter_mut(world) {
            camera.computed = ComputedCameraValues {
                target_info: Some(RenderTargetInfo {
                    physical_size: UVec2::new(width, HEIGHT),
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
        let event = MouseButtonInput {
            button: MouseButton::Left,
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
        for world in [World::Globe, World::Region] {
            for mac in [false, true] {
                all.push((kind, world, mac));
            }
        }
    }
    all
}

/// The longest variant: the keys off a Mac (`Ctrl`, `Bksp`) in a region.
const LONGEST: (InputKind, World, bool) = (InputKind::Keyboard, World::Region, false);

#[test]
fn the_strip_sits_above_the_slider_in_one_row_at_1280() {
    let mut f = Fixture::new(1280);
    let mut widths = Vec::new();
    for (kind, world, mac) in variants() {
        f.show(kind, world, mac);
        let label = format!("{kind:?} {world:?} mac {mac}");
        assert_eq!(f.hints().len(), hints(kind, world, mac).len(), "{label}");
        assert_eq!(f.rows(), 1, "{label}: one row at 1,280 px");
        let row = f.row_rect();
        assert!(
            row.min.x >= GUTTER_PX - 0.5 && row.max.x <= 1280.0 - GUTTER_PX + 0.5,
            "{label}: {row:?} leaves the gutters"
        );
        assert!(
            (row.center().x - 640.0).abs() < 1.0,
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
    eprintln!("key strip row widths at 1280 px: {widths:#?}");
    let longest = widths.iter().map(|(_, w)| *w).fold(0.0_f32, f32::max);
    let (kind, world, mac) = LONGEST;
    let label = format!("{kind:?} {world:?} mac {mac}");
    assert_eq!(
        widths.iter().find(|(l, _)| *l == label).unwrap().1,
        longest,
        "the longest variant is {label}"
    );
}

#[test]
fn leave_follows_the_world() {
    let mut f = Fixture::new(1280);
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
            assert!((row.center().x - 640.0).abs() < 1.0, "{world:?}: {row:?}");
            assert!(row.min.x >= GUTTER_PX - 0.5 && row.max.x <= 1280.0 - GUTTER_PX + 0.5);
        }
    }
}

#[test]
fn the_row_wraps_below_its_width_and_unwraps() {
    let mut f = Fixture::new(1280);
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
    f.resize(1280);
    f.settle();
    assert_eq!(f.rows(), 1, "one row again at 1,280 px");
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
        f.texts().contains(&"Turn & look".to_string()),
        "{:?}",
        f.texts()
    );
    f.key(KeyCode::KeyA, ButtonState::Pressed);
    f.key(KeyCode::KeyA, ButtonState::Released);
    assert_eq!(f.kind(), InputKind::Keyboard);
    f.settle();
    assert!(f.texts().contains(&"Turn".to_string()), "{:?}", f.texts());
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
        f.mouse(ButtonState::Pressed, Vec2::new(30.0, 0.0));
        let turned = look(f);
        f.mouse(ButtonState::Released, Vec2::ZERO);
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
