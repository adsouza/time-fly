//! Measure distance along the actual wire segments, including the rise of each span.
//! Trams reverse on their own track. Gondolas circulate around both terminal wheels.
use super::Line;
use bevy::prelude::*;
use std::sync::Arc;

#[derive(Default)]
pub(super) struct Run {
    knots: Vec<(f32, Vec3)>,
}

impl Run {
    fn length(&self) -> f32 {
        self.knots.last().unwrap().0
    }

    fn push(&mut self, p: Vec3) {
        let d = self.knots.last().map_or(0., |(s, q)| s + q.distance(p));
        self.knots.push((d, p));
    }

    fn turn(&mut self, to: Vec3) {
        let from = self.knots.last().unwrap().1;
        let mid = (from + to) * 0.5;
        for i in 1..=10 {
            let rot = Quat::from_rotation_y(std::f32::consts::PI * i as f32 / 10.);
            self.push(mid + rot * (from - mid));
        }
    }

    fn at(&self, distance: f32) -> Transform {
        let i = self
            .knots
            .partition_point(|(s, _)| *s < distance)
            .clamp(1, self.knots.len() - 1);
        let (a, p) = self.knots[i - 1];
        let (b, q) = self.knots[i];
        let delta = q - p;
        Transform::from_translation(p.lerp(q, ((distance - a) / (b - a)).clamp(0., 1.)))
            .with_rotation(Quat::from_rotation_y(delta.x.atan2(delta.z)))
    }

    pub(super) fn cars(wires: Vec<[Vec3; 2]>, line: Line) -> Vec<Cabin> {
        let mut forward = Run::default();
        for pair in &wires {
            forward.push(pair[0]);
        }
        let phase = f64::from(line.id % 997) / 997.;
        if line.tram {
            let mut back = Run::default();
            for pair in wires.into_iter().rev() {
                back.push(pair[1]);
            }
            return [forward, back]
                .map(|run| Cabin {
                    run: Arc::new(run),
                    speed: line.speed,
                    phase,
                    tram: true,
                })
                .into();
        }
        forward.turn(wires.last().unwrap()[1]);
        for pair in wires.iter().rev().skip(1) {
            forward.push(pair[1]);
        }
        forward.turn(wires[0][0]);
        let run = Arc::new(forward);
        let count = (run.length() / 85.).round().clamp(2., 180.) as usize;
        (0..count)
            .map(|i| Cabin {
                run: run.clone(),
                speed: line.speed,
                phase: (i as f64 + phase) / count as f64,
                tram: false,
            })
            .collect()
    }
}

#[derive(Component)]
pub(super) struct Cabin {
    run: Arc<Run>,
    speed: f32,
    phase: f64,
    tram: bool,
}

impl Cabin {
    pub(super) fn pose(&self, elapsed: f64) -> Transform {
        let length = self.run.length();
        let travel = f64::from(length / self.speed);
        let fraction = if self.tram {
            // Ease into and out of a short dwell at each end.
            let leg = travel + 12.;
            let clock = (elapsed + 2. * leg * self.phase).rem_euclid(2. * leg);
            let t = ((clock.min(2. * leg - clock) - 6.) / travel).clamp(0., 1.);
            t * t * (3. - 2. * t)
        } else {
            (elapsed / travel + self.phase).fract()
        };
        self.run.at(length * fraction as f32)
    }
}
