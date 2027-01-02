//! Animated bench boarding, stanchion pole holding, and train alighting for platform commuters.
//!
//! When a train stops and opens its doors, up to two commuters may alight from unvisited cars to
//! refill empty bench slots, while up to three seated bench commuters stand up (yielding if a
//! passenger is alighting through the same doorway), walk into the car, reparent onto its `riders`
//! entity, and grab a vertical stanchion pole.

use std::collections::VecDeque;

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::light::NotShadowCaster;
use bevy::math::DVec3;
use bevy::prelude::*;
use timefly_core::transport::subway::City;
use timefly_people::figure::BONES;
use timefly_people::motion::{self, Posed, Stance, Steps};
use timefly_people::{Head, roll};
use timefly_railways::subway::trains::PoleSpot;
use timefly_railways::subway::{
    BenchSlot, CommuterRig, Era, PlatformPeople, alighting_rig, bench_front, pole_hold_pose,
    sit_stand_pose, turn_of, walk_pose,
};

use super::trains::{CarPlace, OpenCar, OpenTrain};
use crate::people::{daylit, head_on, lamplit};
use crate::scene::{TERRAIN_LAYER, TUNNEL_LAYER};

const DOOR_OUT_M: f32 = 0.68;
const STAND_S: f32 = 0.70;
const SIT_S: f32 = 0.70;
const YIELD_S: f32 = 1.25;
const RELEASE_S: f32 = 0.35;
const GRIP_S: f32 = 0.45;
const WALK_MPS: f32 = 1.25;
const CAR_WALK_MPS: f32 = 1.15;
const MAX_ALIGHT: usize = 2;
const MAX_BOARD: usize = 3;
const MAX_STOOD_START_S: f64 = 6.5;
const CUTOFF_STOOD_S: f32 = 10.8;
const MAX_ALIGHT_DIST_M: f32 = 6.2;
const MAX_BOARD_DIST_M: f32 = 6.0;
const HANDLED_CAP: usize = 16;

type ClearWalk<'a> = &'a dyn Fn(Vec2, Vec2, f32, &[Vec2]) -> bool;

/// Marker on articulated commuter limb/trunk/neck/shoe entities for conflict-free Transform queries.
#[derive(Component)]
pub(super) struct CommuterPart;

/// Attached to a commuter who has boarded a car until their hand finishes gripping the pole.
#[derive(Component)]
pub(super) struct BoardedRider {
    build: motion::Build,
    spot: PoleSpot,
    parts: RigEntities,
    grip_t: f32,
}

/// Blends newly boarded riders onto their stanchion pole grip, then drops the component.
pub(super) fn step_boarded(
    commands: &mut Commands,
    dt: f32,
    riders: &mut Query<(Entity, &mut BoardedRider)>,
    places: &mut Query<&mut Transform, With<CommuterPart>>,
) {
    if dt <= 0.0 {
        return;
    }
    for (entity, mut rider) in riders.iter_mut() {
        rider.grip_t = (rider.grip_t + dt / GRIP_S).min(1.0);
        let posed = pole_hold_pose(
            &rider.build,
            rider.spot.stand,
            rider.spot.face,
            rider.spot.pole,
            rider.grip_t,
        );
        rider.parts.apply_pose(&posed, places);
        if rider.grip_t >= 1.0 {
            commands.entity(entity).try_remove::<BoardedRider>();
        }
    }
}

#[derive(Clone, Copy)]
enum Part {
    Trunk,
    Neck(Vec3),
    Arm(usize, usize),
    Leg(usize, usize),
    Shoe(usize),
}

impl Part {
    fn place(self, p: &Posed) -> Transform {
        let limb = |(at, long): (Isometry3d, f32)| {
            Transform::from_isometry(at).with_scale(Vec3::new(long, 1.0, 1.0))
        };
        match self {
            Part::Trunk => Transform::from_isometry(p.trunk),
            Part::Neck(at) => Transform::from_translation(at).with_rotation(p.neck),
            Part::Arm(side, half) => limb(p.arms[side][half]),
            Part::Leg(side, half) => limb(p.legs[side][half]),
            Part::Shoe(side) => Transform::from_isometry(p.shoes[side]),
        }
    }
}

struct RigEntities {
    root: Entity,
    parts: Vec<(Entity, Part)>,
    visual: Vec<Entity>,
    phone: Option<Entity>,
}

struct RigSpawn {
    parent: Entity,
    floor_y: f32,
    in_car: bool,
    outdoors: bool,
    waiters_range: f32,
}

