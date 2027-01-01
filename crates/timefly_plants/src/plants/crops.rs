//! Short, instanced runs of crop rows. Each block uses the terrain's rotated
//! coordinates, so tile boundaries neither restart nor double up the rows.
use super::tiles::PlantAssets;
use super::{PlantSurface, PlantTiles};
use crate::landmarks::PaddySurface;
use crate::render_origin::RenderOriginSystems;
use crate::scatter::ScatterAnchor;
use crate::scene::TERRAIN_LAYER;
use crate::scene::{PlantTileSystems, PlantView};
use crate::settlement::farm_work::FarmWork;
use bevy::{
    camera::visibility::{RenderLayers, VisibilityRange},
    math::{DVec2, DVec3},
    mesh::MeshTag,
    prelude::*,
};
use timefly_core::{
    deep_time::YearsBp,
    geo::{geo_to_latlon, render_to_geo},
    landuse::crops::{
        Crop, SEED_CROP, TULIP_COLOURS, choose, choose_sown, surveyed_key, tulip_colour,
    },
    landuse::parcels::{parcel_at, planted_row, row_angle, unit_hash},
    settlement::{
        FieldPatch,
        farm_work::{Holding, Practice, Work, fields::strip_key, practice},
    },
    spatial::TileRect,
    terrain::{blended_water, drawn_ground_m, swash::swash_crest_m},
    vegetation::{
        kinds::SizeClass,
        place::{cropland, keeps_fields_off},
    },
};
use timefly_plant_models::crops::{LENGTH, row};

const SPACING: f32 = 0.8; // Five rows per four-metre band in fields_at.
const WIND: u32 = 0x65ac71;

/// A drawn run of crop rows and the crop it shows ([`choose`] decides it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Component)]
pub(super) struct CropRow(pub Crop);
use Crop::*;

/// The rows' meshes: each crop's young and grown, but for grown tulips, which come in every
/// colour.
#[derive(Resource)]
struct Models {
    crops: [[Handle<Mesh>; 2]; Crop::ALL.len()],
    tulips: [Handle<Mesh>; TULIP_COLOURS],
}

impl Models {
    fn of(&self, row: &Row) -> &Handle<Mesh> {
        match row.crop {
            Tulip if row.ripe => &self.tulips[row.colour],
            crop => &self.crops[crop as usize][usize::from(row.ripe)],
        }
    }
}
#[derive(Component)]
struct Checked;

pub(super) fn install(app: &mut App) {
    app.add_systems(Startup, setup).add_systems(
        PostUpdate,
        (attach, mow)
            .chain()
            .after(PlantTileSystems)
            .before(RenderOriginSystems),
    );
}
fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    commands.insert_resource(Models {
        crops: Crop::ALL.map(|crop| [false, true].map(|ripe| meshes.add(row(crop, ripe, 0)))),
        tulips: std::array::from_fn(|colour| meshes.add(row(Tulip, true, colour))),
    });
}

fn rows(rect: TileRect, mut visit: impl FnMut(DVec2, DVec2, f32, InField, bool)) {
    let min = DVec2::from_array(rect.min_m);
    let max = min + rect.size_m;
    let mut blocks = Vec::new();
    for p in [min, max, DVec2::new(min.x, max.y), DVec2::new(max.x, min.y)] {
        let block = parcel_at(p.as_vec2().to_array()).block;
        if blocks.contains(&block) {
            continue;
        }
        blocks.push(block);
        let angle = row_angle(block);
        let axis = Vec2::from_angle(angle).as_dvec2();
        runs(rect, DVec2::ZERO, axis, |at, _, across| {
            let xz = at.as_vec2().to_array();
            if let Some((key, ripe)) = planted_row(xz, block, LENGTH * 0.5) {
                visit(at, axis, angle, InField { key, across }, ripe);
            }
        });
    }
}

