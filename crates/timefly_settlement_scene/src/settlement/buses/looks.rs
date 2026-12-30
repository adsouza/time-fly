//! What the buses, cabs, ambulances and carts are drawn with, and the entities each is made of.
use std::collections::HashMap;

use bevy::camera::visibility::RenderLayers;
use bevy::math::DVec3;
use bevy::prelude::*;
use timefly_core::deep_time::CalendarYear;
use timefly_core::discoveries::Find;
use timefly_core::transport::buses::carts::Garb;
use timefly_core::transport::buses::drive::{Bus, Pose};
use timefly_core::transport::buses::kinds::Kind;
use timefly_geom::people::{Figure, Head};
use timefly_settlement::buses::beasts::{self, Wheels};
use timefly_settlement::buses::cars::spinner;
use timefly_settlement::buses::{
    DRIVERS, Paint, Parts, Seat, displays, driver, livery, model, passenger, routes, seats, solid,
    taken,
};

use crate::people::{daylit, spawn_person};
use crate::scatter::ScatterAnchor;
use crate::scene::TERRAIN_LAYER;
use crate::scene::obstacles::mobile::{Body, Bounds, TrackOrigin};
use crate::spotting::Spottable;

/// One bus's entities. It is placed about a point near where it came on, for precision.
pub(super) struct Drawn {
    pub root: Entity,
    pub body: Entity,
    pub lamps: Lamps,
    pub team: Option<DrawnTeam>,
    pub origin: DVec3,
}

/// A lidar, which turns on a car's roof about its own upright axis.
#[derive(Component)]
pub(in crate::settlement) struct Spins;

/// An ambulance's lamps, each with its turn, and whose turn it is: no one's off a call.
pub(super) struct Lamps {
    pub all: Vec<(Entity, bool)>,
    shining: Option<bool>,
}

/// The animals that draw a cart or horse bus, and its wheels.
pub(super) struct DrawnTeam {
    /// The rows of them, the one next to the cart first.
    pub rows: Vec<Row>,
    /// Which of their legs' poses shows.
    pub gait: usize,
    /// The front pair, if there is one, and the back pair.
    front: Option<Entity>,
    pub back: Entity,
}

/// A row of animals.
pub(super) struct Row {
    pub root: Entity,
    /// Their legs, one entity for each paint.
    legs: Vec<Entity>,
}

type Painted = Vec<(Handle<Mesh>, Paint)>;

/// What every bus of a kind is drawn with.
struct Look {
    parts: Painted,
    /// Its signs for each route.
    signs: Painted,
    team: Option<TeamLook>,
    /// What turns on its roof, and where that is.
    lidar: Option<(Painted, Vec3)>,
}

struct TeamLook {
    /// What turns with the front axle but for its wheels, and what each row and each further one
    /// is made of.
    rig: Painted,
    row: Painted,
    leading: Painted,
    legs: Vec<Painted>,
    /// Each pair, and where its axle is.
    front: Option<(Painted, Vec3)>,
    back: (Painted, Vec3),
}

/// How paint shines.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub(in crate::settlement) enum Finish {
    Gloss,
    Matt,
    Lit,
}

/// Someone who drives a cart or carriage: their body and their head.
type Driver = Option<(Handle<Mesh>, Head)>;

/// Where and when a passenger's ride runs, their seat on it and their number.
type Rider = (Kind, Garb, CalendarYear, usize, u32);

/// The seats of a kind, and the passengers on them.
#[derive(Default)]
struct Rides {
    seats: HashMap<Kind, Vec<Seat>>,
    people: HashMap<Rider, (Handle<Mesh>, Head)>,
}

