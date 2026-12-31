//! The chimneys on the houses of the cold lands ([`timefly_core::settlement::chimneys`] says which
//! have one and when it smokes): where each stands on its roof, for the drawing, the colliders and
//! the smoke.
//!
//! The forms' meshes are drawn at any size, so a stack cannot be part of them: at one house's scale
//! it would be a slab, at the next a stick. Each is a box of its own in metres instead, up through
//! the ridge. Europe's town houses have theirs in their meshes ([`crate::meshes::town_house`]):
//! those are only noted here, for their smoke.

use std::collections::HashMap;
use timefly_core::deep_time::YearCe;

use bevy_math::{DVec2, DVec3, Quat, Vec2, Vec3};
use bevy_transform::components::Transform;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::geo::render_to_geo;
use timefly_core::settlement::architecture::Design;
use timefly_core::settlement::chimneys::{HOUSE_M2, HOUSE_TOP_M, Smoke, Winters};
use timefly_core::settlement::sites::{biome_at, seed_unit_at};
use timefly_core::settlement::{Climate, KitId};
use timefly_geom::Builder;

use crate::finishes::Finish;
use crate::meshes::MESHES;
use crate::tiles::{Band, PlacedBuilding, SettlementSource};

/// What a stack is built of.
#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Masonry {
    Brick,
    /// Brick under limewash or render.
    White,
    /// Fieldstone.
    Stone,
}

impl Masonry {
    /// The finish it is drawn in on a building of the settlement's own.
    pub fn finish(self) -> Finish {
        match self {
            Masonry::Brick => Finish::Brick,
            Masonry::White => Finish::Lime,
            Masonry::Stone => Finish::Granite,
        }
    }

    /// Its colour (sRGB) on a mapped one, whose plain parts are painted.
    pub fn colour(self) -> [u8; 3] {
        match self {
            Masonry::Brick => [136, 78, 62],
            Masonry::White => [212, 208, 198],
            Masonry::Stone => [128, 124, 116],
        }
    }
}

/// A part of a stack that is a metre wide, deep and high: its middle, its size, and whether it is a
/// clay pot, which is not of the stack's own masonry.
type Part = ([f32; 3], [f32; 3], bool);

/// The shaft, the course of bricks that stands out near its top, and the pot over its flue.
pub const PARTS: [Part; 3] = [
    ([0.0, 0.45, 0.0], [1.0, 0.9, 1.0], false),
    ([0.0, 0.82, 0.0], [1.2, 0.08, 1.2], false),
    ([0.0, 0.94, 0.0], [0.5, 0.12, 0.5], true),
];
/// The pots' colour (sRGB) on a mapped house: sooty.
const POT: [u8; 3] = [74, 58, 50];

/// A house's chimney. Its place is the way from its building's middle and foot, along the
/// building's own axes (m); a mapped building's are the region's.
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Chimney {
    /// The middle of its foot, within the roof, and half its sides.
    pub foot: [f32; 3],
    pub half: [f32; 2],
    pub height_m: f32,
    pub masonry: Masonry,
    /// `false` where the building's own mesh has it.
    pub drawn: bool,
    pub smoke: Smoke,
}

/// How far (m) a stack stands over its roof's ridge.
const OVER_RIDGE_M: [f32; 2] = [0.65, 1.1];
/// How far (m) its foot is let into the roof under the lowest part of the slopes it stands on.
const LET_IN_M: f32 = 0.12;
/// Half a stack's sides (m), along the ridge and across it.
const HALF_M: [[f32; 2]; 2] = [[0.27, 0.27], [0.42, 0.3]];

/// A house's roof as a stack meets it.
#[derive(Copy, Clone, Debug, PartialEq)]
struct Roof {
    /// Half its ridge (m), and its height over the foot of the house (m).
    ridge_half_m: f32,
    ridge_m: f32,
    /// How far (m) it falls for each metre away from the ridge.
    fall: f32,
}