fn runs(rect: TileRect, origin: DVec2, axis: DVec2, mut visit: impl FnMut(DVec2, f64, f64)) {
    let min = DVec2::from_array(rect.min_m);
    let max = min + rect.size_m;
    let side = axis.perp();
    let mid = (min + max) * 0.5 - origin;
    let radius = rect.size_m * 0.5 * (axis.x.abs() + axis.y.abs());
    let indices = |v: f64, step: f64| {
        ((v - radius) / step).floor() as i32..=((v + radius) / step).ceil() as i32
    };
    for i in indices(mid.dot(axis), LENGTH.into()) {
        for j in indices(mid.dot(side), SPACING.into()) {
            let u = i as f64 * LENGTH as f64;
            let v = j as f64 * SPACING as f64;
            let at = origin + (axis * u + side * v);
            if !rect.contains(at.x, at.y) {
                continue;
            }
            visit(at, u, v);
        }
    }
}

// Match the strip coordinates and ripeness in terrain.wesl, including
// negative strip indices on the other side of the access lane.
fn farm_rows(
    rect: TileRect,
    farm: &FieldPatch,
    mut visit: impl FnMut(DVec2, DVec2, f32, InField, bool),
) {
    // A field track has no rows.
    if farm.strip_m <= 0. {
        return;
    }
    let area = farm.area;
    let origin = DVec2::from_array(area.centre);
    let angle = -area.yaw;
    let axis = DVec2::from_angle(angle);
    let mid = DVec2::from_array(rect.min_m) + rect.size_m * 0.5;
    if !area.contains(mid.x, mid.y, rect.size_m) {
        return;
    }
    runs(rect, origin, axis, |at, u, v| {
        if u.abs() + f64::from(LENGTH) * 0.5 >= area.half[0]
            || v.abs() >= area.half[1]
            || v.abs() < farm.lane_m * 0.5 + 0.5
        {
            return;
        }
        let strip = v / farm.strip_m;
        if (strip - strip.round()).abs() * farm.strip_m < 0.75 {
            return;
        }
        let key = strip_key(v, farm.strip_m, origin.x);
        let kind = unit_hash(key, 0x51a7e9);
        if kind >= 0.33 {
            let place = InField { key, across: v };
            visit(at, axis, angle as f32, place, kind >= 0.66);
        }
    });
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FieldSource {
    Regional,
    Surveyed,
    Settlement,
    Terrace,
}

/// The farms and what has been cut on them by now.
type Farming<'w> = (
    Option<Res<'w, crate::settlement::SettlementTiles>>,
    Option<Res<'w, crate::terrain::clearings::TerrainClearings>>,
    Option<Res<'w, FarmWork>>,
    Option<Res<'w, Time<Virtual>>>,
);

