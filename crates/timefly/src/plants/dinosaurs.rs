//! Decorative prehistoric encounters. Each shrub tile owns its
//! encounter, so hiding, eviction and snapshot changes follow the vegetation.
mod cenozoic;
mod early;
mod grazers;
use crate::plants::{PlantTiles, PlantView, tiles::PlantTileSystems};
use crate::render_origin::{RenderOrigin, RenderOriginSystems};
use crate::ships::meshes::Builder;
use crate::terrain::TERRAIN_LAYER;
use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use bevy::transform::TransformSystems;
use grazers::{HORNED, PLATED};
use timefly_core::terrain::drawn_ground_m;
use timefly_core::vegetation::{
    kinds::SizeClass,
    place::{class_tile_m, near_drawn_water},
};

pub(super) fn install(app: &mut App) {
    app.add_systems(Startup, setup).add_systems(
        PostUpdate,
        (
            populate.after(PlantTileSystems),
            animate.after(RenderOriginSystems),
        )
            .chain()
            .before(TransformSystems::Propagate),
    );
}

#[derive(Component)]
struct Surveyed;

#[derive(Clone, Copy)]
enum Motion {
    Still,
    Chew(Vec3),
    Swing(Vec3),
    Tusks(Vec3),
    Nod(Vec3, f32),
    Breathe,
}

#[derive(Component)]
pub(super) struct Pose {
    at: DVec3,
    yaw: f32,
    scale: f32,
    phase: f32,
    motion: Motion,
}

#[derive(Resource)]
struct Models {
    parts: Vec<Vec<Part>>,
}
struct Part {
    mesh: Handle<Mesh>,
    paint: Handle<StandardMaterial>,
    motion: Motion,
}

// Sweep elliptical sections along +X. Each section gives x, height,
// vertical radius and half-width.
fn profile(b: &mut Builder, sections: &[[f32; 4]], z: f32) {
    let ring = |[x, y, h, w]: [f32; 4]| {
        std::array::from_fn::<_, 10, _>(|i| {
            let (s, c) = (std::f32::consts::TAU * i as f32 / 10.).sin_cos();
            Vec3::new(x, y + h * c, z + w * s)
        })
    };
    for pair in sections.windows(2) {
        let (a, b2) = (ring(pair[0]), ring(pair[1]));
        for i in 0..10 {
            let j = (i + 1) % 10;
            b.add(&[a[i], a[j], b2[j], b2[i]], &[[0, 1, 2], [0, 2, 3]]);
        }
    }
    let start = ring(sections[0]);
    let end = ring(sections[sections.len() - 1]);
    for i in 1..9 {
        b.add(
            &[start[0], start[i + 1], start[i], end[0], end[i], end[i + 1]],
            &[[0, 1, 2], [3, 4, 5]],
        );
    }
}

struct Painted(Mesh, Color);

fn painted(b: Builder, [r, g, b8]: [u8; 3]) -> Painted {
    Painted(b.mesh(), Color::srgb_u8(r, g, b8))
}

// Rounded muscle masses and joints, with the same facets as the torso.
pub(super) fn oval(b: &mut Builder, centre: Vec3, radii: Vec3) {
    let rings = std::array::from_fn::<_, 7, _>(|i| {
        let (s, c) = ((i as f32 - 3.) * 0.5).sin_cos();
        [centre.x + s * radii.x, centre.y, c * radii.y, c * radii.z]
    });
    profile(b, &rings, centre.z);
}

// Taper between successive joints, including the claws and fossil teeth.
pub(super) fn taper(b: &mut Builder, a: Vec3, end: Vec3, r: f32, tip: f32) {
    let axis = (end - a).normalize();
    let u = axis.any_orthonormal_vector();
    let v = axis.cross(u);
    let radial = |i: usize| {
        let (s, c) = (std::f32::consts::TAU * i as f32 / 8.).sin_cos();
        u * c + v * s
    };
    for i in 0..8 {
        let (d, e) = (radial(i), radial((i + 1) % 8));
        b.add(
            &[a + r * d, a + r * e, end + tip * e, end + tip * d, a, end],
            &[[0, 1, 2], [0, 2, 3], [4, 1, 0], [5, 3, 2]],
        );
    }
}

