//! The great bison herds ([`timefly_core::fauna::great_herds`]), drawn from close by to the
//! horizon.
//!
//! - Within [`NEAR_M`] a band's animals are worked out on the drawn ground, clear of the
//!   settlements. The survey stands the full models of those in reach ([`super::populate`]), and
//!   the rest are simple shapes, a mesh to each square of [`PIECE_M`] metres.
//! - Farther off a band is one mesh of outlines, and beyond that of specks, out to [`FAR_M`].
//!
//! Each band's meshes are made as it comes into reach, the nearest first and a few a frame, and
//! dropped behind the fly.

use super::*;
use std::sync::{Arc, Weak};
use timefly_core::fauna::great_herds::{Band, bands, standing};
use timefly_core::fauna::paddocks::Penned;
use timefly_core::region::grid::RegionGrid;
use timefly_core::vegetation::lattice::TileRect;
use timefly_wildlife::great_herds::{COAT, Detail, Stamp, pieces};

/// How far off (m) a band's animals are put on their ground one by one, and how much farther they
/// are kept.
const NEAR_M: f64 = 900.0;
/// How far off (m) the herds show.
const FAR_M: f64 = 10_000.0;
/// How much farther than it needs a band is kept (m).
const KEPT_M: f64 = 250.0;
/// Bands put up a second at each distance, so that slow frames fall no further behind, and the
/// least and most in one frame. One takes about half a millisecond.
const BANDS_PER_S: f32 = 180.0;
const BANDS_PER_FRAME: [usize; 2] = [2, 40];
/// How far (m) the fly goes before the bands are sorted by their distance again.
const SORTED_M: f64 = 40.0;
/// Over which distances (m, from the middle of its mesh) each kind of mesh fades in and out. The
/// shapes are all there before the first of a square's full models goes, at 85 m; the outlines
/// before the shapes of the nearest square of their band go.
const SHAPES: [[f32; 2]; 2] = [[45.0, 65.0], [620.0, 700.0]];
const OUTLINES: [[f32; 2]; 2] = [[370.0, 420.0], [2_600.0, 2_900.0]];
const SPECKS: [[f32; 2]; 2] = [[2_600.0, 2_900.0], [9_000.0, 10_000.0]];

/// A band and what is drawn of it.
struct Shown {
    band: Band,
    /// Its outlines and specks, while it is in sight.
    far: Option<Vec<Entity>>,
    /// Its animals and their shapes, while it is near.
    near: Option<(Vec<Penned>, Vec<Entity>)>,
}

/// The great herds of the shown region.
#[derive(Resource, Default)]
pub(crate) struct GreatHerds {
    grid: Option<Weak<RegionGrid>>,
    /// The nearest first, as the fly was at `sorted_at`.
    bands: Vec<Shown>,
    sorted_at: Option<DVec2>,
}

impl GreatHerds {
    /// The animals inside the square `half` metres either side of `centre`: `None` while a band
    /// that reaches it is still to be put on its ground.
    pub(super) fn in_tile(&self, centre: DVec2, half: f64) -> Option<Vec<Penned>> {
        let mut out = Vec::new();
        for shown in &self.bands {
            let off = (shown.band.at - centre).abs().max_element();
            if off > half + shown.band.reach_m() {
                continue;
            }
            let (animals, _) = shown.near.as_ref()?;
            out.extend(
                (animals.iter().copied())
                    .filter(|a| (a.at.xz() - centre).abs().max_element() < half),
            );
        }
        Some(out)
    }

    /// Whether the resource holds the herds of `grid`.
    pub(super) fn of(&self, grid: &Arc<RegionGrid>) -> bool {
        (self.grid.as_ref()).is_some_and(|g| g.ptr_eq(&Arc::downgrade(grid)))
    }

    fn clear(&mut self, commands: &mut Commands) {
        for shown in self.bands.drain(..) {
            drop_all(commands, shown.far.unwrap_or_default());
            drop_all(commands, shown.near.map_or_else(Vec::new, |(_, e)| e));
        }
        self.grid = None;
        self.sorted_at = None;
    }
}

fn drop_all(commands: &mut Commands, entities: Vec<Entity>) {
    for e in entities {
        commands.entity(e).despawn();
    }
}

/// Where a herd's mesh stands (region-local m).
#[derive(Component)]
pub(super) struct Anchor(DVec3);

/// The simple animals and their paint.
#[derive(Resource)]
pub(super) struct Kit {
    shape: Stamp,
    outline: Stamp,
    speck: Stamp,
    paint: Handle<StandardMaterial>,
}

