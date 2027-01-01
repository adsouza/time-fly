//! What a mapped building tells of the homes in it.

use super::*;
use bevy_mesh::Mesh;
use timefly_core::settlement::KitId;
use timefly_core::settlement::layout::MaterialId;

/// The most floor (m²) and the most height (m) of a building with homes to enter: past these
/// it is as likely a school, a store or an office.
const HOMES_M2: f64 = 900.;
const HOMES_TOP_M: f32 = 40.;

/// A mapped building drawn by itself: its windowed walls and the slabs it is solid by, both as
/// the whole chunk of the survey it is in has them.
pub struct Alone {
    pub walls: Mesh,
    pub obstacles: Vec<Obstacle>,
}

impl Solid {
    /// Whether people may live in it: an ordinary building with windows, standing on the ground.
    pub fn homely(&self) -> bool {
        self.form == 0
            && !self.point
            && self.facade.is_some()
            && self.base <= 0.15
            && (2.6..HOMES_TOP_M).contains(&self.eaves_m())
            && self.rings.first().is_some_and(|r| r.len() >= 4)
            && self.floor_m2() <= HOMES_M2
    }

    /// Whether shops may stand on its walls with rooms behind them.
    pub fn has_street_front(&self) -> bool {
        self.streetfront_outline().is_some() && self.eaves_m() >= 2.6
    }

    /// The colour of its walls, where shops may stand on them and they have no windows: a
    /// basilica's, a warehouse's.
    pub fn plain_front(&self) -> Option<[u8; 3]> {
        (self.facade.is_none() && self.has_street_front()).then_some(self.wall)
    }

    /// Draws one with a [`Self::plain_front`] as [`Self::draw`] does, but for its walls: those go
    /// into `walls`, where they can be told from its neighbours'.
    pub fn draw_apart(
        &self,
        origin: DVec2,
        meshes: &mut HashMap<[u8; 3], Builder>,
        walls: &mut Facades,
        obstacles: &mut Vec<Obstacle>,
    ) {
        let facade = Some(Facade {
            seed: 0,
            material: 0,
            kit: None,
        });
        let apart = Self {
            facade,
            ..self.clone()
        };
        apart.draw(origin, meshes, walls, obstacles);
    }

    fn floor_m2(&self) -> f64 {
        let corner = |k: usize| self.rings.iter().flatten().nth(k).copied();
        let area = |t: &[usize; 3]| {
            let [Some(a), Some(b), Some(c)] = t.map(corner) else {
                return 0.;
            };
            (b - a).perp_dot(c - a).abs() / 2.
        };
        self.triangles.iter().map(area).sum()
    }

    /// Its footprint's rings, the outer one first (region-local `(x, z)`).
    pub fn rings(&self) -> &[Vec<DVec2>] {
        &self.rings
    }

    /// The height (m) its windows are counted up from.
    pub fn foot_m(&self) -> f32 {
        self.ground_m + self.base
    }

    /// How high its walls are over [`Self::foot_m`] (m).
    pub fn eaves_m(&self) -> f32 {
        self.wall_top() - self.base
    }

    /// The seed its windows vary by, their material, and the kit whose town houses they belong
    /// with (`None`: the metro's modern facades); `None` where it has none.
    pub fn windows(&self) -> Option<(u32, MaterialId, Option<KitId>)> {
        self.facade.map(|f| (f.seed, MaterialId(f.material), f.kit))
    }

    /// It drawn by itself in the chunk at `origin`; `None` where it has neither windows nor a
    /// [`Self::plain_front`].
    pub fn alone(&self, origin: DVec2) -> Option<Alone> {
        let (mut plain, mut facades) = (HashMap::new(), Facades::default());
        let mut obstacles = Vec::new();
        if self.plain_front().is_some() {
            self.draw_apart(origin, &mut plain, &mut facades, &mut obstacles);
        } else {
            self.draw(origin, &mut plain, &mut facades, &mut obstacles);
        }
        let walls = facades.into_values().next()?.finish()?;
        Some(Alone { walls, obstacles })
    }
}