// Dark bars follow the curvature of the back and narrow down the flanks.
fn bars(b: &mut Builder, sections: &[[f32; 4]]) {
    for pair in sections.windows(2) {
        let [x, y, h, w] = pair[0];
        let [xx, yy, hh, ww] = pair[1];
        let point = |t: f32, i: i32| {
            let (s, c) = (i as f32 * std::f32::consts::TAU / 10.).sin_cos();
            Vec3::new(
                x + (xx - x) * t,
                y + (yy - y) * t + (h + (hh - h) * t + 0.008) * c,
                (w + (ww - w) * t + 0.008) * s,
            )
        };
        for i in -2i32..2 {
            let edge = |k: i32| 0.52 - 0.18 * k.abs() as f32;
            b.add(
                &[
                    point(0.12, i),
                    point(0.12, i + 1),
                    point(edge(i + 1), i + 1),
                    point(edge(i), i),
                ],
                &[[0, 1, 2], [0, 2, 3]],
            );
        }
    }
}

fn browser() -> (Painted, Painted, Painted) {
    let mut body = Builder::default();
    let mut details = Builder::default();
    let sections = [
        [-6., 0.96, 0.022, 0.022],
        [-4.7, 1.16, 0.12, 0.11],
        [-3.5, 1.61, 0.24, 0.22],
        [-2.45, 2.03, 0.4, 0.39],
        [-1.8, 2.18, 0.68, 0.65],
        [-1.2, 2.2, 0.94, 0.84],
        [-0.55, 2.12, 1.04, 0.96],
        [0.12, 2., 1.01, 0.93],
        [0.75, 2.01, 0.89, 0.8],
        [1.25, 2.12, 0.65, 0.59],
        [1.75, 2.26, 0.46, 0.42],
        [2.22, 2.21, 0.38, 0.35],
        [2.72, 1.95, 0.32, 0.29],
        [3.15, 1.55, 0.27, 0.24],
        [3.52, 1.28, 0.22, 0.21],
        [3.73, 1.23, 0.26, 0.24],
        [3.93, 1.24, 0.32, 0.31],
        [4.09, 1.2, 0.27, 0.29],
        [4.25, 1.11, 0.17, 0.24],
        [4.42, 1.09, 0.16, 0.25],
        [4.48, 1.07, 0.11, 0.21],
    ];
    profile(&mut body, &sections, 0.);
    bars(&mut details, &sections[2..13]);
    for side in [-1., 1.] {
        let at = |x, y, z: f32| Vec3::new(x, y, z * side);
        for (x, bend, girth) in [(-1.08, 0.24, 0.48), (0.97, -0.15, 0.38)] {
            let hip = at(x, 1.92, 0.58);
            let knee = at(x + bend + side * 0.07, 1.04, 0.65);
            let ankle = at(x + side * 0.16, 0.29, 0.65);
            oval(&mut body, hip, Vec3::new(girth + 0.05, 0.79, girth));
            taper(&mut body, hip, knee, girth, 0.27);
            oval(&mut body, knee, Vec3::new(0.3, 0.33, 0.28));
            taper(&mut body, knee, ankle, 0.26, 0.21);
            oval(
                &mut body,
                ankle + Vec3::new(0.055, -0.14, 0.),
                Vec3::new(0.34, 0.31, 0.29),
            );
            for toe in [-1., 0., 1.] {
                let base = ankle + Vec3::new(0.27, -0.16, toe * 0.135);
                taper(
                    &mut details,
                    base,
                    base + Vec3::new(0.15, -0.11, toe * 0.04),
                    0.085,
                    0.028,
                );
            }
        }
        oval(
            &mut body,
            at(3.96, 1.4, 0.235),
            Vec3::new(0.16, 0.075, 0.084),
        );
        oval(
            &mut details,
            at(3.98, 1.32, 0.29),
            Vec3::new(0.077, 0.073, 0.049),
        );
        oval(
            &mut details,
            at(4.38, 1.16, 0.208),
            Vec3::new(0.05, 0.028, 0.028),
        );
    }
    let mut jaw = Builder::default();
    profile(
        &mut jaw,
        &[
            [3.78, 1.02, 0.1, 0.16],
            [3.97, 0.96, 0.14, 0.25],
            [4.2, 0.91, 0.096, 0.21],
            [4.42, 0.9, 0.071, 0.2],
            [4.46, 0.91, 0.046, 0.16],
        ],
        0.,
    );
    (
        painted(body, [117, 143, 91]),
        painted(details, [53, 65, 47]),
        painted(jaw, [186, 177, 116]),
    )
}

