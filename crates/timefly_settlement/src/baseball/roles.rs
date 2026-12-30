//! What each of those on a ball field does as pitch follows pitch: a [`Script`] each, written
//! from the times of the [`Pitch`]es.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy_math::{Vec2, Vec3};
use timefly_geom::people::roll;

use super::script::{Hold, Script, Writer};
use super::{Pitch, Who};

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Standing about, a glove hanging from the other hand.
const EASY: Hold = Hold {
    at: 0.0,
    main: v(0.1, 0.78, 0.27),
    other: v(0.16, 0.8, -0.26),
    fingers: v(0.45, -0.9, 0.1),
    pocket: v(0.2, 0.1, 1.0),
    bat: Vec3::X,
    grip: 0.0,
    turn: 0.0,
    lean: 0.05,
    tilt: 0.0,
    drop: 0.03,
    ahead: 0.0,
    knees: 0.05,
    heels: 0.0,
};

/// Both hands on the knees.
const KNEES: Hold = Hold {
    main: v(0.27, 0.52, 0.17),
    other: v(0.27, 0.54, -0.17),
    lean: 0.72,
    drop: 0.17,
    ahead: -0.12,
    knees: 0.1,
    ..EASY
};

/// Down and ready for a ball along the ground.
const READY: Hold = Hold {
    main: v(0.44, 0.52, 0.2),
    other: v(0.48, 0.5, -0.12),
    fingers: v(0.6, -0.75, 0.1),
    pocket: v(0.75, 0.6, 0.0),
    lean: 0.66,
    drop: 0.24,
    ahead: -0.14,
    knees: 0.28,
    ..EASY
};

/// The glove before the chest, open to a thrown ball.
const RECEIVES: Hold = Hold {
    main: v(0.34, 1.12, 0.1),
    other: v(0.42, 1.16, -0.1),
    fingers: v(0.15, 1.0, 0.0),
    pocket: v(1.0, -0.1, 0.0),
    lean: 0.12,
    drop: 0.07,
    ..EASY
};

/// The throwing hand in the glove.
const TOGETHER: Hold = Hold {
    main: v(0.3, 1.08, 0.04),
    other: v(0.3, 1.06, -0.06),
    fingers: v(0.35, 0.9, 0.2),
    pocket: v(0.1, -0.2, 1.0),
    lean: 0.08,
    drop: 0.04,
    ..EASY
};

/// A number of a person's own between two, another for each `salt`.
fn between(seed: u64, salt: u64, [a, b]: [f32; 2]) -> f32 {
    a + (b - a) * roll(seed, salt)
}

/// How far ahead (m, of the usual size) of the rubber a pitcher ends up.
pub(super) const STRIDE_M: f32 = 0.95;
/// How the pitcher stands before a pitch: side on, the back foot on the rubber.
const SIDE_ON: [f32; 2] = [0.17, 1.42];