impl RigEntities {
    fn spawn(
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        rig: CommuterRig,
        posed: &Posed,
        ctx: RigSpawn,
    ) -> (Self, motion::Build) {
        let root = commands
            .spawn((
                Transform::from_xyz(0.0, ctx.floor_y, 0.0),
                Visibility::Inherited,
                ChildOf(ctx.parent),
            ))
            .id();
        let mut parts = Vec::with_capacity(12);
        let mut visual = Vec::with_capacity(13);
        let layers = if ctx.in_car {
            RenderLayers::from_layers(&[TERRAIN_LAYER, TUNNEL_LAYER])
        } else {
            RenderLayers::layer(TERRAIN_LAYER)
        };
        let use_day = !ctx.in_car && ctx.outdoors;
        let paint = || if use_day { daylit() } else { lamplit() };

        let mut add_part = |parent: Entity, part: Part, mesh: Option<Handle<Mesh>>| -> Entity {
            let mut e = commands.spawn((
                part.place(posed),
                Visibility::Inherited,
                CommuterPart,
                ChildOf(parent),
            ));
            if let Some(m) = mesh {
                e.insert((Mesh3d(m), paint(), layers.clone(), NotShadowCaster));
                if use_day {
                    e.insert(VisibilityRange::abrupt(0.0, ctx.waiters_range));
                }
                visual.push(e.id());
            }
            parts.push((e.id(), part));
            e.id()
        };

        let trunk_mesh = meshes.add(rig.trunk);
        let arm_meshes = rig.arms.map(|m| meshes.add(m));
        let leg_meshes = rig.legs.map(|m| meshes.add(m));
        let shoe_mesh = meshes.add(rig.shoe);
        let trunk = add_part(root, Part::Trunk, Some(trunk_mesh));
        // `rig.head.neck` is zero; place the neck pivot at `rig.build.neck` in trunk space.
        let neck = add_part(trunk, Part::Neck(rig.build.neck), None);
        for side in [0, 1] {
            for half in 0..BONES.len() {
                add_part(root, Part::Arm(side, half), Some(arm_meshes[half].clone()));
                add_part(root, Part::Leg(side, half), Some(leg_meshes[half].clone()));
            }
            add_part(root, Part::Shoe(side), Some(shoe_mesh.clone()));
        }
        let head = Head {
            neck: Vec3::ZERO,
            ..rig.head
        };
        let mut head_e = commands.spawn((
            head_on(neck, head),
            paint(),
            layers.clone(),
            NotShadowCaster,
        ));
        if use_day {
            head_e.insert(VisibilityRange::abrupt(0.0, ctx.waiters_range));
        }
        visual.push(head_e.id());

        let phone = rig.phone.map(|mesh| {
            let mut p = commands.spawn((
                Mesh3d(meshes.add(mesh)),
                Transform::IDENTITY,
                Visibility::Inherited,
                paint(),
                layers.clone(),
                NotShadowCaster,
                ChildOf(trunk),
            ));
            if use_day {
                p.insert(VisibilityRange::abrupt(0.0, ctx.waiters_range));
            }
            visual.push(p.id());
            p.id()
        });

        (
            Self {
                root,
                parts,
                visual,
                phone,
            },
            rig.build,
        )
    }

    fn apply_pose(&self, posed: &Posed, places: &mut Query<&mut Transform, With<CommuterPart>>) {
        for &(entity, part) in &self.parts {
            if let Ok(mut place) = places.get_mut(entity) {
                *place = part.place(posed);
            }
        }
    }

