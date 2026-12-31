//! What the LinkNYC kiosks' screens show ([`timefly_settlement::street_detail::link_kiosks`]):
//! ads for the game's companies in turn with a tourist board's posters of landmarks the fly has
//! not been to ([`timefly_wording::ads::posters`]).
//!
//! The screens go in [`SETS`] sets, each a material of its own. All of them show one long row of
//! pictures, every set at its own place in it, and go on to the next every [`SHOWN_S`] s, so that
//! one new picture is printed in that time, whatever the number of kiosks. Few of them are kept.
//! They are printed beside the frames, one at a time, while a kiosk is in view.

mod print;
mod view;

use std::collections::BTreeMap;
use std::pin::Pin;

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::light::NotShadowCaster;
use bevy::math::DVec2;
use bevy::platform::cell::SyncCell;
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, block_on, poll_once};
use timefly_core::deep_time::CalendarYear;
use timefly_core::discoveries::{Find, Tally};
use timefly_settlement::street_detail::link_kiosks::{SCREEN_M, Screen};
use timefly_settlement::street_detail::{FADE_M, Piece};
use timefly_wording::ads::kiosks::kiosk_ad;
use timefly_wording::ads::posters;

use crate::scene::TERRAIN_LAYER;
use timefly_shell::discoveries::Discoveries;

/// How long (s) a screen shows a picture, and how many sets of screens there are.
const SHOWN_S: f32 = 8.0;
const SETS: usize = 4;
/// How far behind the front of the row each set is. A kiosk's two sides are of the sets 0 and 1 or
/// of 2 and 3, of which one is on an ad while the other is on a poster.
const BEHIND: [u32; SETS] = [0, 3, 5, 6];
const LONGEST: u32 = 6;
/// The dark of a screen with nothing on it.
const OFF: Color = Color::srgb(0.03, 0.03, 0.04);

/// A picture in the row.
struct Shown {
    image: Handle<Image>,
    /// The landmark it is of.
    find: Option<Find>,
}

/// The screens' materials and the row of pictures they go along.
#[derive(Resource, Default)]
pub(super) struct KioskScreens {
    sets: Option<[Handle<StandardMaterial>; SETS]>,
    ready: BTreeMap<u32, Shown>,
    next: Option<(u32, Option<Find>, Print)>,
    /// When (s) the row began, and the turn its first picture has among them all.
    began: Option<(f32, usize)>,
}

/// Screens of one set in one chunk of the streets.
#[derive(Component)]
pub(super) struct KioskScreen;

impl KioskScreens {
    fn sets(&mut self, materials: &mut Assets<StandardMaterial>) -> &[Handle<StandardMaterial>] {
        self.sets.get_or_insert_with(|| {
            std::array::from_fn(|_| {
                materials.add(StandardMaterial {
                    base_color: OFF,
                    unlit: true,
                    ..default()
                })
            })
        })
    }

    /// Puts the pictures away, once no kiosk is in view.
    fn put_away(&mut self, materials: &mut Assets<StandardMaterial>) {
        if self.began.take().is_none() {
            return;
        }
        self.ready.clear();
        self.next = None;
        for set in self.sets.iter().flatten() {
            show(set, None, materials);
        }
    }

    /// The picture set `set` has at `front`: its own, or while that is not to be had one near it.
    fn at(&self, set: usize, front: u32, tally: Option<&Tally>) -> Option<&Shown> {
        let own = front - BEHIND[set];
        let fit = |n: &u32| {
            let shown = self.ready.get(n)?;
            (!visited(shown.find, tally)).then_some(shown)
        };
        let near = (1..=LONGEST).flat_map(|d| [own.checked_sub(d), Some(own + d)]);
        std::iter::once(own)
            .chain(near.flatten())
            .find_map(|n| fit(&n))
    }
}

fn visited(find: Option<Find>, tally: Option<&Tally>) -> bool {
    let times = |(find, tally): (Find, &Tally)| tally.get(find).times;
    find.zip(tally).is_some_and(|seen| times(seen) > 0)
}

/// Draws the screens of the kiosks among a chunk's `pieces` under its `parent`, which stands at
/// `middle`.
pub(super) fn hang(
    commands: &mut Commands,
    screens: &mut KioskScreens,
    (meshes, materials): (&mut Assets<Mesh>, &mut Assets<StandardMaterial>),
    (parent, middle, pieces): (Entity, Vec3, &[Piece]),
) {
    for (set, mesh) in faces(pieces, middle).into_iter().enumerate() {
        let Some(mesh) = mesh else {
            continue;
        };
        commands.spawn((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(screens.sets(materials)[set].clone()),
            Transform::default(),
            RenderLayers::layer(TERRAIN_LAYER),
            NotShadowCaster,
            VisibilityRange::abrupt(0.0, FADE_M.end),
            KioskScreen,
            ChildOf(parent),
        ));
    }
}