/// The pitcher on the rubber `at`: they come set, lift the front leg and throw off it, take the
/// ball that comes back, and go back up to the rubber.
pub(super) fn pitcher(who: &Who, at: Vec2, pitches: &[Pitch], period: f32) -> Script {
    let mut w = Writer::new(who.build(), who.hand, at, PI, SIDE_ON);
    let set = Hold {
        main: v(0.06, 1.1, 0.27),
        other: v(0.13, 1.08, 0.29),
        fingers: v(0.1, 0.95, 0.25),
        pocket: v(-0.9, 0.1, -0.5),
        turn: 1.38,
        lean: 0.04,
        ..TOGETHER
    };
    for (k, p) in pitches.iter().enumerate() {
        let t = p.release;
        w.step(
            [t - 1.0, t + 0.7],
            STRIDE_M,
            [0.26, 0.0],
            &[
                // The leg goes up before the chest and out toward home.
                (
                    0,
                    [t - 1.42, t - 0.15],
                    v(0.86, 0.0, -0.05),
                    0.15,
                    Some(v(0.2, 0.5, 0.24)),
                ),
                (
                    1,
                    [t - 0.13, t + 0.46],
                    v(1.0, 0.0, 0.3),
                    0.0,
                    Some(v(0.42, 0.3, 0.26)),
                ),
                (0, [t + 0.62, t + 0.9], v(0.95, 0.0, -0.26), 0.0, None),
            ],
        );
        let holds = [
            set.later(t - 1.55),
            Hold {
                turn: 1.62,
                lean: -0.02,
                tilt: 0.08,
                main: v(0.04, 1.16, 0.25),
                other: v(0.1, 1.14, 0.29),
                ..set.later(t - 0.86)
            },
            // The hands part.
            Hold {
                main: v(-0.22, 0.86, 0.26),
                other: v(0.36, 1.02, 0.2),
                fingers: v(0.6, 0.4, 0.1),
                pocket: v(-0.3, -0.7, 0.5),
                turn: 1.5,
                lean: 0.06,
                tilt: 0.12,
                drop: 0.12,
                ..EASY.later(t - 0.5)
            },
            // The arm is back as the front foot comes down.
            Hold {
                main: v(-0.44, 1.32, 0.24),
                other: v(0.52, 1.12, 0.0),
                fingers: v(0.9, 0.3, 0.1),
                pocket: v(0.2, -0.9, 0.2),
                turn: 1.25,
                lean: 0.05,
                tilt: 0.06,
                drop: 0.24,
                ..EASY.later(t - 0.17)
            },
            // The ball leaves the hand over the front foot.
            Hold {
                main: v(0.52, 1.36, 0.22),
                other: v(0.2, 0.95, -0.24),
                fingers: v(0.7, 0.5, 0.2),
                pocket: v(0.1, 0.2, 1.0),
                turn: -0.2,
                lean: 0.42,
                tilt: -0.12,
                drop: 0.25,
                ..EASY.later(t)
            },
            Hold {
                main: v(0.6, 0.66, -0.16),
                other: v(0.1, 0.84, -0.42),
                fingers: v(0.3, 0.2, -0.2),
                pocket: v(0.1, 0.3, 1.0),
                turn: -0.65,
                lean: 0.9,
                drop: 0.26,
                ..EASY.later(t + 0.17)
            },
            Hold {
                main: v(0.42, 0.52, -0.16),
                other: v(0.16, 0.85, -0.32),
                fingers: v(0.6, 0.2, -0.2),
                pocket: v(0.2, 0.3, 1.0),
                turn: -0.5,
                lean: 0.72,
                drop: 0.2,
                ..EASY.later(t + 0.42)
            },
            EASY.later(t + 1.05),
            // The ball comes back.
            EASY.later(p.thrown - 0.15),
            Hold {
                main: v(0.26, 0.92, 0.2),
                other: v(0.34, 0.96, -0.2),
                fingers: v(1.0, 0.0, 0.0),
                pocket: v(0.0, 0.4, 0.9),
                ..RECEIVES.later(p.thrown + 0.3 * (p.back - p.thrown))
            },
            RECEIVES.later(p.thrown + 0.7 * (p.back - p.thrown)),
            RECEIVES.later(p.back),
            Hold {
                other: v(0.33, 1.13, -0.1),
                ..RECEIVES.later(p.back + 0.09)
            },
            TOGETHER.later(p.back + 0.5),
            TOGETHER.later(p.back + 0.68),
            Hold {
                main: v(0.17, 0.82, 0.25),
                ..EASY.later(p.back + 1.15)
            },
        ];
        for hold in holds {
            w.hold(hold);
        }
        let next = p.next(pitches, k, period);
        w.walk([p.back + 0.7, p.back + 2.3], (at, PI), SIDE_ON, false);
        w.hold(set.later((p.back + 2.6).min(next - 1.7)));
    }
    w.done(period)
}

/// How the catcher crouches, and where they stand again after a throw (m ahead of that).
const CROUCH: [f32; 2] = [0.21, 0.0];
const THROWS_M: f32 = 0.42;