    fn set_phone_visible(&self, commands: &mut Commands, shown: bool) {
        if let Some(phone) = self.phone {
            commands.entity(phone).try_insert(if shown {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
    }

    fn attach_to_car(&self, commands: &mut Commands, car_riders: Entity) {
        commands
            .entity(self.root)
            .try_insert((ChildOf(car_riders), Transform::IDENTITY));
        let layers = RenderLayers::from_layers(&[TERRAIN_LAYER, TUNNEL_LAYER]);
        for &entity in &self.visual {
            commands
                .entity(entity)
                .try_insert((lamplit(), layers.clone()))
                .try_remove::<VisibilityRange>();
        }
    }

    fn attach_to_station(
        &self,
        commands: &mut Commands,
        station_root: Entity,
        floor_y: f32,
        outdoors: bool,
        waiters_range: f32,
    ) {
        commands.entity(self.root).try_insert((
            ChildOf(station_root),
            Transform::from_xyz(0.0, floor_y, 0.0),
        ));
        let layers = RenderLayers::layer(TERRAIN_LAYER);
        for &entity in &self.visual {
            let mut e = commands.entity(entity);
            e.try_insert(layers.clone());
            if outdoors {
                e.try_insert((daylit(), VisibilityRange::abrupt(0.0, waiters_range)));
            } else {
                e.try_insert(lamplit()).try_remove::<VisibilityRange>();
            }
        }
    }
}

#[derive(Clone, Copy)]
struct BoardTarget {
    train_id: u64,
    car_riders: Entity,
    place: CarPlace,
    own_side: f32,
    spot: PoleSpot,
}

#[derive(Clone, Copy)]
struct AlightTarget {
    train_id: u64,
    car_riders: Entity,
    place: CarPlace,
    own_side: f32,
    spot: PoleSpot,
    slot: usize,
}

enum CommuterState {
    Seated {
        slot: usize,
        has_phone: bool,
    },
    StandingUp {
        slot: usize,
        t: f32,
        target: BoardTarget,
        yield_s: f32,
    },
    Yielding {
        slot: usize,
        t: f32,
        wait: f32,
        target: BoardTarget,
    },
    Approach {
        slot: usize,
        steps: Steps,
        t: f32,
        target: BoardTarget,
    },
    EnterCar {
        steps: Steps,
        t: f32,
        target: BoardTarget,
    },
    ReleasingPole {
        t: f32,
        target: AlightTarget,
    },
    ExitCar {
        steps: Steps,
        t: f32,
        target: AlightTarget,
    },
    ToBench {
        slot: usize,
        steps: Steps,
        t: f32,
    },
    SittingDown {
        slot: usize,
        t: f32,
    },
    ReturningToBench {
        slot: usize,
        steps: Steps,
        t: f32,
    },
}

struct Commuter {
    seed: u64,
    build: motion::Build,
    rig: RigEntities,
    state: CommuterState,
}

/// Manages articulated commuters seated at a station and cycling onto/off stopping trains.
pub(super) struct StationCommuters {
    slots: Vec<BenchSlot>,
    empty_slots: Vec<usize>,
    commuters: Vec<Commuter>,
    posts: Vec<Vec2>,
    city: City,
    era: Era,
    outdoors: bool,
    waiters_range: f32,
    handled: VecDeque<u64>,
    next_seed: u64,
}

fn car_to_station(place: &CarPlace, anchor_m: DVec3, p_car: Vec3) -> Vec3 {
    (place.outside(p_car) - anchor_m).as_vec3()
}

fn car_dir_to_station_xz(place: &CarPlace, d_car: Vec3) -> Vec2 {
    (place.turn() * d_car.as_dvec3())
        .as_vec3()
        .xz()
        .normalize_or_zero()
}

fn door_outside_car(spot: &PoleSpot, own_side: f32) -> Vec3 {
    spot.door_at + Vec3::new(0.0, 0.0, own_side * DOOR_OUT_M)
}

fn is_car_open(open: &[OpenTrain], train_id: u64, car_riders: Entity) -> bool {
    open.iter()
        .any(|t| t.id == train_id && t.cars.iter().any(|c| c.riders_entity == car_riders))
}

fn stroll_steps(
    from_at: Vec2,
    from_turn: f32,
    to_at: Vec2,
    to_turn: f32,
    size: f32,
    speed: f32,
    min_s: f32,
) -> Steps {
    let wide = 0.11 * size;
    let from = Stance {
        at: from_at,
        turn: from_turn,
        wide,
    };
    let to = Stance {
        at: to_at,
        turn: to_turn,
        wide,
    };
    let dist = from_at.distance(to_at);
    let way = (dist > 0.05).then(|| turn_of(to_at - from_at));
    let end = (dist / speed).max(min_s);
    Steps::stroll(from, to, way, [0.0, end])
}

fn make_approach(slot: &BenchSlot, size: f32, anchor_m: DVec3, target: &BoardTarget) -> Steps {
    let from = bench_front(slot, size);
    let to = car_to_station(
        &target.place,
        anchor_m,
        door_outside_car(&target.spot, target.own_side),
    )
    .xz();
    let inward = car_dir_to_station_xz(&target.place, Vec3::new(0.0, 0.0, -target.own_side));
    stroll_steps(
        from,
        turn_of(slot.face),
        to,
        turn_of(inward),
        size,
        WALK_MPS,
        0.25,
    )
}

fn make_enter_car(size: f32, target: &BoardTarget) -> Steps {
    let from = door_outside_car(&target.spot, target.own_side).xz();
    let to = target.spot.stand.xz();
    let inward = Vec2::new(0.0, -target.own_side);
    stroll_steps(
        from,
        turn_of(inward),
        to,
        turn_of(target.spot.face),
        size,
        CAR_WALK_MPS,
        0.35,
    )
}

fn make_exit_car(size: f32, target: &AlightTarget) -> Steps {
    let from = target.spot.stand.xz();
    let to = door_outside_car(&target.spot, target.own_side).xz();
    let outward = Vec2::new(0.0, target.own_side);
    stroll_steps(
        from,
        turn_of(target.spot.face),
        to,
        turn_of(outward),
        size,
        CAR_WALK_MPS,
        0.35,
    )
}

fn make_to_bench(slot: &BenchSlot, size: f32, anchor_m: DVec3, target: &AlightTarget) -> Steps {
    let from = car_to_station(
        &target.place,
        anchor_m,
        door_outside_car(&target.spot, target.own_side),
    )
    .xz();
    let outward = car_dir_to_station_xz(&target.place, Vec3::new(0.0, 0.0, target.own_side));
    let to = bench_front(slot, size);
    stroll_steps(
        from,
        turn_of(outward),
        to,
        turn_of(slot.face),
        size,
        WALK_MPS,
        0.25,
    )
}

fn make_return_to_bench(steps: &Steps, t: f32, slot: &BenchSlot, size: f32) -> Steps {
    let now = steps.stance(t);
    let to = bench_front(slot, size);
    stroll_steps(
        now.at,
        now.turn,
        to,
        turn_of(slot.face),
        size,
        WALK_MPS,
        0.25,
    )
}

fn spot_claimed(claimed: &[(Entity, usize, Vec3)], car: &OpenCar, spot: &PoleSpot) -> bool {
    claimed
        .iter()
        .any(|&(e, d, stand)| e == car.riders_entity && d == spot.door_index && stand == spot.stand)
}

impl StationCommuters {
    pub fn spawn(
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        station_root: Entity,
        people: &mut PlatformPeople,
        outdoors: bool,
        waiters_range: f32,
    ) -> Self {
        let slots = std::mem::take(&mut people.slots);
        let empty_slots = std::mem::take(&mut people.empty_slots);
        let movers = std::mem::take(&mut people.movers);
        let posts = std::mem::take(&mut people.posts);
        let mut commuters = Vec::with_capacity(movers.len());
        let mut next_seed = 0x517c_c1b7_2722_0a95u64;
        for waiter in movers {
            next_seed = next_seed.wrapping_add(waiter.seed.rotate_left(7));
            let slot = slots[waiter.slot];
            let has_phone = waiter.rig.phone.is_some();
            let posed = sit_stand_pose(&waiter.rig.build, &slot, 0.0, has_phone);
            let ctx = RigSpawn {
                parent: station_root,
                floor_y: slot.origin.y,
                in_car: false,
                outdoors,
                waiters_range,
            };
            let (rig, build) = RigEntities::spawn(commands, meshes, waiter.rig, &posed, ctx);
            commuters.push(Commuter {
                seed: waiter.seed,
                build,
                rig,
                state: CommuterState::Seated {
                    slot: waiter.slot,
                    has_phone,
                },
            });
        }
        Self {
            slots,
            empty_slots,
            commuters,
            posts,
            city: people.city,
            era: people.era,
            outdoors,
            waiters_range,
            handled: VecDeque::new(),
            next_seed,
        }
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "per-frame station update context"
    )]
    pub fn step(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        places: &mut Query<&mut Transform, With<CommuterPart>>,
        station_root: Entity,
        anchor_m: DVec3,
        open: &[OpenTrain],
        fly_car: Option<Entity>,
        dt: f32,
        clear_walk: impl Fn(Vec2, Vec2, f32, &[Vec2]) -> bool,
    ) {
        if dt <= 0.0 {
            return;
        }
        for train in open {
            if train.stood_s <= MAX_STOOD_START_S && !self.handled.contains(&train.id) {
                self.record_handled(train.id);
                self.handle_open_train(commands, meshes, anchor_m, train, fly_car, &clear_walk);
            }
        }
        self.advance_commuters(commands, places, station_root, anchor_m, open, dt);
    }

    fn record_handled(&mut self, id: u64) {
        if self.handled.len() >= HANDLED_CAP {
            self.handled.pop_front();
        }
        self.handled.push_back(id);
    }

    fn handle_open_train(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        anchor_m: DVec3,
        train: &OpenTrain,
        fly_car: Option<Entity>,
        clear_walk: ClearWalk<'_>,
    ) {
        let mut claimed = Vec::new();
        let mut alighting_doors = Vec::new();
        self.assign_alighting(
            commands,
            meshes,
            anchor_m,
            train,
            fly_car,
            clear_walk,
            &mut claimed,
            &mut alighting_doors,
        );
        self.assign_boarding(
            commands,
            anchor_m,
            train,
            clear_walk,
            &mut claimed,
            &alighting_doors,
        );
    }

    #[expect(clippy::too_many_arguments, reason = "train stop planning pass")]
    fn assign_alighting(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        anchor_m: DVec3,
        train: &OpenTrain,
        fly_car: Option<Entity>,
        clear_walk: ClearWalk<'_>,
        claimed: &mut Vec<(Entity, usize, Vec3)>,
        alighting_doors: &mut Vec<(Entity, usize)>,
    ) {
        let candidates = self.empty_slots.clone();
        let mut assigned = 0usize;
        for slot_idx in candidates {
            if assigned >= MAX_ALIGHT {
                break;
            }
            let slot = self.slots[slot_idx];
            let Some((car, spot, sit_face)) =
                self.find_alight_spot(slot, anchor_m, train, fly_car, claimed, clear_walk)
            else {
                continue;
            };
            self.empty_slots.retain(|&idx| idx != slot_idx);
            self.slots[slot_idx].face = sit_face;
            claimed.push((car.riders_entity, spot.door_index, spot.stand));
            alighting_doors.push((car.riders_entity, spot.door_index));
            self.spawn_alighting(commands, meshes, train.id, car, spot, slot_idx);
            assigned += 1;
        }
    }

    fn find_alight_spot<'a>(
        &self,
        slot: BenchSlot,
        anchor_m: DVec3,
        train: &'a OpenTrain,
        fly_car: Option<Entity>,
        claimed: &[(Entity, usize, Vec3)],
        clear_walk: ClearWalk<'_>,
    ) -> Option<(&'a OpenCar, PoleSpot, Vec2)> {
        let mut best: Option<(f32, &'a OpenCar, PoleSpot, Vec2)> = None;
        for car in &train.cars {
            if Some(car.riders_entity) == fly_car {
                continue;
            }
            let normal = car_dir_to_station_xz(&car.place, Vec3::new(0.0, 0.0, car.own_side));
            let sit_face = if slot.island && slot.face.dot(-normal) < 0.0 {
                -slot.face
            } else {
                slot.face
            };
            if !slot.island && sit_face.dot(-normal) <= 0.35 {
                continue;
            }
            let front = bench_front(
                &BenchSlot {
                    face: sit_face,
                    ..slot
                },
                1.0,
            );
            for spot in car.cabin.pole_spots(car.own_side) {
                if spot_claimed(claimed, car, &spot) {
                    continue;
                }
                let door_at_st = car_to_station(&car.place, anchor_m, spot.door_at);
                let door_out_st =
                    car_to_station(&car.place, anchor_m, door_outside_car(&spot, car.own_side));
                if (door_out_st.y - slot.origin.y).abs() >= 0.35 {
                    continue;
                }
                let dist = slot.origin.xz().distance(door_out_st.xz());
                if dist > MAX_ALIGHT_DIST_M
                    || (slot.origin.xz() - door_at_st.xz()).dot(normal) <= 0.30
                    || !clear_walk(door_out_st.xz(), front, slot.origin.y, &self.posts)
                {
                    continue;
                }
                if best.is_none_or(|(d, ..)| dist < d) {
                    best = Some((dist, car, spot, sit_face));
                }
            }
        }
        best.map(|(_, car, spot, face)| (car, spot, face))
    }

    fn spawn_alighting(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        train_id: u64,
        car: &OpenCar,
        spot: PoleSpot,
        slot: usize,
    ) {
        self.next_seed = self.next_seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let seed = self.next_seed ^ train_id;
        let rig = alighting_rig(seed, self.city, self.era);
        let posed = pole_hold_pose(&rig.build, spot.stand, spot.face, spot.pole, 1.0);
        let ctx = RigSpawn {
            parent: car.riders_entity,
            floor_y: 0.0,
            in_car: true,
            outdoors: self.outdoors,
            waiters_range: self.waiters_range,
        };
        let (rig, build) = RigEntities::spawn(commands, meshes, rig, &posed, ctx);
        let target = AlightTarget {
            train_id,
            car_riders: car.riders_entity,
            place: car.place,
            own_side: car.own_side,
            spot,
            slot,
        };
        self.commuters.push(Commuter {
            seed,
            build,
            rig,
            state: CommuterState::ReleasingPole { t: 0.0, target },
        });
    }

    fn assign_boarding(
        &mut self,
        commands: &mut Commands,
        anchor_m: DVec3,
        train: &OpenTrain,
        clear_walk: ClearWalk<'_>,
        claimed: &mut Vec<(Entity, usize, Vec3)>,
        alighting_doors: &[(Entity, usize)],
    ) {
        let seated_count = self
            .commuters
            .iter()
            .filter(|c| matches!(c.state, CommuterState::Seated { .. }))
            .count();
        let mut boarded = 0usize;
        for commuter in &mut self.commuters {
            if boarded >= MAX_BOARD {
                break;
            }
            let CommuterState::Seated { slot: slot_idx, .. } = commuter.state else {
                continue;
            };
            if seated_count > 2 && roll(commuter.seed ^ train.id, 7) >= 0.65 {
                continue;
            }
            let slot = self.slots[slot_idx];
            let Some((car, spot, yield_s)) = find_board_spot(
                slot,
                commuter.build.size,
                anchor_m,
                train,
                claimed,
                alighting_doors,
                &self.posts,
                clear_walk,
            ) else {
                continue;
            };
            claimed.push((car.riders_entity, spot.door_index, spot.stand));
            commuter.rig.set_phone_visible(commands, false);
            commuter.state = CommuterState::StandingUp {
                slot: slot_idx,
                t: 0.0,
                yield_s,
                target: BoardTarget {
                    train_id: train.id,
                    car_riders: car.riders_entity,
                    place: car.place,
                    own_side: car.own_side,
                    spot,
                },
            };
            boarded += 1;
        }
    }

    fn advance_commuters(
        &mut self,
        commands: &mut Commands,
        places: &mut Query<&mut Transform, With<CommuterPart>>,
        station_root: Entity,
        anchor_m: DVec3,
        open: &[OpenTrain],
        dt: f32,
    ) {
        let mut keep = Vec::with_capacity(self.commuters.len());
        let mut freed_slots = Vec::new();
        for commuter in std::mem::take(&mut self.commuters) {
            let ctx = AdvanceCtx {
                commands,
                station_root,
                anchor_m,
                open,
                dt,
                slots: &self.slots,
                outdoors: self.outdoors,
                waiters_range: self.waiters_range,
                freed_slots: &mut freed_slots,
            };
            if let Some(next) = advance_one(commuter, ctx, places) {
                keep.push(next);
            }
        }
        self.commuters = keep;
        self.empty_slots.extend(freed_slots);
    }
}

#[expect(clippy::too_many_arguments, reason = "board spot scoring helper")]
fn find_board_spot<'a>(
    slot: BenchSlot,
    size: f32,
    anchor_m: DVec3,
    train: &'a OpenTrain,
    claimed: &[(Entity, usize, Vec3)],
    alighting_doors: &[(Entity, usize)],
    posts: &[Vec2],
    clear_walk: ClearWalk<'_>,
) -> Option<(&'a OpenCar, PoleSpot, f32)> {
    let front = bench_front(&slot, size);
    let mut best: Option<(bool, f32, &'a OpenCar, PoleSpot, f32)> = None;
    for car in &train.cars {
        let normal = car_dir_to_station_xz(&car.place, Vec3::new(0.0, 0.0, car.own_side));
        if slot.face.dot(-normal) <= 0.35 {
            continue;
        }
        for spot in car.cabin.pole_spots(car.own_side) {
            if spot_claimed(claimed, car, &spot) {
                continue;
            }
            let door_at_st = car_to_station(&car.place, anchor_m, spot.door_at);
            let door_out_car = door_outside_car(&spot, car.own_side);
            let door_out_st = car_to_station(&car.place, anchor_m, door_out_car);
            if (door_out_st.y - slot.origin.y).abs() >= 0.35 {
                continue;
            }
            let dist = front.distance(door_out_st.xz());
            let dir = (door_out_st.xz() - slot.origin.xz()).normalize_or_zero();
            if dist > MAX_BOARD_DIST_M
                || (slot.origin.xz() - door_at_st.xz()).dot(normal) <= 0.30
                || dir.dot(slot.face) <= 0.15
            {
                continue;
            }
            let yield_s = if alighting_doors.contains(&(car.riders_entity, spot.door_index)) {
                YIELD_S
            } else {
                0.0
            };
            let est = STAND_S
                + yield_s
                + dist / WALK_MPS
                + door_out_car.distance(spot.stand) / CAR_WALK_MPS;
            if est >= CUTOFF_STOOD_S - train.stood_s as f32
                || !clear_walk(front, door_out_st.xz(), slot.origin.y, posts)
            {
                continue;
            }
            let better = best.is_none_or(|(far, d, ..)| {
                (spot.far_side && !far) || (spot.far_side == far && dist < d)
            });
            if better {
                best = Some((spot.far_side, dist, car, spot, yield_s));
            }
        }
    }
    best.map(|(_, _, car, spot, yield_s)| (car, spot, yield_s))
}

struct AdvanceCtx<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    station_root: Entity,
    anchor_m: DVec3,
    open: &'a [OpenTrain],
    dt: f32,
    slots: &'a [BenchSlot],
    outdoors: bool,
    waiters_range: f32,
    freed_slots: &'a mut Vec<usize>,
}

fn finish_into_car(
    commands: &mut Commands,
    places: &mut Query<&mut Transform, With<CommuterPart>>,
    commuter: Commuter,
    spot: PoleSpot,
    grip_t: f32,
) {
    let posed = pole_hold_pose(&commuter.build, spot.stand, spot.face, spot.pole, grip_t);
    commuter.rig.apply_pose(&posed, places);
    let root = commuter.rig.root;
    commands.entity(root).try_insert(BoardedRider {
        build: commuter.build,
        spot,
        parts: commuter.rig,
        grip_t,
    });
}

fn step_standing(
    c: &Commuter,
    ctx: &AdvanceCtx<'_, '_, '_>,
    places: &mut Query<&mut Transform, With<CommuterPart>>,
    slot: usize,
    t: f32,
    target: BoardTarget,
    yield_s: f32,
) -> CommuterState {
    let t = t + ctx.dt;
    let posed = sit_stand_pose(&c.build, &ctx.slots[slot], t / STAND_S, false);
    c.rig.apply_pose(&posed, places);
    if !is_car_open(ctx.open, target.train_id, target.car_riders) {
        return CommuterState::SittingDown {
            slot,
            t: (STAND_S - t.min(STAND_S)).max(0.0),
        };
    }
    if t < STAND_S {
        return CommuterState::StandingUp {
            slot,
            t,
            target,
            yield_s,
        };
    }
    if yield_s > 0.0 {
        return CommuterState::Yielding {
            slot,
            t: 0.0,
            wait: yield_s,
            target,
        };
    }
    let steps = make_approach(&ctx.slots[slot], c.build.size, ctx.anchor_m, &target);
    CommuterState::Approach {
        slot,
        steps,
        t: 0.0,
        target,
    }
}

fn step_approach(
    c: &Commuter,
    ctx: &mut AdvanceCtx<'_, '_, '_>,
    places: &mut Query<&mut Transform, With<CommuterPart>>,
    slot: usize,
    steps: Steps,
    t: f32,
    target: BoardTarget,
) -> CommuterState {
    let t = t + ctx.dt;
    if !is_car_open(ctx.open, target.train_id, target.car_riders) {
        let back = make_return_to_bench(&steps, t, &ctx.slots[slot], c.build.size);
        c.rig.apply_pose(&walk_pose(&c.build, &back, 0.0), places);
        return CommuterState::ReturningToBench {
            slot,
            steps: back,
            t: 0.0,
        };
    }
    if t >= steps.end {
        c.rig.attach_to_car(ctx.commands, target.car_riders);
        ctx.freed_slots.push(slot);
        let enter = make_enter_car(c.build.size, &target);
        c.rig.apply_pose(&walk_pose(&c.build, &enter, 0.0), places);
        return CommuterState::EnterCar {
            steps: enter,
            t: 0.0,
            target,
        };
    }
    c.rig.apply_pose(&walk_pose(&c.build, &steps, t), places);
    CommuterState::Approach {
        slot,
        steps,
        t,
        target,
    }
}

fn step_releasing(
    c: Commuter,
    ctx: &mut AdvanceCtx<'_, '_, '_>,
    places: &mut Query<&mut Transform, With<CommuterPart>>,
    t: f32,
    target: AlightTarget,
) -> Option<Commuter> {
    let t = t + ctx.dt;
    let grip = (1.0 - t / RELEASE_S).clamp(0.0, 1.0);
    if !is_car_open(ctx.open, target.train_id, target.car_riders) {
        ctx.freed_slots.push(target.slot);
        finish_into_car(ctx.commands, places, c, target.spot, grip);
        return None;
    }
    let mut c = c;
    c.state = if t >= RELEASE_S {
        let exit = make_exit_car(c.build.size, &target);
        c.rig.apply_pose(&walk_pose(&c.build, &exit, 0.0), places);
        CommuterState::ExitCar {
            steps: exit,
            t: 0.0,
            target,
        }
    } else {
        let posed = pole_hold_pose(
            &c.build,
            target.spot.stand,
            target.spot.face,
            target.spot.pole,
            grip,
        );
        c.rig.apply_pose(&posed, places);
        CommuterState::ReleasingPole { t, target }
    };
    Some(c)
}

fn step_exiting(
    c: Commuter,
    ctx: &mut AdvanceCtx<'_, '_, '_>,
    places: &mut Query<&mut Transform, With<CommuterPart>>,
    steps: Steps,
    t: f32,
    target: AlightTarget,
) -> Option<Commuter> {
    let t = t + ctx.dt;
    if !is_car_open(ctx.open, target.train_id, target.car_riders) {
        ctx.freed_slots.push(target.slot);
        finish_into_car(ctx.commands, places, c, target.spot, 0.0);
        return None;
    }
    let mut c = c;
    c.state = if t >= steps.end {
        let slot = ctx.slots[target.slot];
        c.rig.attach_to_station(
            ctx.commands,
            ctx.station_root,
            slot.origin.y,
            ctx.outdoors,
            ctx.waiters_range,
        );
        let walk = make_to_bench(&slot, c.build.size, ctx.anchor_m, &target);
        c.rig.apply_pose(&walk_pose(&c.build, &walk, 0.0), places);
        CommuterState::ToBench {
            slot: target.slot,
            steps: walk,
            t: 0.0,
        }
    } else {
        c.rig.apply_pose(&walk_pose(&c.build, &steps, t), places);
        CommuterState::ExitCar { steps, t, target }
    };
    Some(c)
}

fn advance_one(
    mut c: Commuter,
    mut ctx: AdvanceCtx<'_, '_, '_>,
    places: &mut Query<&mut Transform, With<CommuterPart>>,
) -> Option<Commuter> {
    let state = std::mem::replace(
        &mut c.state,
        CommuterState::Seated {
            slot: 0,
            has_phone: false,
        },
    );
    c.state = match state {
        CommuterState::Seated { slot, has_phone } => CommuterState::Seated { slot, has_phone },
        CommuterState::StandingUp {
            slot,
            t,
            target,
            yield_s,
        } => step_standing(&c, &ctx, places, slot, t, target, yield_s),
        CommuterState::Yielding {
            slot,
            t,
            wait,
            target,
        } => {
            let t = t + ctx.dt;
            if !is_car_open(ctx.open, target.train_id, target.car_riders) {
                CommuterState::SittingDown { slot, t: 0.0 }
            } else if t >= wait {
                let steps = make_approach(&ctx.slots[slot], c.build.size, ctx.anchor_m, &target);
                CommuterState::Approach {
                    slot,
                    steps,
                    t: 0.0,
                    target,
                }
            } else {
                CommuterState::Yielding {
                    slot,
                    t,
                    wait,
                    target,
                }
            }
        }
        CommuterState::Approach {
            slot,
            steps,
            t,
            target,
        } => step_approach(&c, &mut ctx, places, slot, steps, t, target),
        CommuterState::EnterCar { steps, t, target } => {
            let t = t + ctx.dt;
            if t >= steps.end {
                finish_into_car(ctx.commands, places, c, target.spot, 0.0);
                return None;
            }
            c.rig.apply_pose(&walk_pose(&c.build, &steps, t), places);
            CommuterState::EnterCar { steps, t, target }
        }
        CommuterState::ReleasingPole { t, target } => {
            return step_releasing(c, &mut ctx, places, t, target);
        }
        CommuterState::ExitCar { steps, t, target } => {
            return step_exiting(c, &mut ctx, places, steps, t, target);
        }
        CommuterState::ToBench { slot, steps, t } => {
            let t = t + ctx.dt;
            if t >= steps.end {
                CommuterState::SittingDown { slot, t: 0.0 }
            } else {
                c.rig.apply_pose(&walk_pose(&c.build, &steps, t), places);
                CommuterState::ToBench { slot, steps, t }
            }
        }
        CommuterState::ReturningToBench { slot, steps, t } => {
            let t = t + ctx.dt;
            if t >= steps.end {
                CommuterState::SittingDown { slot, t: 0.0 }
            } else {
                c.rig.apply_pose(&walk_pose(&c.build, &steps, t), places);
                CommuterState::ReturningToBench { slot, steps, t }
            }
        }
        CommuterState::SittingDown { slot, t } => {
            let t = t + ctx.dt;
            let stand_t = (1.0 - t / SIT_S).clamp(0.0, 1.0);
            let posed = sit_stand_pose(&c.build, &ctx.slots[slot], stand_t, false);
            c.rig.apply_pose(&posed, places);
            if t >= SIT_S {
                CommuterState::Seated {
                    slot,
                    has_phone: false,
                }
            } else {
                CommuterState::SittingDown { slot, t }
            }
        }
    };
    Some(c)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    use bevy::math::DVec3;
    use timefly_core::deep_time::CalendarYear;
    use timefly_core::transport::subway::trains::Stock;
    use timefly_people::{Gaze, Layers};
    use timefly_railways::subway::RiggedWaiter;
    use timefly_railways::subway::trains::Cabin;

    #[derive(Resource)]
    struct TestState {
        station_root: Entity,
        commuters: StationCommuters,
        open: Vec<OpenTrain>,
        dt: f32,
        saw_yielding: bool,
        saw_enter_car: bool,
        saw_boarded_rider: bool,
        saw_exit_car: bool,
        saw_to_bench: bool,
        saw_returning: bool,
    }

    fn make_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Mesh>>();
        app
    }