fn sleeper() -> (Painted, Painted, Painted) {
    let mut body = Builder::default();
    let mut limbs = Builder::default();
    let mut marks = Builder::default();
    let sections = [
        [-3.9, 0.08, 0.025, 0.025],
        [-3.1, 0.13, 0.11, 0.11],
        [-2.45, 0.24, 0.18, 0.18],
        [-1.86, 0.42, 0.29, 0.28],
        [-1.3, 0.59, 0.46, 0.43],
        [-0.87, 0.69, 0.62, 0.58],
        [-0.41, 0.69, 0.72, 0.65],
        [0.05, 0.65, 0.67, 0.62],
        [0.47, 0.61, 0.55, 0.5],
        [0.83, 0.61, 0.38, 0.35],
        [1.12, 0.54, 0.31, 0.3],
        [1.32, 0.48, 0.39, 0.39],
        [1.53, 0.47, 0.44, 0.44],
        [1.73, 0.44, 0.37, 0.4],
        [1.87, 0.39, 0.3, 0.34],
        [2.14, 0.35, 0.26, 0.33],
        [2.25, 0.34, 0.18, 0.26],
    ];
    profile(&mut body, &sections, 0.);
    bars(&mut marks, &sections[1..10]);
    for side in [-1., 1.] {
        let at = |x, y, z: f32| Vec3::new(x, y, z * side);
        // Thigh folds forward, shin returns to the hock, toes spread on the ground.
        let hip = at(-0.55, 0.63, 0.52);
        let knee = at(0.23, 0.36, 0.72);
        let hock = at(-0.95, 0.17, 0.89);
        oval(&mut limbs, hip, Vec3::new(0.61, 0.56, 0.39));
        taper(&mut limbs, hip, knee, 0.39, 0.23);
        oval(&mut limbs, knee, Vec3::new(0.24, 0.23, 0.22));
        taper(&mut limbs, knee, hock, 0.19, 0.11);
        oval(&mut limbs, hock, Vec3::new(0.15, 0.14, 0.13));
        let pad = at(-0.49, 0.11, 1.01);
        taper(&mut limbs, hock, pad, 0.11, 0.095);
        for toe in [-1., 0., 1.] {
            let tip = at(0.06 - 0.1 * toe * toe, 0.068, 1.03 + toe * 0.16);
            taper(&mut limbs, pad, tip, 0.078, 0.043);
            taper(
                &mut limbs,
                tip,
                tip + Vec3::new(0.13, -0.056, 0.),
                0.045,
                0.007,
            );
        }
        let elbow = at(0.53, 0.23, 0.55);
        taper(&mut limbs, at(0.72, 0.62, 0.34), elbow, 0.145, 0.09);
        taper(&mut limbs, elbow, at(1., 0.12, 0.49), 0.09, 0.058);
        for z in [0.45, 0.54] {
            taper(
                &mut limbs,
                at(0.97, 0.12, 0.49),
                at(1.17, 0.036, z),
                0.044,
                0.009,
            );
        }
        oval(&mut body, at(1.59, 0.67, 0.36), Vec3::new(0.19, 0.095, 0.1));
        let lid = at(1.59, 0.545, 0.437);
        marks.prism(at(1.48, 0.59, 0.417), lid, 0.022);
        marks.prism(lid, at(1.71, 0.56, 0.39), 0.022);
        oval(
            &mut marks,
            at(2.107, 0.436, 0.309),
            Vec3::new(0.058, 0.034, 0.029),
        );
        let lip = at(1.87, 0.245, 0.31);
        marks.prism(at(1.54, 0.31, 0.425), lip, 0.019);
        marks.prism(lip, at(2.19, 0.247, 0.291), 0.019);
    }
    profile(
        &mut body,
        &[
            [1.44, 0.21, 0.16, 0.3],
            [1.67, 0.155, 0.15, 0.355],
            [2.12, 0.13, 0.12, 0.3],
            [2.22, 0.15, 0.08, 0.24],
        ],
        0.,
    );
    (
        painted(body, [173, 96, 58]),
        painted(marks, [74, 39, 28]),
        painted(limbs, [143, 76, 46]),
    )
}