/// The catcher on the spot `at`: down behind the plate with the glove where the pitch comes, then
/// up to throw the ball back.
pub(super) fn catcher(who: &Who, at: Vec2, pitches: &[Pitch], period: f32) -> Script {
    let mut w = Writer::new(who.build(), who.hand, at, 0.0, CROUCH);
    let size = who.size();
    let mitt = |k: usize| {
        let goal = pitches[k].goal;
        v(
            (goal.x - at.x) / size,
            goal.y / size,
            (goal.z - at.y) / size,
        )
    };
    let down = Hold {
        main: v(0.02, 0.36, 0.3),
        fingers: v(0.12, 1.0, 0.1),
        pocket: v(1.0, -0.1, 0.0),
        lean: 0.34,
        drop: 0.5,
        ahead: -0.16,
        knees: 0.5,
        heels: 0.55,
        ..EASY
    };
    for (k, p) in pitches.iter().enumerate() {
        let (t, c) = (p.release, p.caught);
        let middle = v(0.5, 0.6, -0.02);
        w.step(
            [c + 0.75, p.thrown + 0.2],
            THROWS_M,
            [0.2, 0.0],
            &[
                (0, [c + 0.82, p.thrown - 0.1], v(0.62, 0.0, -0.1), 0.1, None),
                (
                    1,
                    [p.thrown + 0.02, p.thrown + 0.4],
                    v(0.42, 0.0, 0.2),
                    0.0,
                    None,
                ),
                (
                    0,
                    [p.thrown + 0.42, p.thrown + 0.66],
                    v(0.42, 0.0, -0.2),
                    0.0,
                    None,
                ),
            ],
        );
        let (reaches, takes) = (middle.lerp(mitt(k), 0.45), mitt(k));
        let holds = [
            Hold {
                other: reaches,
                ..down.later(t - 0.7)
            },
            Hold {
                other: reaches,
                ..down.later(t + 0.12)
            },
            Hold {
                other: takes,
                ..down.later(c)
            },
            Hold {
                other: takes - v(0.07, 0.01, 0.0),
                ..down.later(c + 0.07)
            },
            Hold {
                other: takes - v(0.05, 0.0, 0.0),
                ..down.later(c + 0.3)
            },
            // Up, and the ball into the throwing hand.
            Hold {
                main: v(0.2, 1.12, 0.12),
                other: v(0.24, 1.1, 0.02),
                fingers: v(0.2, 1.0, 0.2),
                pocket: v(-0.2, 0.0, 1.0),
                turn: 0.5,
                ..TOGETHER.later(c + 0.72)
            },
            Hold {
                main: v(-0.34, 1.36, 0.32),
                other: v(0.44, 1.2, -0.02),
                fingers: v(0.9, 0.3, 0.1),
                pocket: v(0.2, -0.9, 0.2),
                turn: 1.0,
                lean: -0.02,
                drop: 0.07,
                ..EASY.later(p.thrown - 0.22)
            },
            Hold {
                main: v(0.36, 1.56, 0.2),
                other: v(0.2, 0.98, -0.24),
                fingers: v(0.7, 0.5, 0.2),
                pocket: v(0.1, 0.2, 1.0),
                turn: -0.15,
                lean: 0.14,
                drop: 0.08,
                ..EASY.later(p.thrown)
            },
            Hold {
                main: v(0.46, 0.92, -0.08),
                turn: -0.4,
                lean: 0.28,
                drop: 0.08,
                ..EASY.later(p.thrown + 0.24)
            },
            EASY.later(p.thrown + 0.85),
        ];
        for hold in holds {
            w.hold(hold);
        }
        // Down again for the next.
        let next = p.next(pitches, k, period);
        let sits = next - between(who.seed, 60 + k as u64, [2.2, 2.7]);
        w.walk([sits - 1.2, sits - 0.3], (at, 0.0), CROUCH, false);
        w.hold(EASY.later(sits - 0.6));
        w.hold(Hold {
            other: middle,
            ..down.later(sits + 0.15)
        });
        // The sign, between the knees.
        let sign = Hold {
            main: v(0.16, 0.3, 0.02),
            other: v(0.34, 0.5, -0.22),
            ..down
        };
        w.hold(sign.later(sits + 0.5));
        w.hold(sign.later(next - 1.35));
    }
    w.done(period)
}