/// A stack on `roof`, of the house of `seed`: its place along the ridge, over it or just behind,
/// its half sides, and its foot and height.
fn stack(roof: Roof, seed: u32) -> (Vec2, [f32; 2], f32, f32) {
    let roll = |k: u64| seed_unit_at(seed, STREAM_STACK, k) as f32;
    let half = HALF_M[usize::from(roll(0) < 0.4)];
    // Over the stove, which stands towards the middle of the house more often than at its end.
    let reach = (roof.ridge_half_m - half[0] - 0.35).max(0.0);
    let along = (0.1 + 0.6 * roll(1)) * reach * if roll(2) < 0.5 { 1.0 } else { -1.0 };
    let behind = if roof.fall > 0.0 {
        -half[1] * 2.0 * roll(3)
    } else {
        -0.5 * half[1]
    };
    let drop = roof.fall * (behind.abs() + half[1]) + LET_IN_M;
    let over = OVER_RIDGE_M[0] + (OVER_RIDGE_M[1] - OVER_RIDGE_M[0]) * roll(4);
    (
        Vec2::new(along, behind),
        half,
        roof.ridge_m - drop,
        drop + over,
    )
}

const STREAM_STACK: u32 = 122;
const STREAM_MASONRY: u32 = 123;

/// The kit families whose houses never had a chimney, whatever the country came to build later:
/// the tents, sod houses, huts and lodges, and the lands that warmed a bed or a brazier.
fn without(family: &str) -> bool {
    !matches!(
        family,
        "european-timber"
            | "russian-izba"
            | "east-slavic-khata"
            | "frontier-timber"
            | "georgian-brick"
            | "canal-brick"
            | "european-town"
            | "modern"
            | "metro"
            | "metro-dense"
    )
}

/// The roof of `b`, if it is a house that a stack can stand on.
fn roof_of(b: &PlacedBuilding) -> Option<Roof> {
    let [hx, hz] = b.building.footprint.half.map(|h| h as f32);
    let h = b.building.height_m;
    // (Half the ridge as a share of the side along it; how much of the height the roof falls to
    // its eaves; the height of the roof under a parapet.)
    let (ridge, fall, top) = match MESHES[usize::from(b.mesh)] {
        "gabled_house" | "porch_house" => (0.5, 0.25, 1.0),
        "thatched_house" => (0.5, 0.55, 1.0),
        "hipped_house" => (0.22, 0.25, 1.0),
        "low_rise" => (0.5, 0.0, 1.0),
        // Its roof lies within a parapet.
        "house" => (0.44, 0.0, 0.88),
        _ => return None,
    };
    Some(Roof {
        ridge_half_m: ridge * 2.0 * hx,
        ridge_m: h * top,
        fall: fall * h / hz.max(0.1),
    })
}

/// The chimneys of the town houses whose meshes have them: the middle and half the sides of each
/// one's largest, in its unit mesh.
fn built_in(design: Design) -> Option<([f32; 2], [f32; 2])> {
    Some(match design {
        Design::TerraceHouse => ([-0.43, -0.01], [0.07, 0.08]),
        Design::ParapetHouse => ([-0.435, 0.185], [0.065, 0.085]),
        Design::GableHouse => ([0.0, -0.3], [0.1, 0.06]),
        Design::JettyHouse => ([0.29, -0.23], [0.09, 0.07]),
        Design::MansardHouse => ([-0.47, 0.0], [0.03, 0.26]),
        Design::TileHouse => ([0.31, -0.175], [0.05, 0.045]),
        _ => return None,
    })
}

/// What the stacks of a tile are raised by.
pub(crate) struct Raising<'a> {
    source: &'a SettlementSource,
    winters: Winters,
}

