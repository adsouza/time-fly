//! Renders a crowd of the game's people (`timefly_people`), headless, to a PNG: heads and
//! bodies from many seeds, to see that their features mix, and their skin and hair up close.
//!
//! `cargo run -p timefly --example people_sheet -- <out.png> [width height]`
//!
//! `PEOPLE_SHEET` picks what: `crowd` (the default), `faces` (heads alone, larger), `hats`,
//! `children`, `lamps` (a crowd as the subway's lamps light it), `camps` (the company round a
//! foragers' fire, from the coldest climate to the hottest, 100,000 and 21,000 years ago),
//! `babies` (a row with carriers, one with slings and one of women with child, each seen from all
//! round), `places` (a row of faces for each of a few places and dates), or `bathers` (each thing done at a
//! pool in a column, each age's swimsuits in a row, at `PEOPLE_SHEET_T` seconds).
//! `PEOPLE_SHEET_COLUMNS` and `PEOPLE_SHEET_ROWS` set how many, `PEOPLE_SHEET_SEED` who comes first, `PEOPLE_SHEET_YEAR` when,
//! and `PEOPLE_SHEET_YAW` (degrees) turns them.

mod capture_lock;

use std::sync::{Arc, Mutex};

use bevy::app::PluginsState;
use bevy::asset::RenderAssetUsages;
use bevy::camera::{Exposure, RenderTarget, ScalingMode};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::light::cluster::ClusterConfig;
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::render_resource::{PollType, TextureFormat};
use bevy::render::renderer::RenderDevice;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;
use timefly::people::{Face, PeoplePlugin, daylit, lamplit};
use timefly::scene::{
    REGION_AMBIENT, REGION_EV100, REGION_SUN_COLOR, REGION_SUN_DIRECTION, REGION_SUN_LUX,
};
use timefly::terrain::view::REGION_SKY;
use timefly_core::deep_time::{CalendarYear, YearCe, YearsBp};
use timefly_core::geo::latlon_to_geo;
use timefly_core::settlement::skins::peoples_at;
use timefly_core::settlement::world_parts::WorldPart;
use timefly_homes::people::campfire::campfire;
use timefly_homes::style::{Place, Warmth};
use timefly_people::bathers::{Act, Bather, Crowd, Fashion, Kind};
use timefly_people::figure::{self, BONES, Clothes, Pose};
use timefly_people::{
    Baby, Beard, Folk, Hat, Head, Headgear, Layers, Length, Logo, Look, Rgb, Skins, roll,
};

const SETTLE_FRAMES: u32 = 30;
const CLOTHES: [Rgb; 8] = [
    [178, 52, 46],
    [52, 92, 150],
    [226, 184, 72],
    [70, 122, 82],
    [214, 208, 192],
    [120, 70, 128],
    [58, 62, 74],
    [212, 122, 62],
];
const HATS: [Hat; 19] = [
    Hat::Hood,
    Hat::Parka,
    Hat::Pelt,
    Hat::Tricorn,
    Hat::Topper,
    Hat::Cap,
    Hat::Turban,
    Hat::Skullcap,
    Hat::Cone,
    Hat::Fez,
    Hat::Wide(11),
    Hat::Boater,
    Hat::Fedora,
    Hat::Cloche,
    Hat::Knit,
    Hat::Peak,
    Hat::CycleHelmet,
    Hat::Helmet,
    Hat::Mask,
];

/// What is done at a pool, and by whom.
const POOL: [(Act, Kind); 10] = [
    (
        Act::Laps {
            long: 2.0,
            start: 0.0,
        },
        Kind::Swimmer,
    ),
    (Act::Round { radius: 0.3 }, Kind::Adult),
    (Act::Tread, Kind::Adult),
    (Act::Stand { deep: 0.8 }, Kind::Adult),
    (Act::Splash { deep: 0.8 }, Kind::Child),
    (Act::Splash { deep: 0.4 }, Kind::Child),
    (Act::Float, Kind::Adult),
    (Act::Sit { high: 0.33 }, Kind::Adult),
    (Act::Bask, Kind::Basker),
    (Act::Watch, Kind::Guard),
];