fn attach(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    tiles: Res<PlantTiles>,
    (checked, paddies): (Query<(), With<Checked>>, Query<&PaddySurface>),
    models: Option<Res<Models>>,
    art: Option<Res<PlantAssets>>,
    (settlements, clearings, work, time): Farming,
) {
    let (Some(v), Some(models), Some(art)) = (view, models, art) else {
        return;
    };
    let g = &v.grid;
    let age = g.spec.snapshot.0;
    if age > 11000.
        || !tiles
            .grid()
            .is_some_and(|grid| std::sync::Arc::ptr_eq(g, grid))
    {
        return;
    }
    let Some(rail) = tiles.rail_clearance.as_ref() else {
        return;
    };
    for tile in tiles
        .placed()
        .filter(|t| t.shown && t.key.class == SizeClass::Ground && !checked.contains(t.entity))
    {
        let rect = tile.key.rect();
        let centre = tile.key.centre();
        if centre.distance(v.camera_local_m.xz()) > 32. {
            continue;
        }
        // Restrict row checks to grounds within reach of a parcel crossing this tile.
        let reach = f64::from(timefly_core::landuse::parcels::MAX_PARCEL_DIAGONAL_M) + rect.size_m;
        let grounds: Vec<_> = clearings
            .iter()
            .flat_map(|c| c.rects.iter().take(c.wandering))
            .copied()
            .filter(|r| r.contains(centre.x, centre.y, reach))
            .collect();
        let ground = |p: DVec2| drawn_ground_m(g, &v.settings, p.x, p.y, 0);
        if (f64::from(ground(centre)) - v.camera_local_m.y).abs() > 32. {
            continue;
        }
        // Wait while a settlement tile that reaches this one is not placed.
        let field = match settlements.as_ref().map(|s| s.field_for(rect, g)) {
            None => None,
            Some(Some(field)) => field,
            Some(None) => continue,
        };
        commands.entity(tile.entity).insert(Checked);
        let terrace = paddies
            .iter()
            .find(|s| s.near(centre, rect.size_m as f32 * 0.5));
        let tile_crops = TileCrops {
            view: &v,
            rect,
            centre,
            age: YearsBp(age),
            grounds: &grounds,
            field: field.as_deref(),
            terrace,
            settlements: settlements.as_deref(),
            rail,
            work: work.as_deref(),
            now: time.as_ref().map_or(0., |t| t.elapsed_secs_f64()),
        };
        for row in plan_rows(&tile_crops) {
            commands.spawn((
                ChildOf(tile.entity),
                CropRow(row.crop),
                ScatterAnchor { local_m: row.at },
                Mesh3d(models.of(&row).clone()),
                MeshMaterial3d(
                    art.material(SizeClass::Ground, PlantSurface::Foliage)
                        .clone(),
                ),
                MeshTag::new(WIND),
                // Ground scale, like the scatter: thousands of rows near the fly.
                bevy::light::NotShadowCaster,
                Transform::from_rotation(row.rotation).with_scale(Vec3::new(row.stretch, 1., 1.)),
                RenderLayers::layer(TERRAIN_LAYER),
                VisibilityRange {
                    start_margin: 0.0..0.0,
                    end_margin: 12.0..18.0,
                    use_aabb: false,
                },
            ));
        }
    }
}

/// How often (s) the rows a combine has cut are taken away, and how near (m) to its field the
/// fly has to be.
const MOW_EVERY_S: f32 = 0.25;
const MOW_WITHIN_M: f64 = 30.0;

/// Takes away the rows that a combine has cut since they were planted.
fn mow(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    work: Option<Res<FarmWork>>,
    time: Option<Res<Time<Virtual>>>,
    mut wait: Local<f32>,
    rows: Query<(Entity, &ScatterAnchor), With<CropRow>>,
) {
    let (Some(view), Some(work), Some(time)) = (view, work, time) else {
        return;
    };
    *wait -= time.delta_secs();
    if *wait > 0. || !work.harvesting_near(view.camera_local_m.xz(), MOW_WITHIN_M) {
        return;
    }
    *wait = MOW_EVERY_S;
    let now = time.elapsed_secs_f64();
    for (row, anchor) in &rows {
        if work.harvested(anchor.local_m.xz(), now) {
            commands.entity(row).try_despawn();
        }
    }
}

/// The slope a row takes with its ends on the ground at `a` and `b` and its middle at `y`
/// (m), or `None` where the ground is too steep (over 0.23) or too uneven along it (the middle
/// more than 4.5 cm off the ends' line) for a straight row to lie on.
fn row_slope(a: f32, y: f32, b: f32) -> Option<f32> {
    let slope = (b - a) / LENGTH;
    (slope.abs() <= 0.23 && ((a + b) * 0.5 - y).abs() <= 0.045).then_some(slope)
}

/// The way a row of `crop` along `axis` (its heading `angle`) is laid: either end first, but
/// sunflowers so that their open heads, which look out across the row, look east as grown ones do.
fn heading_of(crop: Crop, axis: DVec2, angle: f32) -> (DVec2, f32) {
    // The heads look along the row's own -z, which is this way over the ground.
    let heads = -axis.perp();
    if crop == Sunflower && heads.x < 0. {
        (-axis, angle + std::f32::consts::PI)
    } else {
        (axis, angle)
    }
}