impl<'a> Raising<'a> {
    /// Round `at` (region-local); `None` where no house there has one.
    pub fn at(source: &'a SettlementSource, at: DVec2) -> Option<Raising<'a>> {
        let spec = &source.grid.spec;
        let geo = render_to_geo(spec.frame().basis().local_to_dir(at.x, at.y));
        let winters = Winters::at(geo, spec.snapshot.date());
        (winters.share(Climate::Cold) > 0.0).then_some(Raising { source, winters })
    }

    /// Whether the house of `seed` at `at` has one, and when it smokes.
    fn smoke(&self, at: DVec2, seed: u32) -> Option<Smoke> {
        let age = self.source.grid.spec.snapshot;
        let biome = biome_at(&self.source.grid, age, at.x, at.y, seed);
        let has = self.winters.has(Climate::of(biome), seed);
        has.then(|| self.winters.smoke(biome, seed))
    }

    /// What a stack of the house of `seed` is built of, in `family`'s kit.
    fn masonry(&self, family: &str, seed: u32) -> Masonry {
        let roll = seed_unit_at(seed, STREAM_MASONRY, 0);
        let year = self.source.grid.spec.snapshot.date();
        let (stone, white) = match family {
            "european-timber" => (0.5, 0.2),
            "russian-izba" | "east-slavic-khata" => (0.0, 0.6),
            _ if year < YearCe(1950.0) => (0.05, 0.2),
            _ => (0.05, 0.45),
        };
        match roll {
            r if r < stone => Masonry::Stone,
            r if r < stone + white => Masonry::White,
            _ => Masonry::Brick,
        }
    }

    /// The chimney of a building of the settlement's own.
    pub fn of_placed(&self, b: &PlacedBuilding) -> Option<Chimney> {
        let family = self.source.kits.family(b.kit).id.as_str();
        if b.band == Band::CityBlock || without(family) {
            return None;
        }
        let half = b.building.footprint.half;
        let at = DVec2::from(b.building.footprint.centre);
        let h = b.building.height_m;
        if let Some((mid, side)) = Design::from_form(b.building.form).and_then(built_in) {
            let scale = Vec2::new(half[0] as f32, half[1] as f32) * 2.0;
            return Some(Chimney {
                foot: [mid[0] * scale.x, 0.8 * h, mid[1] * scale.y],
                half: [side[0] * scale.x, side[1] * scale.y],
                height_m: 0.2 * h,
                masonry: Masonry::Brick,
                drawn: false,
                smoke: self.smoke(at, b.seed)?,
            });
        }
        if 4.0 * half[0] * half[1] > HOUSE_M2 || h > HOUSE_TOP_M {
            return None;
        }
        let roof = roof_of(b)?;
        let smoke = self.smoke(at, b.seed)?;
        let (at, half, foot_m, height_m) = stack(roof, b.seed);
        Some(Chimney {
            foot: [at.x, foot_m, at.y],
            half,
            height_m,
            masonry: self.masonry(family, b.seed),
            drawn: true,
            smoke,
        })
    }

    /// The chimney of a mapped house of `seed` in `kit`, whose ridge runs from `ridge[0]` to
    /// `ridge[1]` (region-local) `ridge_m` over its ground, its roof falling `fall` for each metre
    /// from it. Its place is the way from `ridge`'s middle.
    pub fn of_mapped(
        &self,
        kit: KitId,
        seed: u32,
        ridge: [DVec2; 2],
        roof: [f32; 2],
    ) -> Option<Mapped> {
        let family = self.source.kits.family(kit).id.as_str();
        if without(family) {
            return None;
        }
        let mid = (ridge[0] + ridge[1]) / 2.0;
        let smoke = self.smoke(mid, seed)?;
        let along = (ridge[1] - ridge[0]).as_vec2();
        let [ridge_m, fall] = roof;
        let roof = Roof {
            ridge_half_m: along.length() / 2.0,
            ridge_m,
            fall,
        };
        let (at, half, foot_m, height_m) = stack(roof, seed);
        let way = along.normalize_or(Vec2::X);
        let on = mid + (way * at.x + way.perp() * at.y).as_dvec2();
        Some(Mapped {
            at: on,
            yaw: (-way.y).atan2(way.x),
            chimney: Chimney {
                foot: [0.0, foot_m, 0.0],
                half,
                height_m,
                masonry: self.masonry(family, seed),
                drawn: true,
                smoke,
            },
        })
    }
}

/// A mapped house's chimney: where it stands (region-local) and how it is turned.
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Mapped {
    pub at: DVec2,
    pub yaw: f32,
    pub chimney: Chimney,
}

impl Mapped {
    /// The middle of its mouth in the region, over ground at `ground_m`.
    pub fn mouth(&self, ground_m: f32) -> DVec3 {
        let up = f64::from(ground_m + self.chimney.foot[1] + self.chimney.height_m);
        DVec3::new(self.at.x, up, self.at.y)
    }