fn asked<T: std::str::FromStr>(name: &str, or: T) -> T {
    let said = std::env::var(name).ok();
    said.and_then(|s| s.parse().ok()).unwrap_or(or)
}

/// The years of the camps' rows.
const CAMPED: [f64; 2] = [-98_000.0, -19_000.0];

/// The latitude, longitude and year of the places' rows.
const PLACES: [(f64, f64, i32); 10] = [
    (48.9, 2.3, -19_000), // Paris
    (48.9, 2.3, 1526),
    (12.6, -8.0, 1526),  // Bamako
    (35.0, 135.8, 1857), // Kyoto
    (19.4, -99.1, 1400), // Mexico City
    (41.9, 12.5, 100),   // Rome
    (25.6, 85.1, -250),  // Patna
    (32.8, -79.9, 1857), // Charleston
    (51.5, -0.1, 1929),  // London
    (51.5, -0.1, 1974),
];

/// Those round the fire of a camp of `seed`, whose middle is `at`.
fn camp(world: &mut World, at: Vec3, (year, warmth): (f64, Warmth), seed: u32) {
    let place = Place {
        kit: "camps",
        form: "hide_tent",
        part: WorldPart::FirstPeople,
        lat_lon: [50.0, 30.0],
        year: YearCe(year),
        warmth,
        flue: None,
    };
    let fire = campfire(&place, seed, 4, &|_| 0.0);
    let glow = StandardMaterial {
        unlit: true,
        ..default()
    };
    let glow = MeshMaterial3d(world.resource_mut::<Assets<StandardMaterial>>().add(glow));
    let mut add = |mesh: &Mesh| Mesh3d(world.resource_mut::<Assets<Mesh>>().add(mesh.clone()));
    let mut lit = vec![(add(&fire.hearth), Transform::from_translation(at))];
    let flames: Vec<_> = (fire.flames.iter())
        .map(|(foot, mesh)| (add(mesh), Transform::from_translation(at + *foot)))
        .collect();
    let mut heads = Vec::new();
    for (one, shape) in &fire.people {
        let t = 2.0;
        let place = |own: Isometry3d| {
            let there = Isometry3d::from_translation(at) * one.at * own;
            Transform::from_isometry(there)
        };
        lit.push((add(&shape.still), place(Isometry3d::IDENTITY)));
        lit.push((add(&shape.trunk), place(one.trunk_at(t))));
        for (bone, mesh) in BONES.into_iter().zip(&shape.bones) {
            for side in 0..2 {
                let (own, long) = one.arm(t, side, bone);
                let stretch = Vec3::new(long, 1.0, 1.0);
                lit.push((add(mesh), place(own).with_scale(stretch)));
            }
        }
        lit.extend(shape.held.iter().map(|m| (add(m), place(one.held_at(t)))));
        heads.push((place(one.trunk_at(t)), Face::new(one.head)));
    }
    for (mesh, place) in lit {
        world.spawn((mesh, place, daylit()));
    }
    for (mesh, place) in flames {
        world.spawn((mesh, place, glow.clone()));
    }
    for (place, face) in heads {
        let mut body = world.spawn((place, Visibility::default()));
        body.with_child((face, face.place(), daylit()));
    }
}

/// Someone standing with their hands at their sides, and where their neck is.
fn standing(look: &Look, seed: u64, size: f32, baby: Option<Baby>) -> (Layers, Vec3) {
    let pick = |salt| CLOTHES[(roll(seed, salt) * 7.99) as usize];
    let tall = size * look.tall();
    let hips = Vec3::Y * 0.86 * tall;
    let hands = |side: f32| hips + Vec3::new(0.08, -0.03 * tall, side * 0.27 * tall);
    let held = baby.and_then(|b| b.cradled());
    let pose = Pose {
        hips,
        neck: hips + Vec3::Y * 0.51 * tall,
        hands: held.map_or([hands(-1.0), hands(1.0)], |h| h.map(|p| hips + p * tall)),
        ankles: [-0.1, 0.1].map(|z| Vec3::new(0.0, 0.07, z) * size),
        knees: Vec3::X,
        size: tall,
    };
    let clothes = Clothes {
        sleeves: 0.4 + 0.5 * roll(seed, 92),
        stripes: (roll(seed, 93) < 0.25).then_some([236, 232, 220]),
        logo: [
            None,
            Some(Logo::TimeFly),
            Some(Logo::TijaraTides),
            Some(Logo::MegawattMogul),
        ][seed as usize % 4],
        baby,
        ..Clothes::new(pick(90), pick(91), [40, 34, 32])
    };
    (figure::body(look, &clothes, &pose), pose.neck)
}