// Open arches leave real holes through the orbits and nasal cavity.
fn skull(b: &mut Builder) {
    oval(b, Vec3::new(1.08, 0.32, 0.), Vec3::new(0.22, 0.27, 0.32));
    for side in [-1., 1.] {
        let at = |x, y, z: f32| Vec3::new(x, y, z * side);
        let brow = at(1.27, 0.61, 0.285);
        let cheek = at(1.26, 0.24, 0.3);
        let bridge = at(1.49, 0.48, 0.24);
        let nose = at(1.94, 0.31, 0.155);
        let hinge = at(1.06, 0.17, 0.245);
        for (a, c, r) in [
            (at(1.03, 0.47, 0.23), brow, 0.091),
            (brow, bridge, 0.065),
            (bridge, at(1.45, 0.247, 0.26), 0.049),
            (cheek, at(1.09, 0.44, 0.29), 0.059),
            (cheek, nose, 0.06),
            (bridge, nose, 0.049),
            (hinge, cheek, 0.057),
            (hinge, at(1.43, 0.065, 0.23), 0.058),
            (at(1.43, 0.065, 0.23), at(1.93, 0.06, 0.14), 0.047),
            (brow, at(1.28, 0.64, 0.), 0.068),
            (bridge, at(1.49, 0.5, 0.), 0.056),
            (nose, at(1.95, 0.31, 0.), 0.067),
            (at(1.93, 0.06, 0.14), at(1.94, 0.06, 0.), 0.048),
        ] {
            b.prism(a, c, r);
        }
        for i in 0..6 {
            let t = i as f32 / 5.;
            let root = cheek.lerp(nose, 0.32 + 0.64 * t);
            taper(
                b,
                root,
                root + Vec3::new(-0.025, -0.134 - 0.025 * t, 0.),
                0.037,
                0.005,
            );
        }
    }
}

fn rib_cage(b: &mut Builder) {
    b.prism(Vec3::new(-1.8, 0.08, 0.), Vec3::new(1., 0.12, 0.), 0.085);
    for i in 0..7 {
        let x = i as f32 * 0.22 - 0.65;
        let r = 0.57 - 0.42 * x * x;
        for side in [-1., 1.] {
            let mut last = Vec3::new(x, 0.1, 0.);
            for j in 1..=5 {
                let (s, c) = (j as f32 * 0.51).sin_cos();
                let next = Vec3::new(x - 0.08 * s, 0.1 + r * (1. - c) * 0.6, side * r * s);
                b.prism(last, next, 0.037);
                last = next;
            }
        }
    }
    for (a, c) in [
        ([-1.3, 0.07, 0.6], [-0.4, 0.07, 1.1]),
        ([0.4, 0.07, -0.9], [1.6, 0.07, -0.56]),
    ] {
        let (a, c) = (Vec3::from(a), Vec3::from(c));
        b.prism(a, c, 0.065);
        for p in [a, c] {
            b.prism(p - Vec3::Z * 0.11, p + Vec3::Z * 0.11, 0.11);
        }
    }
}