/// What a ground tile's crop rows are planted from.
struct TileCrops<'a> {
    view: &'a PlantView,
    rect: TileRect,
    centre: DVec2,
    age: YearsBp,
    /// Landmark grounds near the tile, which regional parcels keep off.
    grounds: &'a [timefly_core::settlement::OrientedRect],
    /// The settlement field over the tile, if any.
    field: Option<&'a timefly_core::settlement::SettlementField>,
    /// A rice terrace over the tile, if any.
    terrace: Option<&'a PaddySurface>,
    settlements: Option<&'a crate::settlement::SettlementTiles>,
    rail: &'a crate::railways::RailClearance,
    /// The machines on the fields, and the time (s) that says how far they have got.
    work: Option<&'a FarmWork>,
    now: f64,
}

/// Where a row lies in its field: its crop's key, and how far (m) it is across the rows from
/// where they are counted, which tells its band of tulips.
#[derive(Clone, Copy)]
struct InField {
    key: [i32; 2],
    across: f64,
}

/// One crop row: its crop, ripeness, anchor on the ground, tilt and heading, and its stretch
/// along a slope.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Row {
    crop: Crop,
    ripe: bool,
    /// Of tulips: which ([`tulip_colour`]).
    colour: usize,
    at: DVec3,
    rotation: Quat,
    stretch: f32,
}

/// The rows a ground tile grows: the regional parcels, the surveyed fields, a rice terrace's
/// continuous rows and the settlement's farms, each on dry, level enough cropland clear of
/// water, clearings, mapped blocks and rail.
fn plan_rows(t: &TileCrops) -> Vec<Row> {
    let planter = Planter::new(t);
    let mut out = Vec::new();
    rows(t.rect, |p, a, y, k, r| {
        planter.plant(&mut out, p, (a, y), k, r, FieldSource::Regional)
    });
    planter.plant_surveyed(&mut out);
    planter.plant_terrace(&mut out);
    planter.plant_farms(&mut out);
    out
}

/// What [`plan_rows`] reads while it plants a tile.
struct Planter<'a> {
    t: &'a TileCrops<'a>,
    survey: &'a timefly_core::region::land_cover::Survey,
    mapped_crops: Vec<timefly_core::region::land_cover::CropField>,
    lat: f64,
    lon: f64,
    /// How the fields here are worked.
    practice: Option<Practice>,
}