/// The screens of each set round `middle`.
fn faces(pieces: &[Piece], middle: Vec3) -> [Option<Mesh>; SETS] {
    let mut sets = [const { None::<Mesh> }; SETS];
    for piece in pieces {
        let Piece::LinkKiosk(kiosk) = piece else {
            continue;
        };
        let at = DVec2::new(kiosk.at.x.into(), kiosk.at.z.into());
        let pair = ((at.x * 0.37 + at.y * 0.61).floor() as i64).rem_euclid(2) as usize * 2;
        for (side, Screen { at, facing }) in kiosk.screens().into_iter().flatten().enumerate() {
            let place = Transform::from_translation(at - middle)
                .with_rotation(Quat::from_rotation_y(facing));
            let face = Mesh::from(Rectangle::new(SCREEN_M[0], SCREEN_M[1])).transformed_by(place);
            match &mut sets[pair + side] {
                Some(all) => all.merge(&face).expect("the same attributes"),
                none => *none = Some(face),
            }
        }
    }
    sets
}

fn show(
    set: &Handle<StandardMaterial>,
    image: Option<&Handle<Image>>,
    materials: &mut Assets<StandardMaterial>,
) {
    let old = materials.get(set).map(|m| m.base_color_texture.as_ref());
    if old == Some(image) {
        return;
    }
    if let Some(mut material) = materials.get_mut(set) {
        material.base_color = if image.is_some() { Color::WHITE } else { OFF };
        material.base_color_texture = image.cloned();
    }
}

/// A picture being printed. Natively that is another thread's work. On the web the pools have the
/// page's one thread, so there it is held here and has one step done in each frame.
struct Print(SyncCell<Pin<Box<dyn Future<Output = Image> + Send>>>);

impl Print {
    fn start(job: impl Future<Output = Image> + Send + 'static) -> Self {
        Self(SyncCell::new(if cfg!(target_arch = "wasm32") {
            Box::pin(job)
        } else {
            Box::pin(AsyncComputeTaskPool::get().spawn(job))
        }))
    }

    /// The picture, once it is finished.
    fn done(&mut self) -> Option<Image> {
        block_on(poll_once(self.0.get()))
    }
}

/// What the picture `turn` in the row is of.
fn printing(turn: usize, tally: Option<&Tally>) -> (Option<Find>, Print) {
    let half = turn / 2;
    let of = if turn % 2 == 1 {
        posters::in_turn(half, |find| !visited(Some(find), tally))
    } else {
        None
    };
    if let Some(poster) = of {
        let find = poster.find;
        let print = Print::start(async move { print::poster(&poster).await });
        return (Some(find), print);
    }
    // Ads alone once every landmark has been seen.
    let nth = if turn % 2 == 1 { half + 1_001 } else { half };
    let ad = kiosk_ad(nth, CalendarYear::PRESENT);
    (None, Print::start(async move { print::ad(&ad).await }))
}