fn bones() -> Painted {
    let mut b = Builder::default();
    rib_cage(&mut b);
    skull(&mut b);
    painted(b, [218, 201, 159])
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let (grazer, feet, jaw) = browser();
    let (resting, eyes, legs) = sleeper();
    let (ceratops, beak, horns, lower) = grazers::horned();
    let (stego, spikes, plates, small) = grazers::plated();
    use Motion::*;
    // Keep the dark markings distinct even in deep shade.
    let mut part = |Painted(mesh, colour), motion| Part {
        mesh: meshes.add(mesh),
        paint: materials.add(StandardMaterial {
            base_color: colour,
            emissive: crate::ships::shade_floor_emissive(colour),
            perceptual_roughness: 0.9,
            ..default()
        }),
        motion,
    };
    let mut parts = vec![
        vec![
            part(grazer, Still),
            part(feet, Still),
            part(jaw, Chew(Vec3::new(3.84, 1., 0.))),
        ],
        vec![
            part(resting, Breathe),
            part(eyes, Breathe),
            part(legs, Still),
        ],
        vec![part(bones(), Still)],
        vec![
            part(ceratops, Still),
            part(beak, Still),
            part(horns, Still),
            part(lower, Chew(Vec3::new(2.35, 0.88, 0.))),
        ],
        vec![
            part(stego, Still),
            part(spikes, Still),
            part(plates, Still),
            part(small, Chew(Vec3::new(2.41, 0.65, 0.))),
        ],
    ];
    parts.extend(early::models().map(|model| {
        model
            .into_iter()
            .map(|(mesh, motion)| part(mesh, motion))
            .collect::<Vec<_>>()
    }));
    assert_eq!(parts.len(), cenozoic::BASE);
    parts.extend(cenozoic::ALL.iter().map(|&s| {
        cenozoic::model(s)
            .into_iter()
            .map(|(mesh, motion)| part(mesh, motion))
            .collect::<Vec<_>>()
    }));
    commands.insert_resource(Models { parts });
}

// The browser is modelled at half size. Use the same multiplier for its
// mesh, jaw pivot, feeding reach, terrain samples and trunk clearance.
const SAUROPOD_SCALE: f32 = 2.;
const MUZZLE: f32 = 4.48;

fn footprint(kind: usize) -> (f32, f32, f32, f64) {
    if kind >= cenozoic::BASE {
        cenozoic::ALL[kind - cenozoic::BASE].footprint()
    } else {
        early::footprint(kind)
    }
}

// Distance from a trunk to the entire animal, including the tail and muzzle.
fn clearance(at: DVec2, axis: DVec2, kind: usize, trees: &[(DVec2, f64)]) -> f64 {
    let (tail, nose) = if kind >= early::LYSTRO {
        let (a, b, _, _) = footprint(kind);
        (a as f64, b as f64)
    } else {
        [
            (
                -6. * f64::from(SAUROPOD_SCALE),
                f64::from(MUZZLE * SAUROPOD_SCALE),
            ),
            (-3.9, 2.25),
            (-1.8, 2.05),
            (-3.7, 3.4),
            (-4.8, 3.1),
        ][kind]
    };
    let mut gap = 6.0_f64;
    for &(centre, radius) in trees {
        let d = centre - at;
        let along = d.dot(axis).clamp(tail, nose);
        // The shoulder and hip are wider than the long neck and tail.
        let extra = if kind == 0 {
            (1.0 - (along.abs() - 3.).max(0.) * 0.5).max(0.)
        } else {
            0.
        };
        gap = gap.min((d - axis * along).length() - radius - extra);
        if gap < 1.6 {
            break;
        }
    }
    gap
}

fn eligible(years: f64) -> bool {
    (4000.0..=50e6).contains(&years)
        || (66e6..=201e6).contains(&years)
        || matches!(years, 250e6 | 300e6)
}