/// How the umpire stands behind the catcher.
const BEHIND: [f32; 2] = [0.24, 0.12];

/// The umpire on the spot `at`: bent to see each pitch, and the right arm up for a strike.
pub(super) fn umpire(who: &Who, at: Vec2, pitches: &[Pitch], period: f32) -> Script {
    let mut w = Writer::new(who.build(), 1.0, at, 0.0, BEHIND);
    let easy = Hold {
        fingers: Vec3::X,
        ..EASY
    };
    let bent = Hold {
        fingers: Vec3::X,
        lean: 0.62,
        ..KNEES
    };
    for (k, p) in pitches.iter().enumerate() {
        let c = p.caught;
        let up = Hold {
            drop: 0.04,
            lean: 0.03,
            turn: 0.15,
            ..easy
        };
        // The third is called for all to see.
        let long = if p.strike == 2 { 0.75 } else { 0.4 };
        let holds = [
            bent.later(p.release - 0.9),
            bent.later(c + 0.12),
            Hold {
                main: v(0.16, 1.24, 0.3),
                ..up.later(c + 0.42)
            },
            Hold {
                main: v(0.36, 1.62, 0.34),
                turn: -0.1,
                ..up.later(c + 0.62)
            },
            Hold {
                main: v(0.34, 1.64, 0.34),
                turn: -0.1,
                ..up.later(c + 0.62 + long)
            },
            easy.later(c + 1.25 + long),
            easy.later(p.next(pitches, k, period) - 1.9),
        ];
        for hold in holds {
            w.hold(hold);
        }
    }
    // They never leave the spot, but shift their feet once in a round.
    let t = pitches[0].caught + 2.6;
    w.walk([t, t + 0.9], (at, 0.0), BEHIND, false);
    w.done(period)
}

/// How a batter stands at the plate.
const AT_BAT: [f32; 2] = [0.29, 0.0];
/// How far (m, of the usual size) from the middle of the plate a batter stands.
pub(super) const BOX_M: f32 = 0.98;
/// The lowest that a batter's hands swing (m, of the usual size), and from them out to where the bat
/// is over the plate.
const HANDS_M: f32 = 0.86;
const SWEET_M: f32 = 0.55;
/// How long (s) after the third strike a batter walks off, and how long the walk takes: the next
/// sets out a little later.
const OFF_S: f32 = 1.1;
const FOLLOWS_S: f32 = 0.9;

/// How long (s) a batter walks so `far` (m).
pub(super) fn walks_s(far: f32) -> f32 {
    far / 1.25 + 0.9
}

