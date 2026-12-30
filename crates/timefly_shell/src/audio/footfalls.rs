//! The footsteps of the big animals ([`Footfall`]), made in code: a thud that is deeper, longer and
//! louder the more weight comes down, with what the foot adds: a hoof's clop, the scuff of a paw,
//! the scrape of claws, and a splash where it treads in water. Whoever moves the animals sends one
//! as each foot lands.
//!
//! A thud is made the first time it is needed and kept ([`StepBank`]): one for each kind of foot
//! at each of a few weights, played a little faster or slower for those between.
use std::collections::HashMap;
use std::f32::consts::TAU;

use bevy::math::DVec3;
use bevy::prelude::*;
use bevy_kira_audio::prelude::{AudioChannel, AudioControl, AudioSource};

use super::Effects;
use super::place::{Listener, listener};
use super::synth::{Noise, SAMPLE_RATE, bubbles, mix_in, normalise, rush};
use crate::scene::{PlantView, RegionCamera};

/// What comes down.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tread {
    /// The broad foot of a leg like a pillar.
    Pillar,
    Hoof,
    /// A soft sole or paw.
    Pad,
    /// Long toes with claws.
    Claw,
}

impl Tread {
    pub const ALL: [Tread; 4] = [Tread::Pillar, Tread::Hoof, Tread::Pad, Tread::Claw];
}

/// A foot of a big animal has come down at `at_m` (region-local metres). Heard as a
/// [`super::SoundAt`] is.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct Footfall {
    pub at_m: DVec3,
    pub tread: Tread,
    /// The weight that comes down (kg).
    pub load_kg: f32,
    /// From 0, set down on the spot, to 1, at a steady walk.
    pub brisk: f32,
    /// Whether it treads in water.
    pub wet: bool,
}

/// The heaviest tread (kg), a big sauropod's: the loudest, and how far (m) it is heard.
const HEAVIEST_KG: f32 = 10_000.0;
const HEAVIEST_REACH_M: f32 = 260.0;
/// How much quieter (dB) a tenth of the weight is.
const DB_PER_TENTH: f32 = 5.0;
/// How much quieter (dB) than a foot at a steady walk one is that is set down on the spot.
const SHIFTED_DB: f32 = -7.0;
/// Steps quieter than this (dB) are left out.
const QUIETEST_DB: f32 = -48.0;
/// At most this many steps sound at once, the loudest of a frame first: a herd is a patter
/// anyway, and in the browser each costs time on the page's own thread.
const MOST_AT_ONCE: usize = 10;

impl Footfall {
    /// How loud it is close by (dB).
    pub fn level_db(&self) -> f32 {
        let weight = DB_PER_TENTH * (self.load_kg.max(1.0) / HEAVIEST_KG).log10();
        let foot = match self.tread {
            Tread::Pillar | Tread::Hoof => 0.0,
            Tread::Claw => -1.0,
            Tread::Pad => -3.0,
        };
        weight.min(0.0) + foot + SHIFTED_DB * (1.0 - self.brisk.clamp(0.0, 1.0))
    }

    /// How far off (m) it is heard.
    pub fn reach_m(&self) -> f32 {
        HEAVIEST_REACH_M * (self.load_kg.max(1.0) / HEAVIEST_KG).cbrt().min(1.0)
    }
}

/// The weights that treads are made for: this one (kg), and each so many times the last.
const LIGHTEST_KG: f32 = 20.0;
const WEIGHTS_APART: f32 = 4.0;
const WEIGHTS: u32 = 5;
/// The same tread sounds a little different each time.
const VARIANTS: u32 = 3;
/// How a thud's pitch goes with the weight.
const PITCH_BY_WEIGHT: f32 = -0.22;

/// Which of the weights is nearest `load_kg`.
fn weight_of(load_kg: f32) -> u32 {
    let steps = (load_kg.max(1.0) / LIGHTEST_KG).log(WEIGHTS_APART).round();
    (steps.max(0.0) as u32).min(WEIGHTS - 1)
}