impl Rides {
    /// Seats people on the bus of number `id`, whose body is `bus`.
    fn board(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        (bus, kind, id): (Entity, Kind, u32),
        (garb, year): (Garb, CalendarYear),
    ) {
        let seats = self.seats.entry(kind).or_insert_with(|| seats(kind));
        for n in taken(kind, seats, id) {
            let seat = &seats[n];
            // All who sit alike share their meshes.
            let alike = seats.iter().position(|s| s.sits_like(seat)).unwrap_or(n);
            let who = (id.wrapping_mul(7).wrapping_add(5 * n as u32)) % DRIVERS;
            let key = (kind, garb, year, alike, who);
            let (body, head) = self.people.entry(key).or_insert_with(|| {
                let Figure { body, head } = passenger((kind, seat), (garb, year), who);
                (meshes.add(body), head)
            });
            let place =
                Transform::from_translation(seat.at).with_rotation(Quat::from_rotation_y(seat.yaw));
            let on = commands
                .spawn((ChildOf(bus), place, Visibility::Inherited))
                .id();
            let layer = RenderLayers::layer(TERRAIN_LAYER);
            spawn_person(commands, on, (body.clone(), *head), daylit(), layer);
        }
    }
}

/// The kinds and drivers drawn so far, and their paints.
#[derive(Default)]
pub(super) struct Looks {
    kinds: HashMap<Kind, Look>,
    drivers: HashMap<(Kind, Garb, CalendarYear, u32), Driver>,
    rides: Rides,
    paints: HashMap<([u8; 3], Finish), Handle<StandardMaterial>>,
}

fn add(meshes: &mut Assets<Mesh>, parts: Parts) -> Painted {
    let parts = parts.into_iter();
    parts.map(|(paint, m)| (meshes.add(m), paint)).collect()
}

impl Look {
    fn new(kind: Kind, meshes: &mut Assets<Mesh>) -> Look {
        let signs = (0..routes(kind).len()).map(|r| displays(kind, r));
        Look {
            parts: add(meshes, model(kind)),
            signs: add(meshes, signs.collect()),
            team: beasts::team(kind).map(|team| TeamLook::new(team, meshes)),
            lidar: spinner(kind).map(|s| (add(meshes, s.parts), s.at)),
        }
    }
}

impl TeamLook {
    fn new(team: beasts::Team, meshes: &mut Assets<Mesh>) -> TeamLook {
        let mut pair = |w: Wheels| (add(meshes, w.parts), w.axle);
        TeamLook {
            front: team.front.map(&mut pair),
            back: pair(team.back),
            rig: add(meshes, team.rig),
            row: add(meshes, team.row),
            leading: add(meshes, team.leading),
            legs: team.legs.into_iter().map(|l| add(meshes, l)).collect(),
        }
    }
}

/// The colour and finish of `paint` on the bus `id` of `kind`, in the row `row` of its animals.
pub(in crate::settlement) fn finish(
    paint: Paint,
    kind: Kind,
    id: u32,
    row: usize,
) -> ([u8; 3], Finish) {
    let id = id as usize;
    let coat = |part: usize| {
        let beast = kind.team().map(|t| beasts::coat(t.beast, id / 2 + row));
        beast.map_or([0; 3], |coat| coat[part])
    };
    match paint {
        Paint::Fixed(colour) => (colour, Finish::Gloss),
        Paint::Lit(colour) | Paint::Flash(colour, _) => (colour, Finish::Lit),
        Paint::Livery => (livery(kind, id)[0], Finish::Gloss),
        Paint::Trim => (livery(kind, id)[1], Finish::Gloss),
        Paint::Coat => (coat(0), Finish::Matt),
        Paint::Mane => (coat(1), Finish::Matt),
    }
}

pub(in crate::settlement) fn material((colour, finish): ([u8; 3], Finish)) -> StandardMaterial {
    let plain = crate::landmarks::material(colour);
    match finish {
        Finish::Matt => plain,
        // Paint and glass shine a little.
        Finish::Gloss => StandardMaterial {
            perceptual_roughness: 0.45,
            ..plain
        },
        Finish::Lit => StandardMaterial {
            base_color: plain.base_color,
            unlit: true,
            ..default()
        },
    }
}