    /// Draws it into the meshes of a chunk at `origin`, by their paint.
    pub(crate) fn draw(
        &self,
        origin: DVec2,
        ground_m: f32,
        meshes: &mut HashMap<[u8; 3], Builder>,
    ) {
        let Chimney {
            foot,
            half,
            height_m,
            masonry,
            ..
        } = self.chimney;
        let at = (self.at - origin).as_vec2();
        let stand = Vec3::new(at.x, ground_m + foot[1], at.y);
        let turn = Quat::from_rotation_y(self.yaw);
        let scale = Vec3::new(2.0 * half[0], height_m, 2.0 * half[1]);
        for (middle, size, pot) in PARTS {
            let paint = if pot { POT } else { masonry.colour() };
            let middle = stand + turn * (Vec3::from(middle) * scale);
            let mesh = meshes.entry(paint).or_default();
            mesh.cuboid(middle, Vec3::from(size) * scale, turn);
        }
    }

    /// Its box.
    pub fn obstacle(&self, ground_m: f32) -> Obstacle {
        let half_h = self.chimney.height_m / 2.0;
        Obstacle::OrientedBox {
            centre_m: self.mouth(ground_m) - DVec3::Y * f64::from(half_h),
            half_m: Vec3::new(self.chimney.half[0], half_h, self.chimney.half[1]),
            yaw: self.yaw,
        }
    }
}

impl PlacedBuilding {
    /// A place given along its own axes from its foot, in the region.
    fn own_to_region(&self, [x, y, z]: [f32; 3]) -> DVec3 {
        let f = self.building.footprint;
        let (s, c) = f.yaw.sin_cos();
        let (x, z) = (f64::from(x), f64::from(z));
        DVec3::new(
            f.centre[0] + c * x + s * z,
            f64::from(self.ground_m + y),
            f.centre[1] - s * x + c * z,
        )
    }

    /// The middle of its chimney's mouth in the region, and when that smokes.
    pub fn chimney_mouth(&self) -> Option<(DVec3, Smoke)> {
        let c = self.chimney?;
        let mouth = [c.foot[0], c.foot[1] + c.height_m, c.foot[2]];
        Some((self.own_to_region(mouth), c.smoke))
    }

    /// The chimney it is drawn with besides its mesh: the way from [`PARTS`] to the axes of
    /// [`crate::meshes::building_transform`], in which the house is a unit wide, deep and high.
    pub fn chimney_transform(&self) -> Option<Transform> {
        let c = self.chimney.filter(|c| c.drawn)?;
        let [hx, hz] = self.building.footprint.half.map(|h| h as f32);
        let house = Vec3::new(2.0 * hx, self.building.height_m, 2.0 * hz);
        let size = Vec3::new(2.0 * c.half[0], c.height_m, 2.0 * c.half[1]);
        Some(Transform {
            translation: Vec3::from(c.foot) / house,
            scale: size / house,
            ..Transform::IDENTITY
        })
    }