fn weight_kg(weight: u32) -> f32 {
    LIGHTEST_KG * WEIGHTS_APART.powi(weight as i32)
}

/// How much faster than it was made a thud for the weight nearest `load_kg` is played.
fn rate(load_kg: f32) -> f32 {
    let off = load_kg.max(1.0) / weight_kg(weight_of(load_kg));
    off.powf(PITCH_BY_WEIGHT).clamp(0.75, 1.35)
}

/// What a kind of foot adds to the thud.
struct Foot {
    /// How long the ground takes to give (s).
    attack_s: f32,
    thud: f32,
    /// The slap of the sole on the ground.
    slap: f32,
    slap_hz: f32,
    /// The clop of a hoof or the tap of claws, and its pitch (Hz) under 150 kg.
    clop: f32,
    clop_hz: f32,
    /// Grit and dry leaves underfoot.
    scuff: f32,
}

fn foot(tread: Tread) -> Foot {
    match tread {
        Tread::Pillar => Foot {
            attack_s: 0.005,
            thud: 1.0,
            slap: 0.9,
            slap_hz: 420.0,
            clop: 0.0,
            clop_hz: 1.0,
            scuff: 0.10,
        },
        Tread::Hoof => Foot {
            attack_s: 0.0015,
            thud: 0.75,
            slap: 0.7,
            slap_hz: 900.0,
            clop: 0.38,
            clop_hz: 430.0,
            scuff: 0.08,
        },
        Tread::Pad => Foot {
            attack_s: 0.009,
            thud: 0.7,
            slap: 1.0,
            slap_hz: 330.0,
            clop: 0.0,
            clop_hz: 1.0,
            scuff: 0.13,
        },
        Tread::Claw => Foot {
            attack_s: 0.003,
            thud: 0.95,
            slap: 0.9,
            slap_hz: 600.0,
            clop: 0.10,
            clop_hz: 780.0,
            scuff: 0.22,
        },
    }
}

/// One tread under `load_kg` (mono, [`SAMPLE_RATE`], peak normalised to 0.9).
pub fn tread(tread: Tread, load_kg: f32, variant: u32) -> Vec<f32> {
    let foot = foot(tread);
    let mut noise = Noise::new(1 + variant + 7 * tread as u32 + 31 * load_kg as u32);
    let jitter = 1.0 + 0.06 * noise.next();
    let heavy = (load_kg / 50.0).max(0.2);
    // The ground's own thud, which starts higher and sinks as it gives.
    let hz = 125.0 * heavy.powf(PITCH_BY_WEIGHT) * jitter;
    let long_s = 0.034 * heavy.powf(0.28);
    let slap_s = 0.018 * heavy.powf(0.25);
    let clop_hz = foot.clop_hz * (load_kg / 150.0).max(1.0).powf(-0.2) * jitter;
    let scuff_s = 0.045 * heavy.powf(0.15);
    let dt = 1.0 / SAMPLE_RATE as f32;
    let low_pass = |hz: f32| 1.0 - (-TAU * hz * dt).exp();
    let slapped = low_pass(foot.slap_hz * heavy.powf(-0.1));
    let (bright, dull) = (low_pass(3_800.0), low_pass(900.0));
    let len = (long_s * 7.0).max(scuff_s * 6.0) * SAMPLE_RATE as f32;
    // The heavier it is, the more of the body's own knock over the thud, which would else be too
    // deep for a small loudspeaker.
    let knock = 0.45 * heavy.log10().max(0.0);
    let (mut phase, mut slap) = (0.0f32, [0.0f32; 2]);
    let (mut high, mut low, mut grain) = (0.0f32, 0.0f32, 0.0f32);
    let mut out: Vec<f32> = (0..len as usize)
        .map(|i| {
            let t = i as f32 * dt;
            phase = (phase + hz * (1.0 + 1.3 * (-t / (0.3 * long_s)).exp()) * dt).fract();
            // Driven hard, so that a small loudspeaker has overtones of the deepest to give.
            let thud = (2.6 * (TAU * phase).sin() * (-t / long_s).exp()).tanh();
            let knocks = (TAU * 3.7 * hz * t).sin() + 0.6 * (TAU * 6.1 * hz * t).sin();
            let thud = thud + knock * knocks * (-t / (0.55 * long_s)).exp();
            slap[0] += slapped * (noise.next() - slap[0]);
            slap[1] += slapped * (slap[0] - slap[1]);
            let slaps = 7.0 * slap[1] * (-t / slap_s).exp();
            let ring = (TAU * clop_hz * t).sin() * (-t / 0.016).exp()
                + 0.5 * (TAU * 2.31 * clop_hz * t).sin() * (-t / 0.009).exp();
            // Grit crackles rather than hisses: it comes in grains.
            if noise.next() > 0.985 {
                grain = 1.0;
            }
            grain *= 0.992;
            let hiss = noise.next();
            high += bright * (hiss - high);
            low += dull * (hiss - low);
            let scuffs = 2.2 * (high - low) * grain * (-t / scuff_s).exp();
            let all = foot.thud * thud + foot.slap * slaps + foot.clop * ring + foot.scuff * scuffs;
            all * (t / foot.attack_s).min(1.0)
        })
        .collect();
    settle(&mut out);
    out
}