/// The batter who is at the plate `at` for the pitches of `turn` and before and after it waits on
/// the spot `waits`: a right-hander left of the plate, who swings over or under every ball but
/// those they take.
pub(super) fn batter(
    who: &Who,
    turn: usize,
    [at, waits]: [Vec2; 2],
    pitches: &[Pitch],
    period: f32,
) -> Script {
    let face = FRAC_PI_2 * who.hand;
    let mine: Vec<&Pitch> = pitches.iter().filter(|p| p.batter == turn).collect();
    let (first, last) = (mine[0], mine[mine.len() - 1]);
    // They look on from where they wait.
    let out = (-waits.y).atan2(12.0 - waits.x);
    let long = walks_s(at.distance(waits));
    let mut w = Writer::new(who.build(), who.hand, at, face, AT_BAT);
    // The bat up behind the back shoulder.
    let up = Hold {
        main: v(0.17, 1.14, 0.3),
        bat: v(-0.25, 0.85, 0.42),
        grip: 1.0,
        turn: -0.2,
        lean: 0.2,
        drop: 0.13,
        ahead: -0.05,
        knees: 0.12,
        ..EASY
    };
    let rests = Hold {
        main: v(0.2, 1.08, 0.24),
        bat: v(-0.6, 0.35, 0.3),
        grip: 0.0,
        turn: 0.0,
        ..EASY
    };
    let carries = Hold {
        main: v(0.12, 0.8, 0.29),
        bat: v(0.62, -0.6, 0.12),
        ..EASY
    };
    let mut last_swing = first.release - 3.0;
    for p in &mine {
        let (t, c) = (p.release, p.caught);
        // The bat goes round and round a little.
        let mut at = last_swing + 1.3;
        let mut side = 1.0;
        while at < t - 1.0 {
            w.hold(Hold {
                main: up.main + v(0.02 * side, 0.02, 0.0),
                bat: up.bat + v(0.16 * side, 0.0, 0.14 * side),
                ..up.later(at)
            });
            at += 0.42;
            side = -side;
        }
        last_swing = c + 0.6;
        w.hold(up.later(t - 0.6));
        // A short stride toward the ball.
        let front = v(0.0, 0.0, -0.44);
        let load = Hold {
            main: v(0.1, 1.16, 0.37),
            turn: 0.12,
            tilt: 0.05,
            ..up
        };
        w.step(
            [t - 0.35, c + 1.0],
            0.0,
            AT_BAT,
            &[
                (0, [t - 0.35, t + 0.12], front, -0.35, None),
                (0, [c + 0.7, c + 1.0], front, 0.0, None),
            ],
        );
        w.hold(load.later(t + 0.05));
        let Some(bat_m) = p.swing else {
            // They let it go by, and look after it.
            w.hold(load.later(c + 0.1));
            w.hold(up.later(c + 0.7));
            continue;
        };
        // For a low ball the hands stay up and the bat points down to it.
        let low = bat_m / who.size();
        let high = low.max(HANDS_M);
        let down = (low - high) / SWEET_M;
        let swing = Hold {
            knees: 0.18,
            drop: 0.17,
            ..up
        };
        let holds = [
            load.later(c - 0.25),
            Hold {
                main: v(0.24, high + 0.12, 0.26),
                bat: v(-0.25, 0.12 + 0.5 * down, 0.96),
                turn: -0.15,
                ..swing.later(c - 0.13)
            },
            // Across the plate as the ball is there.
            Hold {
                main: v(0.42, high, -0.02),
                bat: v(1.0, down, 0.0),
                turn: -0.75,
                tilt: 0.12,
                ..swing.later(c - 0.035)
            },
            Hold {
                main: v(0.34, high + 0.1, -0.28),
                bat: v(0.2, 0.14, -0.97),
                turn: -1.15,
                tilt: 0.12,
                ..swing.later(c + 0.055)
            },
            Hold {
                main: v(0.08, 1.24, -0.36),
                bat: v(-0.8, 0.25, -0.5),
                turn: -1.4,
                tilt: 0.06,
                ..swing.later(c + 0.17)
            },
            Hold {
                main: v(0.04, 1.3, -0.34),
                bat: v(-0.75, 0.3, 0.3),
                turn: -1.35,
                ..swing.later(c + 0.34)
            },
            Hold {
                main: v(0.24, 1.0, -0.05),
                bat: v(-0.15, 0.95, 0.3),
                turn: -0.5,
                ..up.later(c + 0.85)
            },
        ];
        for hold in holds {
            w.hold(hold);
        }
    }
    // Off to wait their turn, a bat's swing or two there, and back.
    let off = last.caught + OFF_S;
    w.hold(carries.later(off + 0.5));
    w.hold(carries.later(off + long - 0.4));
    w.walk([off, off + long], (waits, out), [0.17, 0.12], true);
    let again = first.release + period - 1.0 - 1.3 - long;
    let mut idle = off + long + 0.4;
    w.hold(rests.later(idle));
    while idle + 4.6 < again {
        idle += between(who.seed, idle as u64, [1.0, 1.8]);
        w.hold(rests.later(idle));
        let slow = Hold {
            grip: 1.0,
            drop: 0.08,
            ..up
        };
        let swung = [
            slow.later(idle + 0.6),
            Hold {
                main: v(0.44, 0.92, 0.0),
                bat: v(1.0, -0.12, 0.1),
                turn: -0.6,
                ..slow.later(idle + 1.0)
            },
            Hold {
                main: v(0.1, 1.2, -0.34),
                bat: v(-0.6, 0.3, -0.7),
                turn: -1.1,
                ..slow.later(idle + 1.35)
            },
            Hold {
                main: v(0.3, 1.05, 0.0),
                bat: v(-0.1, 0.95, 0.25),
                turn: -0.3,
                ..slow.later(idle + 2.0)
            },
            rests.later(idle + 2.5),
        ];
        for hold in swung {
            w.hold(hold);
        }
        idle += 2.5;
    }
    w.hold(rests.later(again - 0.1));
    w.hold(carries.later(again + 0.5));
    w.hold(carries.later(again + long - 0.5));
    w.walk([again, again + long], (at, face), AT_BAT, true);
    w.done(period)
}