struct Sheet {
    what: String,
    columns: usize,
    rows: usize,
    cell: Vec2,
}

impl Sheet {
    fn asked() -> Self {
        let what = asked("PEOPLE_SHEET", "crowd".to_string());
        if what == "camps" {
            return Sheet {
                columns: Warmth::ALL.len(),
                rows: CAMPED.len(),
                cell: Vec2::new(4.0, 2.9),
                what,
            };
        }
        let faces = ["faces", "hats", "places"].contains(&what.as_str());
        let bathers = what == "bathers";
        let (columns, rows) = match what.as_str() {
            "places" => (12, PLACES.len()),
            _ if faces => (7, 4),
            _ if bathers => (POOL.len(), 5),
            "babies" => (10, 3),
            _ => (12, 3),
        };
        Sheet {
            columns: asked("PEOPLE_SHEET_COLUMNS", columns),
            rows: asked("PEOPLE_SHEET_ROWS", rows),
            cell: if faces {
                Vec2::new(0.62, 0.66)
            } else if bathers {
                Vec2::new(2.1, 2.1)
            } else {
                Vec2::new(0.78, 2.1)
            },
            what,
        }
    }

    /// Puts people at a pool in their places.
    fn bathe(&self, world: &mut World) {
        let first: u64 = asked("PEOPLE_SHEET_SEED", 0);
        let yaw: f32 = asked("PEOPLE_SHEET_YAW", 24.0);
        let t: f32 = asked("PEOPLE_SHEET_T", 0.0);
        for k in 0..self.columns * self.rows {
            let (column, row) = (k % self.columns, k / self.columns);
            let (act, kind) = POOL[column % POOL.len()];
            let one = Bather {
                at: Vec3::ZERO,
                yaw: 0.0,
                act,
                kind,
                seed: first + k as u64,
                since: Fashion::Fifties,
            };
            let who = one.design(Crowd {
                fashion: Fashion::of(CalendarYear([1929, 1950, 1974, 1991, 2026][row % 5])),
                skins: Skins::EVERYONE,
            });
            let (shape, pose) = (who.shape(), one.pose(who, t));
            let at = self.cell * Vec2::new(column as f32, -(row as f32));
            let place = Transform::from_translation(at.extend(0.0) + Vec3::Y)
                .with_rotation(Quat::from_rotation_y((-90.0 + yaw).to_radians()));
            let root = world.spawn((place, Visibility::default())).id();
            let mut add = |mesh: &Mesh, (at, long): (Isometry3d, f32)| {
                let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh.clone());
                let place = Transform::from_isometry(at).with_scale(Vec3::new(long, 1.0, 1.0));
                let part = (Mesh3d(mesh), daylit(), place, ChildOf(root));
                world.spawn(part).id()
            };
            let trunk = add(&shape.trunk, (pose.trunk, 1.0));
            for side in [0, 1] {
                for half in [0, 1] {
                    add(&shape.arms[half], pose.arms[side][half]);
                    add(&shape.legs[half], pose.legs[side][half]);
                }
                add(&shape.foot, (pose.feet[side], 1.0));
            }
            let neck = Transform::from_translation(shape.head.neck).with_rotation(pose.neck);
            let neck = (neck, Visibility::Inherited, ChildOf(trunk));
            let neck = world.spawn(neck).id();
            let face = Face::new(Head {
                neck: Vec3::ZERO,
                ..shape.head
            });
            world.spawn((face, face.place(), daylit(), ChildOf(neck)));
        }
    }

    /// Puts everyone in their places.
    fn fill(&self, world: &mut World) {
        if self.what == "bathers" {
            return self.bathe(world);
        }
        let first: u64 = asked("PEOPLE_SHEET_SEED", 0);
        if self.what == "camps" {
            for k in 0..self.columns * self.rows {
                let at = Vec2::new((k % self.columns) as f32, -((k / self.columns) as f32));
                let year = CAMPED[k / self.columns];
                let warmth = Warmth::ALL[k % self.columns];
                camp(
                    world,
                    (at * self.cell).extend(0.0),
                    (year, warmth),
                    first as u32,
                );
            }
            return;
        }
        let folk = Folk::everyone(CalendarYear(asked("PEOPLE_SHEET_YEAR", 2026)));
        let yaw: f32 = asked("PEOPLE_SHEET_YAW", 24.0);
        for k in 0..self.columns * self.rows {
            let seed = first + k as u64;
            let folk = match PLACES.get(k / self.columns) {
                Some(&(lat, lon, year)) if self.what == "places" => Folk {
                    skin: Skins(peoples_at(latlon_to_geo(lat, lon), YearsBp::of_year(year))),
                    year: CalendarYear(year),
                    ..folk
                },
                _ => folk,
            };
            let child = self.what == "children";
            let look = if child {
                Look::child(seed, folk)
            } else {
                Look::new(seed, folk)
            };
            let worn = if self.what == "hats" {
                let colour = CLOTHES[k % CLOTHES.len()];
                Headgear::new(HATS[k % HATS.len()], colour)
            } else {
                Headgear::BARE
            };
            let size = if child { 0.68 } else { 1.0 };
            let (row, column) = (k / self.columns, k % self.columns);
            let babies = self.what == "babies";
            let look = match row % 3 {
                _ if !babies => look,
                0 => Look {
                    beard: look.beard.min(Beard::Short),
                    ..look
                },
                _ => Look {
                    length: look.length.min(Length::Bob),
                    ..Look::new(seed, folk.women(1.0))
                },
            };
            let baby = babies.then(|| match row % 3 {
                0 => Baby::front(&look, seed),
                1 => Baby::back(&look, seed),
                _ => Baby::Expected,
            });
            let (body, neck) = standing(&look, seed, size, baby);
            let mut head = Head::new(look, worn, neck, seed);
            head.size = size.max(0.86);
            let whole = self.cell.y > 1.0;
            let at = Vec3::new(
                (k % self.columns) as f32 * self.cell.x,
                -((k / self.columns) as f32) * self.cell.y - if whole { 0.0 } else { neck.y },
                0.0,
            );
            // They face along x: turned to look out of the picture, and a little aside.
            let round = if babies {
                360.0 * column as f32 / self.columns as f32
            } else {
                0.0
            };
            let turn = Quat::from_rotation_y((-90.0 + yaw + round).to_radians());
            let place = Transform::from_translation(at).with_rotation(turn);
            let paint = if self.what == "lamps" {
                lamplit()
            } else {
                daylit()
            };
            let mesh = world.resource_mut::<Assets<Mesh>>().add(body.mesh());
            let face = Face::new(head);
            let mut person = world.spawn((paint.clone(), place, Visibility::default()));
            if whole {
                person.insert(Mesh3d(mesh));
            }
            person.with_child((face, face.place(), paint));
        }
    }

    /// The sheet's middle and size (m).
    fn frame(&self) -> (Vec3, Vec2) {
        let size = self.cell * Vec2::new(self.columns as f32, self.rows as f32);
        let whole = self.cell.y > 1.0;
        let top = match self.what.as_str() {
            "camps" => 1.9,
            _ if whole => 1.98,
            _ => 0.49,
        };
        let middle = Vec3::new((size.x - self.cell.x) / 2.0, top - size.y / 2.0, 0.0);
        (middle, size)
    }
}

