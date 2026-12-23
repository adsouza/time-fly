//! The mix's rules, as pure functions: the player's volume, how loud a bump is, and where in
//! the stereo field a sound sits.
use bevy::math::Vec3;

/// Volume steps from silent (0) to full (10).
pub const VOLUME_STEPS: u8 = 10;

/// The player's sound settings (sound plan D6): on at a moderate volume until changed, and
/// remembered between launches.
#[derive(bevy::prelude::Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SoundSettings {
    /// 0 to [`VOLUME_STEPS`].
    pub volume: u8,
    pub muted: bool,
    /// Whether the ambient beds (wind, water, the land's life, towns: `super::beds`) and the
    /// music (`super::music`) play. The other sounds play either way.
    pub ambient: bool,
}

impl Default for SoundSettings {
    fn default() -> Self {
        Self {
            volume: 7,
            muted: false,
            ambient: true,
        }
    }
}

/// A key's change to the settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundKey {
    /// `M`: mute, or unmute.
    ToggleMute,
    /// `=`: one step louder (and unmuted).
    Louder,
    /// `-`: one step quieter.
    Quieter,
    /// `N` (for noise): the ambient beds and the music off, or on again.
    ToggleAmbient,
}

impl SoundSettings {
    /// The settings after `key`. Turning the volume up unmutes, as on a phone; turning it down
    /// while muted leaves it muted.
    pub fn after(self, key: SoundKey) -> Self {
        match key {
            SoundKey::ToggleMute => Self {
                muted: !self.muted,
                ..self
            },
            SoundKey::Louder => Self {
                volume: (self.volume + 1).min(VOLUME_STEPS),
                muted: false,
                ..self
            },
            SoundKey::Quieter => Self {
                volume: self.volume.saturating_sub(1),
                ..self
            },
            SoundKey::ToggleAmbient => Self {
                ambient: !self.ambient,
                ..self
            },
        }
    }

    /// The gain every channel plays at (dB). The steps follow a square law, which sounds
    /// roughly even from step to step; silence is Kira's floor.
    pub fn gain_db(self) -> f32 {
        if self.muted || self.volume == 0 {
            return SILENCE_DB;
        }
        amplitude_db((f32::from(self.volume) / f32::from(VOLUME_STEPS)).powi(2))
    }

    /// Whether anything at all is heard at this level.
    pub fn audible(self) -> bool {
        self.volume > 0 && !self.muted
    }

    /// What the HUD shows for a moment after a key: "Sound 70%" or "Sound off".
    pub fn label(self) -> String {
        if self.muted || self.volume == 0 {
            "Sound off".into()
        } else {
            format!("Sound {}%", u32::from(self.volume) * 10)
        }
    }

    /// What the HUD shows after `N`: "Ambient sound off" or "Ambient sound on".
    pub fn ambient_label(self) -> &'static str {
        if self.ambient {
            "Ambient sound on"
        } else {
            "Ambient sound off"
        }
    }

    /// What the HUD shows for a change from `before`: the ambient beds' state when only they
    /// changed, else the level.
    pub fn change_label(self, before: Option<Self>) -> String {
        match before {
            Some(b)
                if b.ambient != self.ambient
                    && b.volume == self.volume
                    && b.muted == self.muted =>
            {
                self.ambient_label().into()
            }
            _ => self.label(),
        }
    }
}

/// The settings file's level, held to the volume steps.
impl From<crate::settings::SoundLevel> for SoundSettings {
    fn from(level: crate::settings::SoundLevel) -> Self {
        Self {
            volume: level.volume.min(VOLUME_STEPS),
            muted: level.muted,
            ambient: level.ambient,
        }
    }
}

impl From<SoundSettings> for crate::settings::SoundLevel {
    fn from(s: SoundSettings) -> Self {
        Self {
            volume: s.volume,
            muted: s.muted,
            ambient: s.ambient,
            ..Self::default()
        }
    }
}

/// Kira's silence (dB): anything at or below it is not heard.
pub const SILENCE_DB: f32 = -60.0;

/// An amplitude ratio in decibels, floored at [`SILENCE_DB`].
pub fn amplitude_db(amplitude: f32) -> f32 {
    if amplitude <= 0.0 {
        return SILENCE_DB;
    }
    (20.0 * amplitude.log10()).max(SILENCE_DB)
}

/// How loud a bump is (dB) for the speed the fly hit with: from a gentle touch at the bounce
/// threshold (about 0.5 m/s, −18 dB) to full at 4 m/s and over.
pub fn bump_gain_db(speed_mps: f32) -> f32 {
    let t = ((speed_mps - 0.5) / 3.5).clamp(0.0, 1.0);
    -18.0 * (1.0 - t * (2.0 - t))
}

/// Where a sound sits left to right (−1 to 1) when it comes from `toward`, a direction from
/// the listener, heard by a listener whose right is `right`. Held off the hard edges (±0.8),
/// so nothing sounds as if it is inside one ear.
pub fn pan(toward: Vec3, right: Vec3) -> f32 {
    let Some(dir) = toward.try_normalize() else {
        return 0.0;
    };
    0.8 * dir.dot(right.normalize_or_zero()).clamp(-1.0, 1.0)
}