impl<'a> Planter<'a> {
    fn new(t: &'a TileCrops<'a>) -> Planter<'a> {
        let g = &t.view.grid;
        let (lat, lon) = geo_to_latlon(render_to_geo(
            g.spec.frame().local_to_dir(t.centre.x, t.centre.y),
        ));
        let survey = g.surveyed_land();
        let tile_min = DVec2::from_array(t.rect.min_m);
        let mapped_crops =
            survey.crop_fields(tile_min.as_vec2(), (tile_min + t.rect.size_m).as_vec2());
        Planter {
            t,
            survey,
            mapped_crops,
            lat,
            lon,
            practice: practice(t.age, lat, lon),
        }
    }

    /// Plants a row at `p` along `axis` (its heading `angle`), where its crop grows and its
    /// ends and middle find ground that takes it.
    fn plant(
        &self,
        out: &mut Vec<Row>,
        p: DVec2,
        (axis, angle): (DVec2, f32),
        InField { key, across }: InField,
        ripe: bool,
        source: FieldSource,
    ) {
        if source == FieldSource::Regional && self.meets_landmark(p) {
            return;
        }
        let choose = match source {
            FieldSource::Regional => choose,
            _ => choose_sown,
        };
        let roll = unit_hash(key, SEED_CROP);
        // An orchard's trees come with the woods' (`landuse::orchards`).
        let Some(crop) =
            choose(self.t.age, self.lat, self.lon, roll).filter(|&crop| crop != Orchard)
        else {
            return;
        };
        if ripe && self.cut(p, key, crop, source) {
            return;
        }
        // Every second row, as `terrain.wesl` paints them.
        if crop == Lavender && (across / f64::from(SPACING)).round() as i64 % 2 != 0 {
            return;
        }
        let colour = tulip_colour(across, key);
        let (axis, angle) = heading_of(crop, axis, angle);
        let r = axis * (LENGTH as f64 * 0.5);
        let Some(y) = self.foot(p, source) else {
            return;
        };
        let (Some(a), Some(b)) = (self.foot(p - r, source), self.foot(p + r, source)) else {
            return;
        };
        let Some(slope) = row_slope(a, y, b) else {
            return;
        };
        let rotation = Quat::from_rotation_y(-angle) * Quat::from_rotation_z(slope.atan());
        out.push(Row {
            crop,
            ripe,
            colour,
            at: DVec3::new(p.x, f64::from(y) - 0.035, p.y),
            rotation,
            stretch: slope.hypot(1.),
        });
    }

    /// Whether the ripe crop at `p` has been cut: its whole field, or as far as a combine at work
    /// has got.
    fn cut(&self, p: DVec2, key: [i32; 2], crop: Crop, source: FieldSource) -> bool {
        is_cut(self.practice, key, crop, source, || {
            self.t.work.is_some_and(|w| w.harvested(p, self.t.now))
        })
    }

    /// Whether a regional parcel at `p` off the surveyed land meets a landmark's ground.
    fn meets_landmark(&self, p: DVec2) -> bool {
        let grounds = self.t.grounds;
        !grounds.is_empty()
            && self.survey.at(p.x, p.y).is_none()
            && crate::terrain::clearings::parcel_meets_landmark(p.as_vec2().to_array(), grounds)
    }

    /// The ground height a row's point stands on, or `None` where the source can't plant.
    fn foot(&self, q: DVec2, source: FieldSource) -> Option<f32> {
        if self.surveyed_elsewhere(q, source) {
            return None;
        }
        let rice_y = self.t.terrace.and_then(|s| s.height(q));
        if source == FieldSource::Terrace {
            return rice_y;
        }
        self.dry_cropland(q, source, rice_y.is_some())
    }

    /// Surveyed land another source owns: mapped crop fields for regional parcels, any
    /// surveyed land for settlement farms.
    fn surveyed_elsewhere(&self, q: DVec2, source: FieldSource) -> bool {
        match source {
            FieldSource::Regional => {
                !self.mapped_crops.is_empty() && self.survey.crop_field_at(q.x, q.y).is_some()
            }
            FieldSource::Settlement => self.survey.at(q.x, q.y).is_some(),
            _ => false,
        }
    }

    /// The height of dry cropland the source may plant at `q` (off rice, mapped blocks,
    /// clearings, water and rail).
    fn dry_cropland(&self, q: DVec2, source: FieldSource, rice: bool) -> Option<f32> {
        let (x, z) = (q.x, q.y);
        if rice
            || self.in_mapped_block(q, source)
            || self.field_keeps_off(x, z)
            || self.not_cropland_for(x, z, source)
        {
            return None;
        }
        let t = self.t;
        let y = drawn_ground_m(&t.view.grid, &t.view.settings, x, z, 0);
        (!self.wet_or_railed(x, y, z)).then_some(y)
    }

    fn in_mapped_block(&self, q: DVec2, source: FieldSource) -> bool {
        source != FieldSource::Surveyed
            && self
                .t
                .settlements
                .is_some_and(|s| s.mapped_block_excludes_farming(&self.t.view.grid, q))
    }

    /// A settlement clearing or reserved ground.
    fn field_keeps_off(&self, x: f64, z: f64) -> bool {
        self.t
            .field
            .is_some_and(|f| f.cleared(x, z) || f.reserved(x, z))
    }

    /// Ground the source doesn't farm: regional parcels keep off a settlement's cultivated
    /// land and non-cropland, surveyed fields off non-cropland, a settlement's farms off a
    /// river's bank and the headland past it.
    fn not_cropland_for(&self, x: f64, z: f64, source: FieldSource) -> bool {
        let g = &self.t.view.grid;
        match source {
            FieldSource::Regional => {
                self.t.field.is_some_and(|f| f.cultivated(x, z)) || !cropland(g, x, z)
            }
            FieldSource::Surveyed => !cropland(g, x, z),
            // A village's own field stops short of a river's bank as the paint's does.
            FieldSource::Settlement => keeps_fields_off(&blended_water(g, x, z)),
            FieldSource::Terrace => false,
        }
    }

    /// Under water, in the swash, or too near rail.
    fn wet_or_railed(&self, x: f64, y: f32, z: f64) -> bool {
        let g = &self.t.view.grid;
        let w = blended_water(g, x, z);
        w.ribbon_m >= 0. && (w.level_m >= y || swash_crest_m(g, x, z) > 0.)
            || !self.t.rail.allows(DVec3::new(x, y.into(), z), 2.2)
    }

    /// The planted surveyed crop fields' rows, along each field's axis.
    fn plant_surveyed(&self, out: &mut Vec<Row>) {
        for &field in self.mapped_crops.iter().filter(|f| f.planted()) {
            let angle = f32::from(field.axis_deg).to_radians();
            let axis = Vec2::from_angle(angle).as_dvec2();
            let key = surveyed_key(field.tint);
            runs(self.t.rect, DVec2::ZERO, axis, |p, _, across| {
                let side = axis.perp() * f64::from(SPACING) * 0.5;
                let half = axis * f64::from(LENGTH) * 0.5;
                if self.survey.fits_crop_row(field, p, half, side) {
                    self.plant(
                        out,
                        p,
                        (axis, angle),
                        InField { key, across },
                        field.ripe(),
                        FieldSource::Surveyed,
                    );
                }
            });
        }
    }

    /// A rice terrace's continuous rows: they share an origin across streamed tiles and stop
    /// at each bund.
    fn plant_terrace(&self, out: &mut Vec<Row>) {
        let Some(s) = self.t.terrace else {
            return;
        };
        let axis = s.axis;
        runs(self.t.rect, s.origin, axis, |p, u, v| {
            let key = [(u / 24.).floor() as i32, (v / 12.).floor() as i32];
            let ripe = unit_hash(key, WIND) > 0.55;
            let angle = axis.y.atan2(axis.x) as f32;
            let place = InField { key, across: v };
            self.plant(out, p, (axis, angle), place, ripe, FieldSource::Terrace);
        });
    }

    /// The settlement's farms' rows.
    fn plant_farms(&self, out: &mut Vec<Row>) {
        let Some(f) = self.t.field else {
            return;
        };
        for farm in f.farms() {
            farm_rows(self.t.rect, farm, |p, a, y, k, r| {
                self.plant(out, p, (a, y), k, r, FieldSource::Settlement)
            });
        }
    }
}