    fn spawn_commuters(
        app: &mut App,
        station_root: Entity,
        people: PlatformPeople,
    ) -> StationCommuters {
        let world = app.world_mut();
        let spawned = world
            .run_system_once_with(
                |In((root, mut people)): In<(Entity, PlatformPeople)>,
                 mut commands: Commands,
                 mut meshes: ResMut<Assets<Mesh>>| {
                    StationCommuters::spawn(
                        &mut commands,
                        &mut meshes,
                        root,
                        &mut people,
                        false,
                        0.0,
                    )
                },
                (station_root, people),
            )
            .expect("spawn system");
        world.flush();
        spawned
    }

    fn make_open_train(id: u64, stood_s: f64, car_riders: Entity) -> OpenTrain {
        OpenTrain {
            id,
            stood_s,
            cars: vec![OpenCar {
                riders_entity: car_riders,
                place: CarPlace {
                    at: DVec3::new(0.0, 10.0, 0.0),
                    yaw: 0.0,
                    pitch: 0.0,
                },
                own_side: 1.0,
                cabin: Cabin::of(Stock::R160, false),
            }],
        }
    }

    fn step_app(app: &mut App) {
        let _ = app.world_mut().run_system_once(
            |mut commands: Commands,
             mut meshes: ResMut<Assets<Mesh>>,
             mut state: ResMut<TestState>,
             mut boarded: Query<(Entity, &mut BoardedRider)>,
             mut places: Query<&mut Transform, With<CommuterPart>>| {
                let dt = state.dt;
                let root = state.station_root;
                let open = std::mem::take(&mut state.open);
                step_boarded(&mut commands, dt, &mut boarded, &mut places);
                state.commuters.step(
                    &mut commands,
                    &mut meshes,
                    &mut places,
                    root,
                    DVec3::ZERO,
                    &open,
                    None,
                    dt,
                    |_, _, _, _| true,
                );
                state.open = open;
                let s = &mut *state;
                for c in &s.commuters.commuters {
                    match c.state {
                        CommuterState::Yielding { .. } => s.saw_yielding = true,
                        CommuterState::EnterCar { .. } => s.saw_enter_car = true,
                        CommuterState::ExitCar { .. } => s.saw_exit_car = true,
                        CommuterState::ToBench { .. } => s.saw_to_bench = true,
                        CommuterState::ReturningToBench { .. } => s.saw_returning = true,
                        _ => {}
                    }
                }
                if !boarded.is_empty() {
                    s.saw_boarded_rider = true;
                }
                for tf in places.iter() {
                    assert!(tf.translation.is_finite(), "non-finite translation");
                    assert!(tf.rotation.is_finite(), "non-finite rotation");
                }
            },
        );
        app.update();
    }