/// How loud a source is at `distance_m` (dB, relative to its level close by), or `None` past
/// its reach: full within a twentieth of the reach, then 6 dB quieter for each doubling of the
/// distance (as sound spreads in the open), and fading to silence over the last quarter.
pub fn distance_db(distance_m: f32, reach_m: f32) -> Option<f32> {
    // A NaN distance is out of hearing too.
    if distance_m.is_nan() || distance_m >= reach_m {
        return None;
    }
    let near = reach_m / 20.0;
    let spread = -20.0 * (distance_m.max(near) / near).log10();
    let edge = ((reach_m - distance_m) / (0.25 * reach_m)).min(1.0);
    Some((spread + amplitude_db(edge)).max(SILENCE_DB))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_change_the_settings() {
        let s = SoundSettings::default();
        assert_eq!(s.volume, 7);
        assert!(s.after(SoundKey::ToggleMute).muted);
        assert!(
            !s.after(SoundKey::ToggleMute)
                .after(SoundKey::ToggleMute)
                .muted
        );
        assert_eq!(s.after(SoundKey::Louder).volume, 8);
        assert_eq!(s.after(SoundKey::Quieter).volume, 6);
        let full = SoundSettings {
            volume: VOLUME_STEPS,
            muted: false,
            ambient: true,
        };
        assert_eq!(full.after(SoundKey::Louder), full);
        let none = SoundSettings {
            volume: 0,
            muted: false,
            ambient: true,
        };
        assert_eq!(none.after(SoundKey::Quieter), none);
        // Louder unmutes; quieter keeps the mute.
        let muted = s.after(SoundKey::ToggleMute);
        assert!(!muted.after(SoundKey::Louder).muted);
        assert!(muted.after(SoundKey::Quieter).muted);
        // N turns the ambient beds off and on, and touches nothing else.
        let quiet = s.after(SoundKey::ToggleAmbient);
        assert_eq!(
            quiet,
            SoundSettings {
                ambient: false,
                ..s
            }
        );
        assert_eq!(quiet.after(SoundKey::ToggleAmbient), s);
        // The level keys keep the beds as they are.
        for key in [SoundKey::ToggleMute, SoundKey::Louder, SoundKey::Quieter] {
            assert!(!quiet.after(key).ambient, "{key:?}");
        }
    }

    #[test]
    fn the_hud_names_what_changed() {
        let s = SoundSettings::default();
        let quiet = s.after(SoundKey::ToggleAmbient);
        assert_eq!(quiet.change_label(Some(s)), "Ambient sound off");
        assert_eq!(s.change_label(Some(quiet)), "Ambient sound on");
        assert_eq!(s.after(SoundKey::Louder).change_label(Some(s)), "Sound 80%");
        // A key at a limit changes nothing: the level shows.
        assert_eq!(s.change_label(Some(s)), "Sound 70%");
        assert_eq!(quiet.change_label(None), "Sound 70%");
    }

    #[test]
    fn gain_rises_with_each_step_and_mute_is_silent() {
        let at = |volume| SoundSettings {
            volume,
            muted: false,
            ambient: true,
        };
        assert_eq!(at(0).gain_db(), SILENCE_DB);
        assert_eq!(at(10).gain_db(), 0.0);
        for v in 1..=VOLUME_STEPS {
            assert!(at(v).gain_db() > at(v - 1).gain_db());
        }
        let muted = SoundSettings {
            volume: 10,
            muted: true,
            ambient: true,
        };
        assert_eq!(muted.gain_db(), SILENCE_DB);
        assert_eq!(muted.label(), "Sound off");
        assert!(at(1).audible() && !at(0).audible() && !muted.audible());
        assert_eq!(at(7).label(), "Sound 70%");
    }

    #[test]
    fn the_settings_file_keeps_the_level_within_the_steps() {
        use crate::settings::SoundLevel;
        let s = SoundSettings {
            volume: 3,
            muted: true,
            ambient: true,
        };
        assert_eq!(SoundSettings::from(SoundLevel::from(s)), s);
        assert_eq!(
            SoundSettings::from(SoundLevel::default()),
            SoundSettings::default()
        );
        let loud = SoundLevel {
            volume: 99,
            muted: false,
            ambient: false,
            ..SoundLevel::default()
        };
        let loud = SoundSettings::from(loud);
        assert_eq!(loud.volume, VOLUME_STEPS);
        assert!(!loud.ambient);
    }

    #[test]
    fn harder_bumps_are_louder() {
        assert_eq!(bump_gain_db(0.5), -18.0);
        assert_eq!(bump_gain_db(4.0), 0.0);
        assert_eq!(bump_gain_db(9.0), 0.0);
        assert!(bump_gain_db(1.0) < bump_gain_db(2.0));
    }

    #[test]
    fn sound_fades_with_distance_and_stops_at_its_reach() {
        assert_eq!(distance_db(0.0, 100.0), Some(0.0));
        assert_eq!(distance_db(5.0, 100.0), Some(0.0));
        let ten = distance_db(10.0, 100.0).unwrap();
        assert!((ten + 6.02).abs() < 0.01, "{ten}");
        let mut last = 0.0;
        for d in 6..100 {
            let db = distance_db(d as f32, 100.0).unwrap();
            assert!(db < last, "{d}: {db}");
            last = db;
        }
        assert_eq!(distance_db(100.0, 100.0), None);
        assert_eq!(distance_db(f32::NAN, 100.0), None);
    }

    #[test]
    fn sounds_pan_toward_their_side() {
        let right = Vec3::X;
        assert_eq!(pan(Vec3::X, right), 0.8);
        assert_eq!(pan(-Vec3::X, right), -0.8);
        assert_eq!(pan(Vec3::NEG_Z, right), 0.0);
        assert_eq!(pan(Vec3::ZERO, right), 0.0);
        assert!(pan(Vec3::new(1.0, 0.0, -1.0), right) > 0.0);
    }
}