fn light(world: &mut World) {
    let sun = DirectionalLight {
        illuminance: REGION_SUN_LUX,
        color: REGION_SUN_COLOR,
        shadow_maps_enabled: false,
        ..default()
    };
    let from = REGION_SUN_DIRECTION.normalize();
    // As on people who face the sun somewhat.
    let from = Vec3::new(from.x, from.y, from.z.abs());
    let place = Transform::from_translation(from).looking_at(Vec3::ZERO, Vec3::Y);
    world.spawn((sun, place));
}

fn camera(world: &mut World, target: Handle<Image>, sheet: &Sheet) {
    let (middle, size) = sheet.frame();
    // Over the heads of those on this side of a fire.
    let up = if sheet.what == "camps" { 0.55 } else { 0.12 };
    let eye = middle + Vec3::new(0.0, up, 1.0).normalize() * 30.0;
    world.spawn((
        Camera3d::default(),
        Camera {
            clear_color: ClearColorConfig::Custom(REGION_SKY),
            ..default()
        },
        RenderTarget::Image(target.into()),
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: size.x,
                min_height: size.y,
            },
            near: 0.0,
            far: 100.0,
            ..OrthographicProjection::default_3d()
        }),
        ClusterConfig::None,
        Tonemapping::AcesFitted,
        Exposure {
            ev100: REGION_EV100,
        },
        AmbientLight {
            color: REGION_SKY,
            brightness: REGION_AMBIENT,
            ..default()
        },
        DistanceFog {
            falloff: FogFalloff::Linear {
                start: 1.0e6,
                end: 2.0e6,
            },
            ..default()
        },
        Transform::from_translation(eye).looking_at(middle, Vec3::Y),
    ));
}