#[cfg(any(test, feature = "test-support"))]
impl Solid {
    /// A plain mapped block of outline `ring` on ground at `ground_m`, `top` (m) high.
    pub fn block_of(ring: [DVec2; 4], ground_m: f32, top: f32, seed: u32) -> Self {
        Self {
            rings: vec![ring.to_vec()],
            triangles: vec![[0, 1, 2], [0, 2, 3]],
            base: 0.,
            top,
            ground_m,
            foundation_m: ground_m - 0.4,
            form: 0,
            point: false,
            roof_shape: 0,
            roof_rise: 0.,
            attic: None,
            facade: Some(Facade {
                seed,
                material: timefly_core::settlement::layout::MATERIAL_BAKED_BRICK.0,
                kit: None,
            }),
            wall: [138, 134, 128],
            roof: [128, 130, 126],
            chimney: None,
        }
    }

    /// It with plain walls.
    pub fn without_windows(self) -> Self {
        Self {
            facade: None,
            ..self
        }
    }

    /// It with a mapped chimney.
    pub fn with_chimney(self, chimney: crate::chimneys::Mapped) -> Self {
        Self {
            chimney: Some(chimney),
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meshes::SurveyWalls;

    #[test]
    fn a_building_drawn_alone_is_as_its_chunk_has_it() {
        let at = |x: f64, z: f64| DVec2::new(1210. + x, 450. + z);
        let ring = [at(0., 0.), at(0., 9.), at(12., 9.), at(12., 0.)];
        let house = Solid::block_of(ring, 40., 9., 5);
        assert!(house.homely());
        assert_eq!((house.foot_m(), house.eaves_m()), (40., 9.));
        let origin = DVec2::new(1200., 400.);
        let (mut plain, mut facades, mut solid) = (HashMap::new(), Facades::default(), Vec::new());
        house.draw(origin, &mut plain, &mut facades, &mut solid);
        let alone = house.alone(origin).unwrap();
        assert_eq!(alone.obstacles, solid);
        assert_eq!(facades[&None].len(), 4);
        assert_eq!(alone.walls.count_vertices(), 16);

        // One with plain walls has them apart from the rest of its chunk's too.
        let plain = house.clone().without_windows();
        assert_eq!((house.plain_front(), plain.homely()), (None, false));
        assert_eq!(plain.plain_front(), Some([138, 134, 128]));
        let alone = plain.alone(origin).unwrap();
        assert_eq!(alone.obstacles, solid);
        assert_eq!(alone.walls.count_vertices(), 16);

        // Too broad, too high or too low for a home.
        let broad = [at(0., 0.), at(0., 40.), at(40., 40.), at(40., 0.)];
        assert!(!Solid::block_of(broad, 40., 9., 5).homely());
        assert!(!Solid::block_of(ring, 40., 60., 5).homely());
        assert!(!Solid::block_of(ring, 40., 2., 5).homely());
    }

    #[test]
    fn walls_are_hidden_and_shown_again() {
        let mut walls = SurveyWalls::default();
        for z in [0., 5., 9.] {
            let at = |x, y| Vec3::new(x, y, z);
            walls.push([at(0., 0.), at(0., 4.), at(6., 4.), at(6., 0.)], 0., 1, 1);
        }
        let whole = walls.finish().unwrap();
        let mut mesh = whole.clone();
        SurveyWalls::show(&mut mesh, 1..2, false);
        let of = |m: &Mesh| m.indices().unwrap().iter().collect::<Vec<_>>();
        assert_eq!(of(&mesh)[..6], of(&whole)[..6]);
        assert_eq!(of(&mesh)[6..12], [4; 6]);
        assert_eq!(of(&mesh)[12..], of(&whole)[12..]);
        SurveyWalls::show(&mut mesh, 1..2, true);
        assert_eq!(of(&mesh), of(&whole));
    }
}
