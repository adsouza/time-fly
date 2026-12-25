//! The touchscreens' sound controls.

use super::*;
use crate::audio::{SoundKind, SoundSettings};
use crate::settings::{Settings, SettingsStore};
use crate::ui::sound_panel::{Piece, SoundButton, SoundPanel, Track};
use crate::ui::tilt_button::TiltButton;

fn over_the_globe(width: u32, height: u32) -> Fixture {
    let mut f = Fixture::new_sized(width, height);
    f.app.init_resource::<SoundSettings>();
    f.show(InputKind::Touch, World::Globe, false);
    f.settle();
    f
}

fn finger(f: &mut Fixture, phase: TouchPhase, at: Vec2) {
    let touch = TouchInput {
        phase,
        position: at,
        window: f.window,
        force: None,
        id: 7,
    };
    f.app.world_mut().write_message(WindowEvent::from(touch));
    f.touch(7, phase, at);
}

pub(super) fn tap(f: &mut Fixture, at: Vec2) {
    finger(f, TouchPhase::Started, at);
    finger(f, TouchPhase::Ended, at);
    f.settle();
}

fn tap_button(f: &mut Fixture) {
    let at = f.rect_of::<SoundButton>().center();
    tap(f, at);
}

fn shown<C: Component>(f: &mut Fixture) -> bool {
    let node = f.single::<C>();
    f.app.world().get::<Node>(node).unwrap().display != Display::None
}

fn levels(f: &Fixture) -> [u8; 2] {
    let settings = f.app.world().resource::<SoundSettings>();
    [SoundKind::Ambient, SoundKind::Effects].map(|kind| settings.level(kind))
}

fn track(f: &mut Fixture, kind: SoundKind) -> Rect {
    let world = f.app.world_mut();
    let mut tracks = world.query::<(Entity, &Track)>();
    let found = tracks.iter(world).find(|(_, t)| t.0 == kind).unwrap().0;
    f.rect(found)
}

fn thumb(f: &mut Fixture, kind: SoundKind) -> Vec2 {
    let world = f.app.world_mut();
    let mut pieces = world.query::<(Entity, &Piece)>();
    let is_it = |piece: &Piece| matches!(piece, Piece::Thumb(k) if *k == kind);
    let found = pieces.iter(world).find(|(_, p)| is_it(p)).unwrap().0;
    f.rect(found).center()
}

#[test]
fn each_slider_sets_its_own_volume_and_the_game_remembers() {
    let dir = tempfile::tempdir().unwrap();
    let store = SettingsStore::File(dir.path().join("settings.json"));
    let mut f = over_the_globe(412, 840);
    f.app
        .insert_resource(Settings::default())
        .insert_resource(store.clone());
    assert!(shown::<SoundButton>(&mut f) && !shown::<SoundPanel>(&mut f));
    tap_button(&mut f);
    assert!(shown::<SoundPanel>(&mut f));
    assert_eq!(levels(&f), [7, 7]);

    let ambient = track(&mut f, SoundKind::Ambient);
    tap(&mut f, ambient.center());
    assert_eq!(levels(&f), [5, 7]);
    let at = thumb(&mut f, SoundKind::Ambient);
    assert!((at - ambient.center()).length() < 1.0, "{at:?} {ambient:?}");

    // The finger may leave the slider on its way.
    let from = thumb(&mut f, SoundKind::Effects);
    finger(&mut f, TouchPhase::Started, from);
    f.settle();
    let effects = track(&mut f, SoundKind::Effects);
    for y in [effects.center().y, effects.max.y + 30.0] {
        finger(&mut f, TouchPhase::Moved, Vec2::new(from.x + 60.0, y));
        f.settle();
    }
    assert_eq!(levels(&f), [5, 0]);
    let end = Vec2::new(from.x, effects.min.y - 10.0);
    finger(&mut f, TouchPhase::Moved, end);
    f.settle();
    finger(&mut f, TouchPhase::Ended, end);
    f.settle();
    assert_eq!(levels(&f), [5, 10]);
    assert!(shown::<SoundPanel>(&mut f), "the drag began on it");

    let saved = store.load().unwrap().unwrap().sound;
    assert_eq!((saved.volume, saved.ambient_volume), (10, Some(5)));
}