fn step(app: &mut App) {
    app.update();
    if let Some(device) = app.world().get_resource::<RenderDevice>() {
        let _ = device.wgpu_device().poll(PollType::Wait {
            submission_index: None,
            timeout: None,
        });
    }
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args
        .first()
        .ok_or("usage: people_sheet <out.png> [width height]")?;
    let size = |i: usize, or: u32| {
        let said = args.get(i).map(|s| s.parse::<u32>());
        said.unwrap_or(Ok(or)).map_err(|e| e.to_string())
    };
    let (width, height) = (size(1, 2400)?, size(2, 1600)?);
    let _capture = capture_lock::acquire()?;
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .set(RenderPlugin {
                synchronous_pipeline_compilation: true,
                ..default()
            })
            .disable::<WinitPlugin>()
            .set(bevy::log::LogPlugin {
                level: bevy::log::Level::WARN,
                ..default()
            }),
    )
    .add_plugins((timefly::clusters::NoClusteringPlugin, PeoplePlugin));
    while app.plugins_state() == PluginsState::Adding {
        bevy::tasks::tick_global_task_pools_on_main_thread();
    }
    app.finish();
    app.cleanup();

    let world = app.world_mut();
    let mut target = Image::new_target_texture(width, height, TextureFormat::Rgba8UnormSrgb, None);
    target.asset_usage = RenderAssetUsages::RENDER_WORLD;
    let target = world.resource_mut::<Assets<Image>>().add(target);
    let sheet = Sheet::asked();
    sheet.fill(world);
    light(world);
    camera(world, target.clone(), &sheet);

    for _ in 0..SETTLE_FRAMES {
        step(&mut app);
    }
    let captured: Arc<Mutex<Option<Image>>> = Arc::default();
    let slot = captured.clone();
    app.world_mut().spawn(Screenshot::image(target)).observe(
        move |shot: On<ScreenshotCaptured>| {
            if let Ok(mut slot) = slot.lock() {
                *slot = Some(shot.image.clone());
            }
        },
    );
    for _ in 0..120 {
        step(&mut app);
        if let Some(image) = captured.lock().ok().and_then(|mut s| s.take()) {
            let image = image.try_into_dynamic().map_err(|e| e.to_string())?;
            image.to_rgb8().save(out).map_err(|e| e.to_string())?;
            println!("wrote {out}");
            return Ok(());
        }
    }
    Err("the screenshot never arrived".into())
}