impl Kit {
    fn new(materials: &mut Assets<StandardMaterial>) -> Kit {
        let [r, g, b] = COAT;
        Kit {
            shape: Stamp::new(Detail::Shape),
            outline: Stamp::new(Detail::Outline),
            speck: Stamp::new(Detail::Speck),
            paint: materials.add(StandardMaterial {
                emissive: crate::scene::shade_floor_emissive(Color::srgb_u8(r, g, b)),
                alpha_mode: crate::scene::FADES,
                perceptual_roughness: 0.9,
                ..default()
            }),
        }
    }

    /// Puts up a mesh of `animals`, that shows over the distances `range`.
    fn put(
        &self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        (stamp, [from, to]): (&Stamp, [[f32; 2]; 2]),
        at: DVec3,
        animals: &[Penned],
    ) -> Option<Entity> {
        let mesh = stamp.herd(animals, at)?;
        let entity = commands.spawn((
            Anchor(at),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(self.paint.clone()),
            RenderLayers::layer(TERRAIN_LAYER),
            Transform::default(),
            VisibilityRange {
                start_margin: from[0]..from[1],
                end_margin: to[0]..to[1],
                use_aabb: false,
            },
            NotShadowCaster,
        ));
        Some(entity.id())
    }
}

/// Puts up the herds in reach and drops those left behind.
#[allow(clippy::too_many_arguments)]
pub(super) fn update(
    mut commands: Commands,
    time: Option<Res<Time<Real>>>,
    view: Option<Res<PlantView>>,
    settlements: Option<Res<crate::settlement::SettlementTiles>>,
    mut herds: ResMut<GreatHerds>,
    kit: Option<Res<Kit>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Some(view) = view else {
        herds.clear(&mut commands);
        return;
    };
    if !herds.of(&view.grid) {
        herds.clear(&mut commands);
        herds.bands = (bands(&view.grid).into_iter())
            .map(|band| Shown {
                band,
                far: None,
                near: None,
            })
            .collect();
        herds.grid = Some(Arc::downgrade(&view.grid));
    }
    if herds.bands.is_empty() {
        return;
    }
    let Some(kit) = kit else {
        commands.insert_resource(Kit::new(&mut materials));
        return;
    };
    let eye = view.camera_local_m.xz();
    if herds.sorted_at.is_none_or(|at| at.distance(eye) > SORTED_M) {
        herds.bands.sort_by(|a, b| {
            let away = |s: &Shown| s.band.at.distance_squared(eye);
            away(a).total_cmp(&away(b))
        });
        herds.sorted_at = Some(eye);
    }
    let frame_s = time.map_or(0.0, |t| t.delta_secs());
    let bands = (frame_s * BANDS_PER_S) as usize;
    let [mut near, mut far] = [bands.clamp(BANDS_PER_FRAME[0], BANDS_PER_FRAME[1]); 2];
    for shown in &mut herds.bands {
        let away = shown.band.at.distance(eye);
        if away > NEAR_M + KEPT_M
            && let Some((_, entities)) = shown.near.take()
        {
            drop_all(&mut commands, entities);
        }
        if away > FAR_M + KEPT_M {
            drop_all(&mut commands, shown.far.take().unwrap_or_default());
            continue;
        }
        if away < NEAR_M && shown.near.is_none() && near > 0 {
            // Wait for the settlements' tiles, as the survey does.
            let reach = shown.band.reach_m();
            let rect = TileRect {
                min_m: (shown.band.at - reach).to_array(),
                size_m: 2.0 * reach,
            };
            let field = match settlements.as_ref().map(|s| s.field_for(rect, &view.grid)) {
                None => Some(None),
                Some(field) => field,
            };
            if let Some(field) = field {
                near -= 1;
                let open = |p: DVec2| !field.as_ref().is_some_and(|f| f.cleared(p.x, p.y));
                let animals = standing(&view.grid, &view.settings, &shown.band, open);
                let entities = (pieces(&animals).iter())
                    .filter_map(|(at, held)| {
                        let of = (&kit.shape, SHAPES);
                        kit.put(&mut commands, &mut meshes, of, *at, held)
                    })
                    .collect();
                shown.near = Some((animals, entities));
            }
        }
        if away < FAR_M && shown.far.is_none() && far > 0 {
            far -= 1;
            let animals = standing(&view.grid, &view.settings, &shown.band, |_| true);
            let height = animals.first().map_or(0.0, |a| a.at.y);
            let at = DVec3::new(shown.band.at.x, height, shown.band.at.y);
            let entities = [(&kit.outline, OUTLINES), (&kit.speck, SPECKS)]
                .into_iter()
                .filter_map(|of| kit.put(&mut commands, &mut meshes, of, at, &animals));
            shown.far = Some(entities.collect());
        }
    }
}