/// A foot of an animal that treads with `load_kg` in shallow water (mono, [`SAMPLE_RATE`], peak
/// normalised to 0.9): the water thrown aside, and the bubbles it leaves.
pub fn splash(load_kg: f32, variant: u32) -> Vec<f32> {
    let heavy = (load_kg / 50.0).max(0.2);
    let seed = 400 + variant + 11 * load_kg as u32;
    let deeper = heavy.powf(-0.12);
    let long_s = 0.32 * heavy.powf(0.14);
    let mut out = rush(long_s, 1_900.0 * deeper, 480.0 * deeper, 0.14, seed);
    for (at_s, blip, level) in bubbles(7, 0.06, 0.9 * long_s, 420.0 * deeper, seed + 5) {
        mix_in(&mut out, &blip, at_s, 0.3 * level);
    }
    settle(&mut out);
    out
}

/// Fades the last 10 ms, so that it doesn't end on a click, and levels it.
fn settle(out: &mut [f32]) {
    let tail = (SAMPLE_RATE as usize / 100).min(out.len());
    for (k, s) in out.iter_mut().rev().take(tail).enumerate() {
        *s *= k as f32 / tail as f32;
    }
    normalise(out, 0.9);
}

/// What a sound of the bank is of: a tread, or a splash, at one of the weights.
type Kept = (Option<Tread>, u32, u32);

/// The treads made so far, and those that sound now.
#[derive(Resource, Default)]
pub(super) struct StepBank {
    made: HashMap<Kept, Handle<AudioSource>>,
    /// Until when each sounds (s).
    until_s: Vec<f64>,
    count: u32,
}

impl StepBank {
    /// The sound of `tread`, or of a splash without one, under `load_kg`, and how long it is (s).
    fn sound(
        &mut self,
        of: Option<Tread>,
        load_kg: f32,
        sources: &mut Assets<AudioSource>,
    ) -> Option<(Handle<AudioSource>, f64)> {
        let (weight, variant) = (weight_of(load_kg), self.count % VARIANTS);
        self.count = self.count.wrapping_add(1);
        let sound = self.made.entry((of, weight, variant)).or_insert_with(|| {
            let load = weight_kg(weight);
            let samples = match of {
                Some(foot) => tread(foot, load, variant),
                None => splash(load, variant),
            };
            sources.add(super::source_from(&samples))
        });
        let long_s = sources.get(&*sound)?.sound.duration().as_secs_f64();
        Some((sound.clone(), long_s))
    }

    /// How many more may start at `now_s`.
    fn room(&mut self, now_s: f64) -> usize {
        self.until_s.retain(|end| *end > now_s);
        MOST_AT_ONCE.saturating_sub(self.until_s.len())
    }
}