    #[test]
    fn bench_commuters_board_open_trains_and_alighting_commuters_refill_benches() {
        let mut app = make_app();
        let era = Era {
            year: CalendarYear(2026),
        };
        let cabin = Cabin::of(Stock::R160, false);
        let door_x = cabin.pole_spots(1.0)[0].door_at.x;
        let station_root = app
            .world_mut()
            .spawn((Transform::default(), Visibility::Inherited))
            .id();
        let car_riders = app
            .world_mut()
            .spawn((Transform::default(), Visibility::Inherited))
            .id();
        let rig = alighting_rig(7, City::NewYork, era);
        let people = PlatformPeople {
            bodies: Layers::default().mesh(),
            heads: Vec::new(),
            news: None,
            covers: None,
            slots: vec![
                BenchSlot {
                    origin: Vec3::new(door_x - 0.35, 10.0, 3.8),
                    face: Vec2::new(0.0, -1.0),
                    island: false,
                },
                BenchSlot {
                    origin: Vec3::new(door_x + 0.35, 10.0, 3.8),
                    face: Vec2::new(0.0, -1.0),
                    island: false,
                },
            ],
            empty_slots: vec![1],
            movers: vec![RiggedWaiter {
                slot: 0,
                rig,
                rest_gaze: Gaze::default(),
                seed: 7,
            }],
            posts: Vec::new(),
            city: City::NewYork,
            era,
        };
        let commuters = spawn_commuters(&mut app, station_root, people);
        let original_root = commuters.commuters[0].rig.root;
        app.insert_resource(TestState {
            station_root,
            commuters,
            open: vec![make_open_train(1, 1.5, car_riders)],
            dt: 0.05,
            saw_yielding: false,
            saw_enter_car: false,
            saw_boarded_rider: false,
            saw_exit_car: false,
            saw_to_bench: false,
            saw_returning: false,
        });

        for i in 0..180 {
            app.world_mut().resource_mut::<TestState>().open =
                vec![make_open_train(1, 1.5 + i as f64 * 0.05, car_riders)];
            step_app(&mut app);
        }

        let state = app.world().resource::<TestState>();
        assert!(
            state.saw_yielding,
            "expected boarder to yield to alighting passenger"
        );
        assert!(state.saw_enter_car, "expected boarder to enter car");
        assert!(state.saw_boarded_rider, "expected BoardedRider grip blend");
        assert!(
            state.saw_exit_car,
            "expected alighting passenger to exit car"
        );
        assert!(
            state.saw_to_bench,
            "expected alighting passenger to walk to bench"
        );
        assert!(
            state.commuters.empty_slots.contains(&0),
            "original bench slot should be free after boarding"
        );
        assert_eq!(state.commuters.commuters.len(), 1);
        assert!(matches!(
            state.commuters.commuters[0].state,
            CommuterState::Seated { slot: 1, .. }
        ));
        let refiller_root = state.commuters.commuters[0].rig.root;
        assert_eq!(
            app.world()
                .get::<ChildOf>(refiller_root)
                .map(ChildOf::parent),
            Some(station_root)
        );
        assert_eq!(
            app.world()
                .get::<ChildOf>(original_root)
                .map(ChildOf::parent),
            Some(car_riders)
        );
        assert!(
            app.world().get::<BoardedRider>(original_root).is_none(),
            "BoardedRider should be removed once gripping completes"
        );
    }