fn is_cut(
    practice: Option<Practice>,
    key: [i32; 2],
    crop: Crop,
    source: FieldSource,
    harvested: impl FnOnce() -> bool,
) -> bool {
    let holding = match source {
        FieldSource::Regional => Holding::Parcel,
        FieldSource::Settlement => Holding::Farm,
        FieldSource::Surveyed | FieldSource::Terrace => return false,
    };
    let work = practice.map(|p| p.on_crop(key, crop, holding));
    match work {
        Some(Work::Cut(_)) => true,
        Some(Work::Harvest(..)) => harvested(),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_plant_models::crops::tulip_petals;

    #[test]
    fn rows_lie_only_on_even_ground_of_moderate_slope() {
        assert_eq!(row_slope(10., 10., 10.), Some(0.));
        let rise = 0.2 * LENGTH;
        assert!(
            row_slope(10., 10. + rise / 2., 10. + rise).is_some_and(|s| (s - 0.2).abs() < 1e-5)
        );
        // Too steep, or a bump or dip along the row.
        assert_eq!(
            row_slope(10., 10. + 0.15 * LENGTH, 10. + 0.3 * LENGTH),
            None
        );
        assert_eq!(row_slope(10., 10.05, 10.), None);
        assert_eq!(row_slope(10., 9.95, 10.), None);
    }
    #[test]
    fn farm_rows_follow_the_lane_and_skip_bare_strips() {
        let farm = FieldPatch {
            area: timefly_core::settlement::OrientedRect {
                centre: [-12., 3.],
                half: [80., 65.],
                yaw: 0.72,
            },
            strip_m: 13.,
            lane_m: 3.,
        };
        let mut count = 0;
        farm_rows(
            TileRect {
                min_m: [-128.; 2],
                size_m: 256.,
            },
            &farm,
            |at, axis, _, InField { key, across }, ripe| {
                let [u, v] = farm.area.to_local(at.x, at.y);
                assert!(u.abs() + f64::from(LENGTH) / 2. < 80. && v.abs() < 65. && v.abs() > 1.5);
                assert!(axis.dot(DVec2::from_angle(-farm.area.yaw)) > 0.999);
                assert_eq!(key, [(v / 13.).floor() as i32, -2]);
                assert!((across - v).abs() < 1e-6);
                let kind = unit_hash(key, 0x51a7e9);
                assert!(kind >= 0.33);
                assert_eq!(ripe, kind >= 0.66);
                count += 1;
            },
        );
        assert!(count > 500);
    }

    #[test]
    fn rows_join_across_tiles_even_at_block_boundaries() {
        let collect = |offset: f64, size: f64| {
            let mut points = Vec::new();
            for i in 0..(96. / size) as i32 {
                for j in 0..(96. / size) as i32 {
                    rows(
                        TileRect {
                            min_m: [offset + i as f64 * size, offset + j as f64 * size],
                            size_m: size,
                        },
                        |at, _, angle, _, _| {
                            assert_eq!(angle, row_angle(parcel_at(at.as_vec2().to_array()).block));
                            points.push((at.x.to_bits(), at.y.to_bits()));
                        },
                    );
                }
            }
            points.sort_unstable();
            points
        };
        let mut total = 0;
        for offset in [-48., 650., -740.] {
            let small = collect(offset, 16.);
            assert_eq!(small, collect(offset, 96.));
            total += small.len();
        }
        assert!(total > 500);
    }

    #[test]
    fn sunflowers_look_east() {
        for k in 0..16 {
            let angle = k as f32 * 0.4 + 0.1;
            let axis = Vec2::from_angle(angle).as_dvec2();
            let (laid, turn) = heading_of(Sunflower, axis, angle);
            assert!(laid.abs_diff_eq(axis, 1e-9) || laid.abs_diff_eq(-axis, 1e-9));
            let heads = Quat::from_rotation_y(-turn) * Vec3::NEG_Z;
            assert!(heads.x > 0., "{angle}: {heads}");
            assert_eq!(heading_of(Wheat, axis, angle), (axis, angle));
        }
        // An open field has yellow petals round brown discs, all on the eastern side.
        let mesh = row(Sunflower, true, 0);
        let Some(bevy::mesh::VertexAttributeValues::Float32x2(uv)) =
            mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!()
        };
        let yellow = uv.iter().filter(|c| c[0] > 0.9 && c[1] > 0.3).count();
        let brown = uv.iter().filter(|c| c[0] < 0.15 && c[1] < 0.05).count();
        assert!(yellow > 100 && brown > 100, "{yellow} {brown}");
    }

    #[test]
    fn a_tulip_field_has_a_band_of_each_colour() {
        // The painted bands and the flowers are of one hue: the same channel is the strongest,
        // and the paint is the darker.
        let shader = include_str!("../../../timefly/assets/shaders/terrain.wesl");
        let painted = shader
            .split_once("const TULIPS = array<vec3<f32>, 6>(")
            .unwrap()
            .1;
        let painted = painted.split_once(");").unwrap().0;
        let painted: Vec<Vec3> = painted
            .split("vec3<f32>(")
            .skip(1)
            .map(|c| {
                let c = c.split_once(')').unwrap().0;
                let [r, g, b] = [0, 1, 2].map(|i| c.split(", ").nth(i).unwrap().parse().unwrap());
                Vec3::new(r, g, b)
            })
            .collect();
        assert_eq!(painted.len(), TULIP_COLOURS);
        for (colour, paint) in painted.iter().enumerate() {
            let petals = tulip_petals(colour);
            assert!(
                petals.cmpge(*paint - 0.05).all(),
                "{colour}: {petals} {paint}"
            );
            let hue = |c: Vec3| c / c.max_element();
            assert!(
                hue(petals).distance(hue(*paint)) < 0.25,
                "{colour}: {petals} {paint}"
            );
        }
        let mean = painted.iter().sum::<Vec3>() / painted.len() as f32;
        let line = format!(
            "const TULIPS_MEAN: vec3<f32> = vec3<f32>({:.3}, {:.3}, {:.2});",
            mean.x, mean.y, mean.z
        );
        assert!(shader.contains(&line), "{line}");
    }

    #[test]
    fn shared_breeze_keeps_roots_fixed_and_ripe_corn_has_golden_cobs() {
        use bevy::mesh::VertexAttributeValues::Float32x4;
        for crop in Crop::ALL {
            let mut heights = Vec::new();
            for ripe in [false, true] {
                let mesh = row(crop, ripe, 0);
                let pos = mesh
                    .attribute(Mesh::ATTRIBUTE_POSITION)
                    .unwrap()
                    .as_float3()
                    .unwrap();
                let Some(Float32x4(colours)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR) else {
                    panic!()
                };
                let mut roots = 0;
                for (p, c) in pos.iter().zip(colours) {
                    if p[1] == 0. {
                        assert_eq!(c[1], 0.);
                        roots += 1;
                    } else {
                        assert!(c[1] > 0.);
                    }
                }
                assert!(roots > 0);
                heights.push(pos.iter().map(|p| p[1]).fold(0., f32::max));
                if crop == Corn {
                    let Some(bevy::mesh::VertexAttributeValues::Float32x2(uv)) =
                        mesh.attribute(Mesh::ATTRIBUTE_UV_0)
                    else {
                        panic!()
                    };
                    assert_eq!(
                        pos.iter()
                            .zip(uv)
                            .any(|(p, c)| (0.8..1.5).contains(&p[1]) && c[0] > 0.95),
                        ripe
                    );
                }
            }
            assert!(heights[1] > heights[0]);
        }
    }

    #[test]
    fn is_cut_follows_source_practice_and_harvest() {
        use timefly_core::settlement::farm_work::practice;
        assert!(!is_cut(None, [0, 0], Corn, FieldSource::Regional, || true));
        let p = practice(YearsBp(0.0), 42.0, -93.5).expect("Iowa modern practice");
        assert!(!is_cut(
            Some(p),
            [0, 0],
            Corn,
            FieldSource::Surveyed,
            || true
        ));
        assert!(!is_cut(Some(p), [0, 0], Corn, FieldSource::Terrace, || {
            true
        }));
        let mut saw_cut = false;
        let mut saw_harvest = false;
        let mut saw_none = false;
        for x in 0..200 {
            let key = [x, 0];
            match p.on_crop(key, Corn, Holding::Parcel) {
                Work::Cut(_) if !saw_cut => {
                    assert!(is_cut(Some(p), key, Corn, FieldSource::Regional, || false));
                    saw_cut = true;
                }
                Work::Harvest(..) if !saw_harvest => {
                    assert!(!is_cut(Some(p), key, Corn, FieldSource::Regional, || false));
                    assert!(is_cut(Some(p), key, Corn, FieldSource::Regional, || true));
                    saw_harvest = true;
                }
                Work::None if !saw_none => {
                    assert!(!is_cut(Some(p), key, Corn, FieldSource::Regional, || true));
                    saw_none = true;
                }
                _ => {}
            }
            if p.on_crop(key, Corn, Holding::Farm) == Work::None {
                assert!(!is_cut(Some(p), key, Corn, FieldSource::Settlement, || {
                    true
                }));
            }
            if saw_cut && saw_harvest && saw_none {
                break;
            }
        }
        assert!(saw_none, "expected at least one Work::None key");
    }
}
