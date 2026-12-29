//! What the countdown clocks over the platforms show: the next trains by the timetable that moves
//! the trains ([`timefly_core::transport::arrivals`]), so a clock is right even when a ride has
//! put the trains off.

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use timefly_core::transport::arrivals::Arrival;
use timefly_railways::subway::{PlatformClocks, Row};

use super::part;

/// How often (s) the clocks look at the timetable.
const EVERY_S: f64 = 1.0;

struct Faces {
    clocks: PlatformClocks,
    rows: Vec<Row>,
    drawn: Option<Entity>,
}

/// The clocks of a station near the fly.
#[derive(Default)]
pub(super) struct Clocks {
    faces: Vec<Faces>,
    looked_s: Option<f64>,
}

impl Clocks {
    pub fn new(all: Vec<PlatformClocks>) -> Self {
        let faces = all.into_iter().map(|clocks| Faces {
            clocks,
            rows: Vec::new(),
            drawn: None,
        });
        Self {
            faces: faces.collect(),
            looked_s: None,
        }
    }

    /// Whether it is time to look at the timetable again.
    fn is_due(&mut self, clock_s: f64) -> bool {
        let due = self
            .looked_s
            .is_none_or(|s| !(s..s + EVERY_S).contains(&clock_s));
        if due {
            self.looked_s = Some(clock_s);
        }
        due && !self.faces.is_empty()
    }

    /// Shows what `next` tells of each platform's trains, where that is new.
    pub fn show(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        plain: &Handle<StandardMaterial>,
        root: Entity,
        clock_s: f64,
        next: impl Fn([usize; 2]) -> Vec<Arrival>,
    ) {
        if !self.is_due(clock_s) {
            return;
        }
        for faces in &mut self.faces {
            let rows: Vec<Row> = next(faces.clocks.platform).iter().map(Row::of).collect();
            if faces.drawn.is_some() && faces.rows == rows {
                continue;
            }
            let mesh = meshes.add(faces.clocks.faces(&rows));
            faces.rows = rows;
            if let Some(drawn) = faces.drawn {
                commands.entity(drawn).insert(Mesh3d(mesh));
            } else {
                let new = commands.spawn((part(mesh, plain), NotShadowCaster, ChildOf(root)));
                faces.drawn = Some(new.id());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::world::CommandQueue;
    use timefly_core::deep_time::CalendarYear;
    use timefly_core::geo::{geo_to_render, latlon_to_geo};
    use timefly_core::region::frame::RegionFrame;
    use timefly_core::transport::subway::stations;
    use timefly_railways::subway::{Era, Plan};

    #[test]
    fn a_clock_is_drawn_anew_only_when_it_tells_something_else() {
        let center = geo_to_render(latlon_to_geo(40.7, -74.0));
        let basis = RegionFrame { center }.basis();
        let station = &stations()[0];
        let site = station.site(&basis).expect("in the region");
        let era = Era {
            year: CalendarYear::PRESENT,
        };
        let plan = Plan::new(station, &site, era, |_| 12.0);
        let mut clocks = Clocks::new(plan.clocks());
        let mut world = World::new();
        let root = world.spawn_empty().id();
        let mut meshes = Assets::<Mesh>::default();
        let mut shown = |clock_s: f64, in_s: f64| {
            let mut queue = CommandQueue::default();
            let next = |_| {
                vec![Arrival {
                    route: "A",
                    to: "Inwood-207 St",
                    in_s,
                }]
            };
            let mut commands = Commands::new(&mut queue, &world);
            let plain = Handle::default();
            clocks.show(&mut commands, &mut meshes, &plain, root, clock_s, next);
            queue.apply(&mut world);
            let mut drawn = world.query::<&Mesh3d>();
            let ids: Vec<_> = drawn.iter(&world).map(|m| m.0.id()).collect();
            ids
        };
        let first = shown(10.0, 95.0);
        assert!(!first.is_empty());
        // Too soon to look again, then the same minutes, then fewer.
        assert_eq!(shown(10.5, 20.0), first);
        assert_eq!(shown(11.5, 93.0), first);
        let later = shown(20.0, 85.0);
        assert!(later.len() == first.len() && later.iter().all(|m| !first.contains(m)));
    }
}