    #[test]
    fn boarding_commuter_returns_to_bench_when_doors_close_early() {
        let mut app = make_app();
        let era = Era {
            year: CalendarYear(2026),
        };
        let cabin = Cabin::of(Stock::R160, false);
        let door_x = cabin.pole_spots(1.0)[0].door_at.x;
        let station_root = app
            .world_mut()
            .spawn((Transform::default(), Visibility::Inherited))
            .id();
        let car_riders = app
            .world_mut()
            .spawn((Transform::default(), Visibility::Inherited))
            .id();
        let rig = alighting_rig(19, City::NewYork, era);
        let people = PlatformPeople {
            bodies: Layers::default().mesh(),
            heads: Vec::new(),
            news: None,
            covers: None,
            slots: vec![BenchSlot {
                origin: Vec3::new(door_x, 10.0, 4.5),
                face: Vec2::new(0.0, -1.0),
                island: false,
            }],
            empty_slots: Vec::new(),
            movers: vec![RiggedWaiter {
                slot: 0,
                rig,
                rest_gaze: Gaze::default(),
                seed: 19,
            }],
            posts: Vec::new(),
            city: City::NewYork,
            era,
        };
        let commuters = spawn_commuters(&mut app, station_root, people);
        let root = commuters.commuters[0].rig.root;
        app.insert_resource(TestState {
            station_root,
            commuters,
            open: vec![make_open_train(2, 1.5, car_riders)],
            dt: 0.05,
            saw_yielding: false,
            saw_enter_car: false,
            saw_boarded_rider: false,
            saw_exit_car: false,
            saw_to_bench: false,
            saw_returning: false,
        });

        let mut entered_approach = false;
        for _ in 0..40 {
            step_app(&mut app);
            if matches!(
                app.world().resource::<TestState>().commuters.commuters[0].state,
                CommuterState::Approach { .. }
            ) {
                entered_approach = true;
                break;
            }
        }
        assert!(
            entered_approach,
            "expected commuter to start approaching door"
        );

        app.world_mut().resource_mut::<TestState>().open.clear();
        for _ in 0..80 {
            step_app(&mut app);
        }

        let state = app.world().resource::<TestState>();
        assert!(
            state.saw_returning,
            "expected commuter to turn back to bench"
        );
        assert!(state.commuters.empty_slots.is_empty());
        assert!(matches!(
            state.commuters.commuters[0].state,
            CommuterState::Seated { slot: 0, .. }
        ));
        assert_eq!(
            app.world().get::<ChildOf>(root).map(ChildOf::parent),
            Some(station_root)
        );
    }
}