/// When the next batter is ready, after the third strike is caught (s), with walks so `far` (m).
pub(super) fn change_s(far: f32) -> f32 {
    OFF_S + FOLLOWS_S + walks_s(far)
}

/// A fielder at `at`, who faces home: down and a step in with every pitch, up again and back, and
/// in between hands on knees, a fist in the glove or a stroll.
pub(super) fn fielder(who: &Who, at: Vec2, pitches: &[Pitch], period: f32) -> Script {
    let home = (-at.y).atan2(-at.x);
    let feet = [0.22, 0.08];
    let toward = -at.normalize_or(Vec2::X);
    let lag = between(who.seed, 50, [-0.1, 0.25]);
    let in_with = |k: usize| toward * between(who.seed, 150 + k as u64, [0.35, 0.75]);
    // Where the round's last pitch, which is the one before the first, has brought them.
    let (begins_at, ready) = (at + in_with(pitches.len() - 1), [0.3, 0.12]);
    let mut w = Writer::new(who.build(), who.hand, begins_at, home, ready);
    for (k, p) in pitches.iter().enumerate() {
        let of = |salt: u64, ends| between(who.seed, 100 + 10 * k as u64 + salt, ends);
        let (t, c) = (p.release + lag, p.caught + lag);
        let mut put = |holds: &[Hold]| holds.iter().for_each(|h| w.hold(*h));
        put(&[
            READY.later(t - 0.15),
            Hold {
                drop: 0.27,
                ..READY.later(c + 0.1)
            },
            EASY.later(c + 0.95),
        ]);
        let next = p.next(pitches, k, period) + lag;
        let begins = next - 1.35;
        // What they do from when they are back until the next pitch.
        let (from, until) = (c + 2.7, begins);
        match of(1, [0.0, 3.0]) as u32 {
            0 => put(&[
                EASY.later(from),
                KNEES.later(from + 0.7),
                KNEES.later(until),
            ]),
            1 => {
                let glove = Hold {
                    main: v(0.33, 1.04, 0.06),
                    other: v(0.32, 1.02, -0.08),
                    fingers: v(0.4, 0.8, -0.1),
                    pocket: v(0.0, 0.2, 1.0),
                    ..TOGETHER
                };
                let fist = Hold {
                    main: v(0.27, 1.1, 0.26),
                    ..glove
                };
                put(&[EASY.later(from)]);
                let mut at = from + 0.5;
                for _ in 0..3 {
                    if at + 0.5 < until {
                        put(&[fist.later(at), glove.later(at + 0.16)]);
                        at += 0.42;
                    }
                }
                put(&[EASY.later((at + 0.5).min(until))]);
            }
            _ => put(&[
                EASY.later(from),
                Hold {
                    turn: of(2, [-0.35, 0.35]),
                    ..EASY.later(from + 1.2)
                },
                EASY.later(until),
            ]),
        }
        let drift = Vec2::new(of(4, [-0.6, 0.6]), of(5, [-0.6, 0.6]));
        let last = k + 1 == pitches.len();
        let back = if last { at } else { at + drift };
        w.walk([c + 1.0, c + 2.6], (back, home), feet, false);
        w.walk(
            [begins, next - 0.2],
            (back + in_with(k), home),
            ready,
            false,
        );
    }
    w.done(period)
}