/// Owner, 2026-12-25: "In landscape mode we can have the audio sliders be horizontally oriented."
#[test]
fn held_sideways_a_slider_is_louder_to_the_right() {
    let mut f = over_the_globe(915, 380);
    tap_button(&mut f);
    let ambient = track(&mut f, SoundKind::Ambient);
    let effects = track(&mut f, SoundKind::Effects);
    assert!(ambient.max.y <= effects.min.y && ambient.min.x == effects.min.x);
    tap(&mut f, ambient.center());
    tap(&mut f, effects.center() + Vec2::new(50.0, 3.0));
    assert_eq!(levels(&f), [5, 10]);
    let quiet = effects.center() - Vec2::new(40.0, 3.0);
    tap(&mut f, quiet);
    assert_eq!(levels(&f), [5, 1]);
    let at = thumb(&mut f, SoundKind::Effects);
    assert!((at - quiet).length() < 4.0, "{at:?}");
}

#[test]
fn the_sliders_close_on_the_button_or_a_touch_elsewhere() {
    let mut f = over_the_globe(412, 840);
    tap_button(&mut f);
    tap_button(&mut f);
    assert!(!shown::<SoundPanel>(&mut f));
    tap_button(&mut f);
    assert!(shown::<SoundPanel>(&mut f));
    tap(&mut f, Vec2::new(206.0, 500.0));
    assert!(!shown::<SoundPanel>(&mut f));
    // With the keyboard the controls go, sliders too.
    tap_button(&mut f);
    f.show(InputKind::Keyboard, World::Globe, false);
    f.settle();
    assert!(!shown::<SoundPanel>(&mut f));
    assert_eq!(f.rect_of::<SoundButton>().height(), 0.0);
}

#[test]
fn a_launch_without_sound_has_no_button() {
    let mut f = Fixture::new_sized(412, 840);
    f.show(InputKind::Touch, World::Globe, false);
    f.settle();
    assert_eq!(f.rect_of::<SoundButton>().height(), 0.0);
}

#[test]
fn it_is_at_the_top_centre_or_beside_the_tilt_button() {
    for (w, h) in [(360, 740), (412, 840), (667, 375), (915, 380)] {
        let mut f = over_the_globe(w, h);
        let button = f.rect_of::<SoundButton>();
        assert!(button.width() >= 44.0 && button.height() >= 44.0);
        let pill = button.inflate(-8.0);
        if w > h {
            let tilt = f.rect_of::<TiltButton>().inflate(-8.0);
            assert!(pill.min.x > tilt.max.x && pill.min.x < tilt.max.x + 10.0);
            assert_eq!(pill.min.y, tilt.min.y);
        } else {
            assert!((button.center().x - w as f32 * 0.5).abs() < 1.0);
            assert!(pill.min.y > 0.0 && pill.max.y < 50.0, "{pill:?}");
        }
        let column = f.single::<crate::ui::altitude::HudColumn>();
        let lines = f.app.world().get::<Children>(column).unwrap().to_vec();
        for line in lines.into_iter().map(|line| f.rect(line)) {
            assert!(
                pill.intersect(line).is_empty(),
                "{w}x{h}: {pill:?} {line:?}"
            );
        }
        tap_button(&mut f);
        let panel = f.rect_of::<SoundPanel>();
        assert!(panel.min.x >= 0.0 && panel.max.x <= w as f32, "{panel:?}");
        assert!(panel.min.y >= pill.max.y && panel.max.y < h as f32);
        for kind in [SoundKind::Ambient, SoundKind::Effects] {
            let track = track(&mut f, kind);
            assert!(panel.contains(track.min) && panel.contains(track.max));
            let upright = track.height() > 2.0 * track.width();
            let lying = track.width() > 2.0 * track.height();
            assert_eq!((upright, lying), (w < h, w > h), "{w}x{h}: {track:?}");
        }
        if w >= 412 {
            let children = f.app.world().get::<Children>(column).unwrap().to_vec();
            for line in children.into_iter().map(|line| f.rect(line)) {
                assert!(panel.intersect(line).is_empty(), "{panel:?} {line:?}");
            }
        }
        let time = f.rect_of::<SliderRoot>();
        assert!(panel.max.y < time.min.y, "{w}x{h}: {panel:?} {time:?}");
    }
}