fn populate(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    tiles: Option<Res<PlantTiles>>,
    models: Res<Models>,
    settlements: Option<Res<crate::settlement::SettlementTiles>>,
    surveyed: Query<(), With<Surveyed>>,
) {
    let (Some(view), Some(tiles)) = (view, tiles) else {
        return;
    };
    if !eligible(view.grid.spec.snapshot.0)
        || !tiles
            .grid()
            .is_some_and(|g| std::sync::Arc::ptr_eq(g, &view.grid))
    {
        return;
    }
    for tile in tiles
        .placed()
        .filter(|t| t.shown && t.key.class == SizeClass::Shrub && !surveyed.contains(t.entity))
    {
        // A shrub tile fits within one tree tile. Wait for its actual trunks
        // and keep the whole encounter inside the shrub tile with a buffer.
        let centre = tile.key.centre();
        let half = class_tile_m(SizeClass::Shrub) * 0.5;
        let Some(forest) = tiles.placed().find(|t| {
            t.key.class == SizeClass::Tree
                && (t.key.centre() - centre).abs().max_element()
                    < class_tile_m(SizeClass::Tree) * 0.5
        }) else {
            continue;
        };
        commands.entity(tile.entity).insert(Surveyed);
        let age = view.grid.spec.snapshot.0;
        let recent = age <= 50e6;
        let ancient = age >= 250e6;
        let mut candidates: Vec<_> = tile
            .plants
            .iter()
            .filter(|p| recent || ancient || (1.15..=3.5).contains(&p.height_m))
            .collect();
        candidates.sort_unstable_by_key(|p| p.seed.wrapping_mul(2654435761));
        let Some(first) = candidates
            .iter()
            .find(|p| p.height_m <= 2.2)
            .or_else(|| candidates.first())
        else {
            continue;
        };
        let kind = if recent {
            use timefly_core::geo::{geo_to_latlon, render_to_geo};
            let (lat, lon) = geo_to_latlon(render_to_geo(
                view.grid
                    .spec
                    .frame()
                    .local_to_dir(first.local_m.x, first.local_m.z),
            ));
            let continent = timefly_core::vegetation::continent::at_plant(&view.grid, first);
            cenozoic::choose(age, continent, lat, lon, first.biome, first.seed)
                .map(|s| cenozoic::BASE + s as usize)
        } else {
            early::encounter(first.seed, age)
        };
        let Some(kind) = kind else {
            continue;
        };
        let field = if recent {
            settlements
                .as_ref()
                .and_then(|tiles| tiles.field_for(tile.key.rect(), &view.grid))
                .flatten()
        } else {
            None
        };
        let muzzle = match kind {
            k if k >= cenozoic::BASE
                && cenozoic::ALL[k - cenozoic::BASE] == cenozoic::Species::GroundSloth =>
            {
                1.32
            }
            k if k >= early::LYSTRO => footprint(k).1 + 0.75,
            HORNED => 3.34,
            PLATED => 3.04,
            _ => MUZZLE,
        };
        let trees: Vec<_> = forest
            .plants
            .iter()
            .filter(|t| (t.local_m.xz() - centre).abs().max_element() <= half)
            .map(|t| (t.local_m.xz(), f64::from(t.height_m) * 0.06))
            .collect();
        let mut best = None;
        let mut best_gap = 1.6;
        let scale = if kind == 0 { SAUROPOD_SCALE } else { 1. };
        let turns = if matches!(kind, 0 | HORNED | PLATED) {
            12
        } else {
            1
        };
        'sites: for p in candidates {
            if matches!(kind, HORNED | PLATED) && p.height_m > 1.65 {
                continue;
            }
            if kind == 0 && p.height_m < 1.08 * scale {
                continue;
            }
            for turn in 0..turns {
                let yaw = p.yaw + std::f32::consts::TAU * turn as f32 / turns as f32;
                let rotation = Quat::from_rotation_y(yaw);
                let axis = (rotation * Vec3::X).as_dvec3().xz();
                let point = |x: f32, z: f32| {
                    p.local_m + (rotation * Vec3::new(x - muzzle, 0., z) * scale).as_dvec3()
                };
                let body = point(0., 0.).xz();
                // Keep both ends inside the surveyed square, including a trunk buffer.
                if kind == 0 {
                    if [point(-6., 0.), p.local_m]
                        .iter()
                        .any(|end| (end.xz() - centre).abs().max_element() > half - 5.)
                    {
                        continue;
                    }
                } else if (body - centre).abs().max_element() > half - 11. {
                    continue;
                }
                let gap = clearance(body, axis, kind, &trees);
                if gap <= best_gap {
                    continue;
                }
                let ground =
                    |v: DVec3| drawn_ground_m(&view.grid, &view.settings, v.x, v.z, 0) as f64;
                let mut at = point(0., 0.);
                at.y = ground(at);
                let (rear, front, width, tolerance) = match kind {
                    k if k >= early::LYSTRO => footprint(k),
                    0 => (-1.3, 1.2, 0.85, 0.13 * f64::from(scale)),
                    HORNED | PLATED => (-1.3, 1.3, 0.88, 0.12),
                    1 => (-1., 2.2, 0.7, 0.075),
                    _ => (-1.6, 2.05, 1., 0.06),
                };
                if field.as_ref().is_some_and(|f| f.cleared(at.x, at.z))
                    || near_drawn_water(&view.grid, at.x, at.z)
                    || [rear, front].into_iter().any(|x| {
                        [-width, width]
                            .into_iter()
                            .any(|z| (ground(point(x, z)) - at.y).abs() > tolerance)
                    })
                    || (matches!(kind, HORNED | PLATED)
                        && ((ground(p.local_m) - at.y).abs() > 0.16
                            || ground(point(if kind == PLATED { -4.8 } else { -3.7 }, 0.))
                                > at.y + 0.64))
                    || (kind == 0
                        && ((ground(p.local_m) - at.y).abs() > 0.18
                            || ground(point(-6., 0.)) > at.y + 0.85 * f64::from(scale)))
                {
                    continue;
                }
                best_gap = gap;
                best = Some((p, at, yaw));
                if gap >= 5. {
                    break 'sites;
                }
            }
        }
        let Some((p, at, yaw)) = best else { continue };
        let mut herd = vec![(at, scale)];
        if recent && cenozoic::ALL[kind - cenozoic::BASE].family() {
            let rot = Quat::from_rotation_y(yaw);
            let axis = (rot * Vec3::X).as_dvec3().xz();
            for (z, size) in [(4., 0.58), (-5., 0.91)] {
                let mut pos = at + (rot * Vec3::new(-1.4, 0., z)).as_dvec3();
                let ground =
                    |x: f64, z: f64| f64::from(drawn_ground_m(&view.grid, &view.settings, x, z, 0));
                pos.y = ground(pos.x, pos.z);
                if (pos.xz() - centre).abs().max_element() > half - 9.
                    || clearance(pos.xz(), axis, kind, &trees) < 1.6
                    || near_drawn_water(&view.grid, pos.x, pos.z)
                    || field.as_ref().is_some_and(|f| f.cleared(pos.x, pos.z))
                {
                    continue;
                }
                if [-1.4, 1.2].into_iter().all(|x| {
                    [-0.85, 0.85].into_iter().all(|w| {
                        let v = pos + (rot * Vec3::new(x, 0., w) * size).as_dvec3();
                        (ground(v.x, v.z) - pos.y).abs() < 0.1 * f64::from(size)
                    })
                }) {
                    herd.push((pos, size));
                }
            }
        }
        for (at, scale) in herd {
            for part in &models.parts[kind] {
                commands.spawn((
                    ChildOf(tile.entity),
                    Mesh3d(part.mesh.clone()),
                    MeshMaterial3d(part.paint.clone()),
                    RenderLayers::layer(TERRAIN_LAYER),
                    VisibilityRange {
                        start_margin: 0.0..0.0,
                        end_margin: 85.0..110.0,
                        use_aabb: false,
                    },
                    Pose {
                        at,
                        yaw,
                        scale,
                        phase: (p.seed % 631) as f32 * 0.01 + (scale - 1.) * 5.,
                        motion: part.motion,
                    },
                ));
            }
        }
    }
}