/// Where a bus's entity goes: its middle on the road, its nose along it.
pub(super) fn placed(pose: Pose, origin: DVec3) -> Transform {
    let ahead = pose.ahead.as_vec3();
    let yaw = (-ahead.z).atan2(ahead.x);
    let pitch = ahead.y.clamp(-1.0, 1.0).asin();
    Transform::from_translation((pose.at - origin).as_vec3())
        .with_rotation(Quat::from_rotation_y(yaw) * Quat::from_rotation_z(pitch))
}

impl Lamps {
    pub fn shine(&mut self, commands: &mut Commands, now: Option<bool>) {
        if self.shining == now {
            return;
        }
        self.shining = now;
        for (lamp, turn) in &self.all {
            let look = if now == Some(*turn) {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            commands.entity(*lamp).insert(look);
        }
    }
}

impl DrawnTeam {
    /// Puts the rows where the bus's motion says, and has the animals step and the wheels roll as
    /// far as it has come.
    fn step(&mut self, commands: &mut Commands, look: &TeamLook, bus: &Bus, origin: DVec3) {
        let poses = bus.team().into_iter().chain(bus.leaders());
        for (row, at) in self.rows.iter().zip(poses) {
            commands.entity(row.root).insert(placed(at, origin));
        }
        let gait = beasts::gait(bus.driven_m(), bus.speed());
        if gait != self.gait {
            self.gait = gait;
            for row in &self.rows {
                for (leg, (mesh, _)) in row.legs.iter().zip(&look.legs[gait]) {
                    commands.entity(*leg).insert(Mesh3d(mesh.clone()));
                }
            }
        }
        let front = self.front.zip(look.front.as_ref());
        for (wheels, (_, axle)) in front.into_iter().chain([(self.back, &look.back)]) {
            let turned = Quat::from_rotation_z(beasts::rolled(axle.y, bus.driven_m()));
            let at = Transform::from_translation(*axle).with_rotation(turned);
            commands.entity(wheels).insert(at);
        }
    }
}

impl Drawn {
    /// Has its animals and wheels go on.
    pub fn step(&mut self, commands: &mut Commands, looks: &Looks, bus: &Bus) {
        let look = looks.kinds.get(&bus.kind).and_then(|l| l.team.as_ref());
        if let Some((team, look)) = self.team.as_mut().zip(look) {
            team.step(commands, look, bus, self.origin);
        }
    }
}

/// What new buses are made with.
pub(super) struct Paintshop<'a> {
    pub looks: &'a mut Looks,
    pub meshes: &'a mut Assets<Mesh>,
    pub materials: &'a mut Assets<StandardMaterial>,
}

fn part(parent: Entity) -> impl Bundle {
    let place = (Transform::default(), Visibility::Inherited);
    (ChildOf(parent), place)
}

fn body(boxes: impl IntoIterator<Item = (Vec3, Vec3)>) -> Body {
    let boxes = boxes.into_iter();
    Body {
        parts: boxes
            .map(|(centre, half)| Bounds { centre, half })
            .collect(),
        occupant: None,
        previous: None,
    }
}

/// Puts painted meshes on the bus `id` of `kind`.
struct Brush<'a> {
    paints: &'a mut HashMap<([u8; 3], Finish), Handle<StandardMaterial>>,
    materials: &'a mut Assets<StandardMaterial>,
    kind: Kind,
    id: u32,
}