/// Moves the screens on when it is time, and has the pictures printed that come next.
pub(super) fn change(
    mut screens: ResMut<KioskScreens>,
    drawn: Query<(), With<KioskScreen>>,
    discoveries: Option<Res<Discoveries>>,
    time: Res<Time>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let screens = &mut *screens;
    if drawn.is_empty() {
        screens.put_away(&mut materials);
        return;
    }
    let tally = discoveries.as_ref().map(|d| &d.tally);
    let now = time.elapsed_secs();
    // Another place in the row each time, by when the kiosks came into view.
    let (began, first) = *(screens.began).get_or_insert((now, (now * 61.0) as usize % 9_000 * 2));
    let step = ((now - began) / SHOWN_S) as u32;
    let front = step + LONGEST;
    if let Some((n, find, print)) = &mut screens.next
        && let Some(image) = print.done()
    {
        let shown = Shown {
            image: images.add(image),
            find: *find,
        };
        screens.ready.insert(*n, shown);
        screens.next = None;
    }
    // The sets that go on last are still one behind.
    screens.ready.retain(|&n, _| n + 1 >= step);
    if screens.next.is_none() {
        // First what is due now, and then the one after.
        let due = BEHIND.map(|behind| front - behind).into_iter();
        let missing = due
            .chain([front + 1])
            .find(|n| !screens.ready.contains_key(n));
        screens.next = missing.map(|n| {
            let (find, print) = printing(first + n as usize, tally);
            (n, find, print)
        });
    }
    let Some(sets) = &screens.sets else {
        return;
    };
    for (k, set) in sets.iter().enumerate() {
        // The sets go on one after the other, not all at once.
        let late = SHOWN_S * k as f32 / SETS as f32;
        let own = ((now - began - late).max(0.0) / SHOWN_S) as u32 + LONGEST;
        let shown = screens.at(k, own.max(front - 1), tally);
        show(set, shown.map(|s| &s.image), &mut materials);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::discoveries::Sighting;
    use timefly_core::settlement::city::link_kiosks::LinkMake;
    use timefly_settlement::street_detail::link_kiosks::LinkKiosk;

    fn kiosk(x: f32) -> Piece {
        Piece::LinkKiosk(LinkKiosk {
            at: Vec3::new(x, 10.0, 0.0),
            facing: 0.0,
            make: LinkMake::Kiosk,
        })
    }

    #[test]
    fn a_kiosks_two_sides_are_an_ad_and_a_poster() {
        for x in [0.0, 1.0, 3.0, 5.0] {
            let sets = faces(&[kiosk(x)], Vec3::ZERO);
            let drawn: Vec<_> = (0..SETS).filter(|&k| sets[k].is_some()).collect();
            assert_eq!(drawn.len(), 2);
            let turns = [0, 1].map(|side| BEHIND[drawn[side]] % 2);
            assert_ne!(turns[0], turns[1], "{x}");
        }
        let bare = Piece::LinkKiosk(LinkKiosk {
            make: LinkMake::BareTower,
            ..match kiosk(0.0) {
                Piece::LinkKiosk(kiosk) => kiosk,
                _ => unreachable!(),
            }
        });
        assert!(faces(&[bare], Vec3::ZERO).iter().all(Option::is_none));
    }

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<StandardMaterial>()
            .init_resource::<KioskScreens>()
            .init_resource::<Discoveries>()
            .add_systems(Update, change);
        app.world_mut()
            .resource_scope(|world, mut screens: Mut<KioskScreens>| {
                let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
                screens.sets(&mut materials);
            });
        app
    }

    /// Runs `app` until `done`.
    fn until(app: &mut App, done: impl Fn(&KioskScreens) -> bool) {
        let start = std::time::Instant::now();
        while !done(app.world().resource::<KioskScreens>()) {
            assert!(start.elapsed().as_secs() < 60);
            app.update();
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    fn pictures(app: &App) -> Vec<Option<AssetId<Image>>> {
        let world = app.world();
        let materials = world.resource::<Assets<StandardMaterial>>();
        let sets = world.resource::<KioskScreens>().sets.as_ref().unwrap();
        let texture = |set| materials.get(set)?.base_color_texture.as_ref();
        sets.iter()
            .map(|set| texture(set).map(Handle::id))
            .collect()
    }

    #[test]
    fn the_screens_light_up_with_a_kiosk_and_go_dark_without() {
        let mut app = app();
        app.update();
        assert!(app.world().resource::<KioskScreens>().next.is_none());
        let kiosk = app.world_mut().spawn(KioskScreen).id();
        until(&mut app, |screens| screens.ready.len() == 5);
        app.update();
        let shown = pictures(&app);
        for (k, one) in shown.iter().enumerate() {
            assert!(one.is_some() && !shown[..k].contains(one), "{shown:?}");
        }
        // A visit to a landmark takes its poster down.
        let world = app.world();
        let ready = &world.resource::<KioskScreens>().ready;
        let find = |id| ready.values().find(|s| Some(s.image.id()) == id)?.find;
        let (poster, find) = shown
            .iter()
            .find_map(|&id| Some((id, find(id)?)))
            .expect("a landmark's poster");
        let visit = Sighting {
            find: find.kind().id.clone(),
            at: "2026-12-29T22:00:00Z".into(),
            lat: 0.0,
            lon: 0.0,
            altitude_m: 10.0,
            age: YearsBp(0.0),
            entered: None,
            times: 1,
        };
        let mut discoveries = app.world_mut().resource_mut::<Discoveries>();
        discoveries.tally.count(&visit);
        app.update();
        let after = pictures(&app);
        assert!(!after.contains(&poster) && after.iter().all(Option::is_some));
        app.world_mut().despawn(kiosk);
        app.update();
        assert!(app.world().resource::<KioskScreens>().ready.is_empty());
        assert_eq!(pictures(&app), [None; SETS]);
    }
}