fn animate(
    time: Res<Time>,
    origin: Option<Res<RenderOrigin>>,
    mut parts: Query<(&Pose, &mut Transform)>,
) {
    let origin = origin.as_deref().copied().unwrap_or_default();
    for (pose, mut transform) in &mut parts {
        let mut t = Transform::from_translation(origin.to_render(pose.at))
            .with_rotation(Quat::from_rotation_y(pose.yaw))
            .with_scale(Vec3::splat(pose.scale));
        let clock = time.elapsed_secs();
        match pose.motion {
            Motion::Still => {}
            Motion::Breathe => t.scale.y += 0.036 * (clock * 1.45 + pose.phase).sin(),
            Motion::Tusks(root) => {
                // Short juvenile tusks stay seated at the upper jaw.
                if pose.scale < 0.7 {
                    let shrink = Vec3::new(0.29, 0.47, 0.75);
                    t.translation += t.rotation * (root * (Vec3::ONE - shrink) * pose.scale);
                    t.scale *= shrink;
                }
            }
            Motion::Swing(pivot) | Motion::Nod(pivot, _) => {
                let hinge = pivot * pose.scale;
                let turn = match pose.motion {
                    Motion::Nod(_, amplitude) => Quat::from_rotation_z(
                        -amplitude * (0.5 + 0.5 * (clock * 0.82 + pose.phase).sin()),
                    ),
                    _ => Quat::from_rotation_x(0.16 * (clock * 1.18 + pose.phase).sin()),
                };
                t.translation += t.rotation * (hinge - turn * hinge);
                t.rotation *= turn;
            }
            Motion::Chew(pivot) => {
                let hinge = pivot * pose.scale;
                let turn = Quat::from_rotation_z(-0.11 * (1. + (clock * 5. + pose.phase).sin()));
                t.translation += t.rotation * (hinge - turn * hinge);
                t.rotation *= turn;
            }
        }
        transform.set_if_neq(t);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn low_grazers_follow_their_snapshots() {
        for (age, kind) in [
            (66., Some(HORNED)),
            (100., None),
            (150., Some(PLATED)),
            (200., None),
        ] {
            assert_eq!(grazers::encounter(4, age * 1e6), kind);
            assert_eq!(grazers::encounter(0, age * 1e6), Some(0));
        }
        for (body, details, ornament, jaw) in [grazers::horned(), grazers::plated()] {
            for Painted(mesh, _) in [body, details, ornament, jaw] {
                assert!(mesh.count_vertices() > 0);
            }
        }
    }
    #[test]
    fn dinosaur_snapshots() {
        for age in [66., 100., 150., 200., 201., 250., 300.] {
            assert!(eligible(age * 1e6));
        }
        for age in [0., 65., 225., 280., 400.] {
            assert!(!eligible(age * 1e6));
        }
    }
    #[test]
    fn painted_geometry() {
        let (body, feet, jaw) = browser();
        let (rest, eyes, legs) = sleeper();
        for Painted(mesh, colour) in [body, feet, jaw, rest, eyes, legs, bones()] {
            assert!(mesh.count_vertices() > 0);
            assert!(crate::ships::shade_floor_emissive(colour).red > 0.);
        }
    }

    #[test]
    fn skull_has_paired_teeth_and_fits_the_skeleton_footprint() {
        let mut b = Builder::default();
        skull(&mut b);
        for side in [-1., 1.] {
            assert!(
                b.positions()
                    .iter()
                    .any(|v| v.x > 1.7 && v.z * side > 0.1 && (0.12..0.18).contains(&v.y))
            );
        }
        assert!(
            b.positions()
                .iter()
                .all(|v| v.is_finite() && v.x <= 2.05 && v.y >= 0.)
        );
    }

    #[test]
    fn clearance_includes_tail_neck_and_trunk_width() {
        for y in [-12., -6., 0., 4.48, 8.96] {
            assert!(clearance(DVec2::ZERO, DVec2::Y, 0, &[(DVec2::new(2., y), 0.8)]) < 1.6);
        }
        assert!(clearance(DVec2::ZERO, DVec2::Y, 0, &[(DVec2::new(5., 0.), 0.8)]) > 3.);
    }
}