impl Brush<'_> {
    fn put(
        &mut self,
        commands: &mut Commands,
        parent: Entity,
        parts: &[(Handle<Mesh>, Paint)],
        row: usize,
    ) -> Vec<Entity> {
        let add = |(mesh, paint): &(Handle<Mesh>, Paint)| {
            let look = finish(*paint, self.kind, self.id, row);
            let material = self
                .paints
                .entry(look)
                .or_insert_with(|| self.materials.add(material(look)));
            let shape = (Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()));
            let layer = RenderLayers::layer(TERRAIN_LAYER);
            commands.spawn((part(parent), shape, layer)).id()
        };
        parts.iter().map(add).collect()
    }

    /// The animals and wheels of the bus whose own entity is `bus`, under `root`.
    fn team(
        &mut self,
        commands: &mut Commands,
        look: &TeamLook,
        [root, bus]: [Entity; 2],
        origin: DVec3,
    ) -> DrawnTeam {
        let gait = look.legs.len() - 1;
        let count = self.kind.team().map_or(1, |t| usize::from(t.rows));
        let mut row = |k: usize| {
            let track = TrackOrigin(origin.xz());
            let row = (part(root), track, body([beasts::solid(self.kind)]));
            let row = commands.spawn(row).id();
            let before = if k == 0 { &look.rig } else { &look.leading };
            self.put(commands, row, before, k);
            self.put(commands, row, &look.row, k);
            let legs = self.put(commands, row, &look.legs[gait], k);
            Row { root: row, legs }
        };
        let rows: Vec<Row> = (0..count).map(&mut row).collect();
        let mut pair = |under, parts: &Painted| {
            let wheels = commands.spawn(part(under)).id();
            self.put(commands, wheels, parts, 0);
            wheels
        };
        DrawnTeam {
            gait,
            // The front wheels turn with the animals.
            front: look.front.as_ref().map(|(w, _)| pair(rows[0].root, w)),
            back: pair(bus, &look.back.0),
            rows,
        }
    }
}

impl Paintshop<'_> {
    /// Makes the entities of a bus that came on at `at`, its driver in the `garb` of the `year`.
    pub fn spawn(
        &mut self,
        commands: &mut Commands,
        bus: &Bus,
        at: DVec3,
        (garb, year): (Garb, CalendarYear),
    ) -> Drawn {
        // At sea level, from which the solid boxes count their heights (`TrackOrigin`).
        let origin = at.with_y(0.);
        let (kind, id) = (bus.kind, bus.id);
        let Looks {
            kinds,
            drivers,
            rides,
            paints,
        } = &mut *self.looks;
        let look = kinds
            .entry(kind)
            .or_insert_with(|| Look::new(kind, self.meshes));
        let who = id % DRIVERS;
        let driver = drivers.entry((kind, garb, year, who)).or_insert_with(|| {
            let Figure { body, head } = driver(kind, garb, year, who)?;
            Some((self.meshes.add(body), head))
        });
        let mut brush = Brush {
            paints,
            materials: self.materials,
            kind,
            id,
        };
        let root = commands
            .spawn((
                ScatterAnchor { local_m: origin },
                Transform::default(),
                Visibility::Inherited,
            ))
            .id();
        let track = TrackOrigin(origin.xz());
        let size = kind.build().length_m as f32;
        let found = Spottable::new(Find::bus(kind), size);
        let bus = (part(root), track, body(solid(kind)), found);
        let bus = commands.spawn(bus).id();
        let parts = brush.put(commands, bus, &look.parts, 0);
        if let Some((body, head)) = driver {
            let layer = RenderLayers::layer(TERRAIN_LAYER);
            spawn_person(commands, bus, (body.clone(), *head), daylit(), layer);
        }
        rides.board(commands, self.meshes, (bus, kind, id), (garb, year));
        let mut lamps = Lamps {
            all: parts
                .into_iter()
                .zip(&look.parts)
                .filter_map(|(part, (_, paint))| match paint {
                    Paint::Flash(_, turn) => Some((part, *turn)),
                    _ => None,
                })
                .collect(),
            // So that they go out first.
            shining: Some(true),
        };
        lamps.shine(commands, None);
        // A cart says nothing.
        if let Some(route) = (id as usize).checked_rem(look.signs.len()) {
            brush.put(commands, bus, &look.signs[route..=route], 0);
        }
        if let Some((lidar, at)) = &look.lidar {
            let place = (Transform::from_translation(*at), Visibility::Inherited);
            let turning = commands.spawn((ChildOf(bus), place, Spins)).id();
            brush.put(commands, turning, lidar, 0);
        }
        let team = look.team.as_ref();
        let team = team.map(|look| brush.team(commands, look, [root, bus], origin));
        Drawn {
            root,
            body: bus,
            lamps,
            team,
            origin,
        }
    }
}