/// Keeps the meshes in their places as the render origin moves.
pub(super) fn place(
    origin: Option<Res<RenderOrigin>>,
    mut meshes: Query<(&Anchor, &mut Transform)>,
) {
    let origin = origin.as_deref().copied().unwrap_or_default();
    for (anchor, mut transform) in &mut meshes {
        let at = origin.to_render(anchor.0);
        if transform.translation != at {
            transform.translation = at;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::geo::{geo_to_render, latlon_to_geo};
    use timefly_core::region::biome::BiomeClass;
    use timefly_core::region::grid::{ECOLOGY_CONTINENT, Field, RegionSpec};
    use timefly_core::terrain::LodSettings;
    use timefly_core::vegetation::continent::Continent;

    /// The grass of western Kansas in `year`, with the fly `at` (region-local m).
    fn plains(year: f64, at: DVec2) -> PlantView {
        let field = || {
            let grass = [BiomeClass::Steppe as u8, 0, 0, 0];
            let mut f = Field::dry(3, 30_000., vec![600.; 9], vec![grass; 9]);
            for e in f.ecology_mut().iter_mut() {
                e[ECOLOGY_CONTINENT] = Continent::Americas as u8;
            }
            f
        };
        let spec = RegionSpec {
            inner_res: 3,
            apron_res: 3,
            ..RegionSpec::new(
                geo_to_render(latlon_to_geo(38.4906, -99.2084)),
                YearsBp::of_date(year),
                1,
            )
        };
        PlantView {
            grid: Arc::new(RegionGrid {
                spec,
                inner: field(),
                apron: field(),
                boulders: Vec::new(),
            }),
            settings: LodSettings::region(),
            camera_local_m: DVec3::new(at.x, 630.0, at.y),
            heading: DVec2::X,
        }
    }

    fn app(view: PlantView) -> App {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<GreatHerds>()
            .insert_resource(view)
            .add_systems(Update, (update, place).chain());
        app
    }

    fn meshes(app: &mut App) -> usize {
        app.world_mut().query::<&Anchor>().iter(app.world()).count()
    }

    #[test]
    fn a_herd_goes_up_near_and_far_and_comes_down_again() {
        let mut app = app(plains(1857.0, DVec2::ZERO));
        for _ in 0..40 {
            app.update();
        }
        let herds = app.world().resource::<GreatHerds>();
        assert!(herds.bands.len() > 100);
        let near = herds.bands.iter().filter(|b| b.near.is_some()).count();
        let far = herds.bands.iter().filter(|b| b.far.is_some()).count();
        assert!(near > 5 && far > 60, "{near} {far}");
        // What stands in a tile is what was put on its ground there.
        let band = herds.bands.iter().find(|b| b.near.is_some()).unwrap();
        let animal = band.near.as_ref().unwrap().0[0];
        let tile = (animal.at.xz() / 64.0).floor() * 64.0 + 32.0;
        assert!(herds.in_tile(tile, 32.0).unwrap().contains(&animal));
        // A band still to be put up holds back the tiles it reaches.
        let wait = herds.bands.iter().find(|b| b.near.is_none()).unwrap();
        assert_eq!(herds.in_tile(wait.band.at, 32.0), None);
        assert!(meshes(&mut app) > 200);

        app.world_mut().resource_mut::<PlantView>().camera_local_m.x = 60_000.0;
        for _ in 0..3 {
            app.update();
        }
        let herds = app.world().resource::<GreatHerds>();
        assert!(herds.bands.iter().all(|b| b.near.is_none()));

        app.world_mut().remove_resource::<PlantView>();
        app.update();
        assert_eq!(meshes(&mut app), 0);
    }

    #[test]
    fn no_herd_goes_up_once_they_were_gone() {
        let mut app = app(plains(1900.0, DVec2::ZERO));
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(meshes(&mut app), 0);
        let herds = app.world().resource::<GreatHerds>();
        assert_eq!(herds.in_tile(DVec2::ZERO, 32.0), Some(Vec::new()));
    }

    #[test]
    fn no_animal_is_missing_between_one_kind_of_mesh_and_the_next() {
        // How far an animal is from the middle of its mesh, at most.
        let square =
            timefly_wildlife::great_herds::PIECE_M as f32 * std::f32::consts::FRAC_1_SQRT_2;
        // The full model of a bison is all there up to 85 m.
        assert!(SHAPES[0][1] + square <= 95.0);
        assert!(OUTLINES[1][0] >= SPECKS[0][0] && OUTLINES[1][1] <= SPECKS[0][1]);
        let widest = Band {
            at: DVec2::ZERO,
            count: 200,
            yaw: 0.0,
            seed: 0,
        };
        let reach = widest.reach_m() as f32;
        // A band's outlines are all there before the shapes of its farthest animal go.
        assert!(OUTLINES[0][1] <= SHAPES[1][0] - reach);
        assert!(f64::from(SHAPES[1][1] + reach) < NEAR_M);
    }
}