    /// The box of the chimney it is drawn with besides its mesh.
    pub(crate) fn chimney_obstacle(&self) -> Option<Obstacle> {
        let c = self.chimney.filter(|c| c.drawn)?;
        let half_h = c.height_m / 2.0;
        Some(Obstacle::OrientedBox {
            centre_m: self.own_to_region([c.foot[0], c.foot[1] + half_h, c.foot[2]]),
            half_m: Vec3::new(c.half[0], half_h, c.half[1]),
            yaw: self.building.footprint.yaw as f32,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meshes::{form_meshes, mesh_index};
    use crate::test_support::flat_source_in;
    use crate::tiles::PlatformFace;
    use bevy_mesh::{Mesh, VertexAttributeValues};
    use std::sync::Arc;
    use timefly_core::deep_time::CalendarYear;
    use timefly_core::region::biome::BiomeClass;
    use timefly_core::settlement::{Building, OrientedRect};

    const TROMSO: [f64; 2] = [69.65, 18.96];
    const HALF: [f64; 2] = [5.0, 4.0];
    const HIGH_M: f32 = 7.5;
    const FORMS: [&str; 6] = [
        "gabled_house",
        "porch_house",
        "thatched_house",
        "hipped_house",
        "low_rise",
        "house",
    ];

    fn source([lat, lon]: [f64; 2], year: i32) -> SettlementSource {
        let mut source = flat_source_in(lat, lon, 10.0, CalendarYear(year));
        // Under spruce in the north, and under palms by the equator.
        let biome = if lat > 45.0 {
            BiomeClass::Boreal
        } else {
            BiomeClass::TropicalRainforest
        };
        let grid = Arc::make_mut(&mut source.grid);
        for field in [&mut grid.inner, &mut grid.apron] {
            field.surface_mut().fill([biome as u8, 0, 0, 0]);
        }
        source
    }

    fn house(source: &SettlementSource, family: &str, mesh: &str, seed: u32) -> PlacedBuilding {
        let kit = |k: &KitId| source.kits.family(*k).id == family;
        PlacedBuilding {
            building: Building {
                form: Design::Factory.form(),
                material: timefly_core::settlement::MaterialId(0),
                footprint: OrientedRect {
                    centre: [120.0, -80.0],
                    half: HALF,
                    yaw: 0.6,
                },
                height_m: HIGH_M,
            },
            ground_m: 10.0,
            seed,
            kit: (0..200).map(KitId).find(kit).expect("the kit"),
            mesh: mesh_index(mesh).expect("the form") as u16,
            platform_base_m: Some(10.0),
            platform: PlatformFace::Foundation,
            temperate: true,
            band: Band::Any,
            block_offset: [0.0; 3],
            chimney: None,
        }
    }

    /// How high the roof of `mesh` is over (x, z), and its top.
    fn roof(mesh: &Mesh, x: f32, z: f32) -> Option<f32> {
        let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("positions");
        };
        let corners: Vec<Vec3> = mesh
            .indices()
            .unwrap()
            .iter()
            .map(|k| at[k].into())
            .collect();
        let over = |&[a, b, c]: &[Vec3; 3]| {
            let flat = |v: Vec3| Vec2::new(v.x, v.z);
            let area = (flat(b) - flat(a)).perp_dot(flat(c) - flat(a));
            if area.abs() < 1e-6 {
                return None;
            }
            let p = Vec2::new(x, z);
            let u = (p - flat(a)).perp_dot(flat(c) - flat(a)) / area;
            let v = (flat(b) - flat(a)).perp_dot(p - flat(a)) / area;
            (u >= -1e-4 && v >= -1e-4 && u + v <= 1.0001)
                .then_some(a.y + u * (b.y - a.y) + v * (c.y - a.y))
        };
        corners
            .as_chunks::<3>()
            .0
            .iter()
            .filter_map(over)
            .reduce(f32::max)
    }

    #[test]
    fn stacks_stand_in_their_roofs_and_over_them() {
        let source = source(TROMSO, 1929);
        let raising = Raising::at(&source, DVec2::ZERO).unwrap();
        let meshes = form_meshes();
        let size = Vec3::new(2.0 * HALF[0] as f32, HIGH_M, 2.0 * HALF[1] as f32);
        for form in FORMS {
            let mesh = &meshes[mesh_index(form).unwrap()];
            let b = house(&source, "european-timber", form, 0);
            let mut seen = 0;
            for seed in 0..60 {
                let Some(c) = raising.of_placed(&PlacedBuilding { seed, ..b }) else {
                    continue;
                };
                seen += 1;
                let top = c.foot[1] + c.height_m;
                for (sx, sz) in [
                    (-1.0, -1.0),
                    (1.0, -1.0),
                    (1.0, 1.0),
                    (-1.0, 1.0),
                    (0.0, 0.0),
                ] {
                    let x = (c.foot[0] + sx * c.half[0]) / size.x;
                    let z = (c.foot[2] + sz * c.half[1]) / size.z;
                    let over = roof(mesh, x, z).map(|y| y * size.y);
                    let over = over.unwrap_or_else(|| panic!("{form}: off the roof at {x}, {z}"));
                    assert!(c.foot[1] < over, "{form} floats: {} over {over}", c.foot[1]);
                    assert!(top > over + 0.5, "{form}: {top} is too low over {over}");
                }
            }
            assert!(seen > 30, "{form}: {seen} of 60");
        }
    }

    #[test]
    fn blocks_of_flats_tents_and_warm_lands_have_none() {
        let many = |at: [f64; 2], year: i32, family: &str, change: &dyn Fn(&mut PlacedBuilding)| {
            let source = source(at, year);
            let Some(raising) = Raising::at(&source, DVec2::ZERO) else {
                return 0;
            };
            let mut b = house(&source, family, "gabled_house", 0);
            change(&mut b);
            let have = |seed| raising.of_placed(&PlacedBuilding { seed, ..b }).is_some();
            (0..100).filter(|k| have(k * 977)).count()
        };
        let same = |_: &mut PlacedBuilding| ();
        assert!(many(TROMSO, 2026, "modern", &same) > 60);
        assert_eq!(
            many(TROMSO, 2026, "modern", &|b| b.building.height_m = 27.0),
            0
        );
        let long = |b: &mut PlacedBuilding| b.building.footprint.half = [40.0, 7.0];
        assert_eq!(many([68.97, 33.09], 1991, "modern", &long), 0, "Murmansk");
        assert_eq!(many(TROMSO, 1526, "steppe-yurt", &same), 0);
        assert_eq!(many([1.35, 103.8], 2026, "modern", &same), 0, "Singapore");
        // Before there were any in the north.
        assert_eq!(many(TROMSO, 960, "european-timber", &same), 0);
    }

    #[test]
    fn the_fly_meets_a_stack_where_it_is_drawn() {
        let source = source(TROMSO, 1929);
        let raising = Raising::at(&source, DVec2::ZERO).unwrap();
        let mut b = house(&source, "european-timber", "gabled_house", 0);
        b.chimney = (0..50).find_map(|seed| raising.of_placed(&PlacedBuilding { seed, ..b }));
        let (mouth, _) = b.chimney_mouth().unwrap();
        let drawn = crate::meshes::building_transform(&b.building, b.ground_m)
            * b.chimney_transform().unwrap();
        let top = drawn * Vec3::Y;
        assert!((top - mouth.as_vec3()).length() < 0.01, "{top} {mouth}");
        let Some(Obstacle::OrientedBox {
            centre_m, half_m, ..
        }) = b.chimney_obstacle()
        else {
            panic!("a box");
        };
        let middle = drawn * (Vec3::Y / 2.0);
        assert!(
            (middle - centre_m.as_vec3()).length() < 0.01,
            "{middle} {centre_m}"
        );
        assert!((centre_m.y + f64::from(half_m.y) - mouth.y).abs() < 1e-3);
        // One in the house's own mesh smokes, but is neither drawn nor met twice.
        b.chimney = b.chimney.map(|c| Chimney { drawn: false, ..c });
        assert!(b.chimney_mouth().is_some() && b.chimney_transform().is_none());
        assert!(b.chimney_obstacle().is_none());
    }

    #[test]
    fn a_mapped_house_has_its_stack_on_its_ridge() {
        let source = source(TROMSO, 2026);
        let raising = Raising::at(&source, DVec2::ZERO).unwrap();
        let kit = house(&source, "modern", "gabled_house", 0).kit;
        let ridge = [DVec2::new(30.0, 40.0), DVec2::new(36.0, 48.0)];
        let of = |seed| raising.of_mapped(kit, seed, ridge, [8.0, 0.7]);
        let all: Vec<Mapped> = (0..60).filter_map(of).collect();
        assert!(all.len() > 30);
        let way = (ridge[1] - ridge[0]).normalize();
        for m in all {
            let off = m.at - (ridge[0] + ridge[1]) / 2.0;
            assert!(
                off.dot(way).abs() < 5.0 && off.perp_dot(way).abs() < 0.7,
                "{off}"
            );
            assert!(m.mouth(12.0).y > 20.5);
            let mut meshes = HashMap::new();
            m.draw(DVec2::ZERO, 12.0, &mut meshes);
            assert_eq!(meshes.len(), 2, "its masonry and its pot");
        }
    }
}