/// Those of `falls` that `ear` hears, the loudest `most`: each with its level (dB) and pan.
fn heard(
    falls: impl Iterator<Item = Footfall>,
    ear: &Listener,
    most: usize,
) -> Vec<(Footfall, f32, f32)> {
    let mut heard: Vec<_> = falls
        .filter_map(|fall| {
            let (db, pan) = ear.hears_to(fall.reach_m(), fall.at_m)?;
            let db = db + fall.level_db();
            (db > QUIETEST_DB).then_some((fall, db, pan))
        })
        .collect();
    heard.sort_by(|a, b| b.1.total_cmp(&a.1));
    heard.truncate(most);
    heard
}

pub(super) fn play(
    mut falls: MessageReader<Footfall>,
    view: Option<Res<PlantView>>,
    camera: Query<(&Camera, &GlobalTransform), With<RegionCamera>>,
    time: Res<Time<Real>>,
    mut sources: ResMut<Assets<AudioSource>>,
    mut bank: ResMut<StepBank>,
    effects: Res<AudioChannel<Effects>>,
) {
    if falls.is_empty() {
        return;
    }
    let Some(ear) = listener(view, camera) else {
        falls.clear();
        return;
    };
    let now_s = time.elapsed_secs_f64();
    let room = bank.room(now_s);
    for (fall, db, pan) in heard(falls.read().copied(), &ear, room) {
        // In water the thud is dull under the splash.
        let sounds = [
            (Some(fall.tread), if fall.wet { -8.0 } else { 0.0 }),
            (None, -12.0),
        ];
        let rate = f64::from(rate(fall.load_kg));
        for (of, under_db) in sounds.into_iter().take(1 + usize::from(fall.wet)) {
            let Some((sound, long_s)) = bank.sound(of, fall.load_kg, &mut sources) else {
                continue;
            };
            effects
                .play(sound)
                .with_volume(db + under_db)
                .with_panning(pan)
                .with_playback_rate(rate);
            bank.until_s.push(now_s + long_s / rate);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAUROPOD_KG: f32 = 10_000.0;
    const ELEPHANT_KG: f32 = 2_500.0;
    const ZEBRA_KG: f32 = 160.0;

    fn fall(tread: Tread, load_kg: f32) -> Footfall {
        Footfall {
            at_m: DVec3::ZERO,
            tread,
            load_kg,
            brisk: 1.0,
            wet: false,
        }
    }

    /// How strong `samples` are at `hz` and close to it.
    fn at_pitch(samples: &[f32], hz: f32) -> f32 {
        let (mut re, mut im) = (0.0, 0.0);
        for (i, s) in samples.iter().enumerate() {
            let turn = TAU * hz * i as f32 / SAMPLE_RATE as f32;
            re += s * turn.cos();
            im += s * turn.sin();
        }
        re.hypot(im)
    }

    /// The pitch (Hz) that is strongest in `samples`.
    fn pitch(samples: &[f32]) -> f32 {
        let pitches = (0..60).map(|k| 22.0 * 1.06f32.powi(k));
        let strength = |hz: f32| at_pitch(samples, hz);
        pitches
            .max_by(|a, b| strength(*a).total_cmp(&strength(*b)))
            .unwrap()
    }

    #[test]
    fn treads_and_splashes_are_clean_and_short() {
        let treads = Tread::ALL
            .into_iter()
            .flat_map(|t| (0..WEIGHTS).map(move |w| tread(t, weight_kg(w), w % VARIANTS)));
        let splashes = (0..WEIGHTS).map(|w| splash(weight_kg(w), w % VARIANTS));
        for s in treads.chain(splashes) {
            assert!(s.iter().all(|x| x.is_finite()));
            let peak = s.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!((peak - 0.9).abs() < 1e-4, "{peak}");
            assert!(s[0].abs() < 0.05 && s[s.len() - 1].abs() < 0.01);
            assert!((0.15..1.3).contains(&(s.len() as f32 / SAMPLE_RATE as f32)));
        }
    }

    #[test]
    fn a_heavier_tread_is_deeper_longer_louder_and_carries_farther() {
        for t in Tread::ALL {
            let steps = [ZEBRA_KG, ELEPHANT_KG, SAUROPOD_KG].map(|kg| tread(t, kg, 0));
            let [light, mid, heavy] = &steps;
            assert!(pitch(light) > 1.2 * pitch(mid), "{t:?}");
            assert!(pitch(mid) > 1.2 * pitch(heavy), "{t:?}");
            assert!(light.len() < mid.len() && mid.len() < heavy.len());
        }
        let of = |kg| fall(Tread::Pillar, kg);
        assert_eq!(of(SAUROPOD_KG).level_db(), 0.0);
        assert!(of(SAUROPOD_KG).level_db() > of(ELEPHANT_KG).level_db() + 3.0);
        assert!(of(ELEPHANT_KG).level_db() > of(ZEBRA_KG).level_db() + 5.0);
        assert!(of(SAUROPOD_KG).reach_m() > 1.5 * of(ELEPHANT_KG).reach_m());
        assert!((50.0..90.0).contains(&of(ZEBRA_KG).reach_m()));
    }

    /// The pitch goes on falling with the weight between those that treads are made for.
    #[test]
    fn the_pitch_has_no_steps_in_it() {
        let hz = |kg: f32| weight_kg(weight_of(kg)).powf(PITCH_BY_WEIGHT) * rate(kg);
        let mut kg = LIGHTEST_KG;
        while kg < SAUROPOD_KG {
            let next = kg * 1.1;
            assert!(hz(next) < hz(kg) && hz(next) > 0.95 * hz(kg), "{kg}");
            kg = next;
        }
    }

    #[test]
    fn paws_are_softer_than_hooves_and_a_shifted_foot_than_a_stride() {
        let of = |t| fall(t, ZEBRA_KG).level_db();
        assert!(of(Tread::Pad) < of(Tread::Hoof));
        let shifted = Footfall {
            brisk: 0.0,
            ..fall(Tread::Hoof, ZEBRA_KG)
        };
        assert!(shifted.level_db() < of(Tread::Hoof) - 5.0);
        // A hoof clops: it is brighter.
        let bright = |t| {
            let s = tread(t, ZEBRA_KG, 0);
            at_pitch(&s, 430.0) / at_pitch(&s, pitch(&s))
        };
        assert!(bright(Tread::Hoof) > 1.5 * bright(Tread::Pad));
    }

    #[test]
    fn of_a_herd_the_nearest_few_are_heard() {
        let ear = Listener::at(DVec3::ZERO);
        let herd = (1..40).map(|i| Footfall {
            at_m: DVec3::X * 3.0 * f64::from(i),
            ..fall(Tread::Hoof, ZEBRA_KG)
        });
        let heard = heard(herd.rev(), &ear, MOST_AT_ONCE);
        assert_eq!(heard.len(), MOST_AT_ONCE);
        assert_eq!(heard[0].0.at_m.x, 3.0);
        assert!(heard.windows(2).all(|w| w[0].1 >= w[1].1));
        let mut bank = StepBank {
            until_s: vec![5.0; MOST_AT_ONCE],
            ..StepBank::default()
        };
        assert_eq!(bank.room(4.0), 0);
        assert_eq!(bank.room(6.0), MOST_AT_ONCE);
    }

    #[test]
    fn a_tread_is_made_once_and_kept() {
        let mut bank = StepBank::default();
        let mut sources = Assets::<AudioSource>::default();
        for _ in 0..20 {
            let (_, long_s) = bank.sound(Some(Tread::Pad), 95.0, &mut sources).unwrap();
            assert!(long_s > 0.1);
        }
        assert_eq!(sources.len(), VARIANTS as usize);
        bank.sound(None, 95.0, &mut sources).unwrap();
        assert_eq!(sources.len(), VARIANTS as usize + 1);
    }
}
