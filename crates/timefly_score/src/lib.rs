//! The game's music, "Deep Time" over the globe, a piece for each stretch of the last hundred
//! thousand years there, and a short piece for each part of the world in the clouds, and the small orchestra that plays it.
//!
//! The pieces are kept as notes, not as recordings: `data/deep_time.mid`, `data/ages/*.mid`
//! and `data/clouds/*.mid` are General MIDI files (written by `tools/music/compose.py`,
//! `compose_ages.py` and `compose_clouds.py`, and open to any notation program), and the game performs them as they are heard.
//!
//! - [`score`] reads the MIDI file into timed events.
//! - [`ages`] and [`clouds`] have the pieces for the globe's years and for the clouds, by name.
//! - [`bank`] holds the instruments: short recordings of single notes (`data/instruments.json`
//!   lists them; the game loads the files), each played a few keys up or down.
//! - [`synth`] turns events into sound, a block at a time: the voices, their tone and loudness,
//!   and the hall round them ([`reverb`]).
//! - [`player`] runs the piece: it fades in, plays, rests and starts over; it fades out when told
//!   to stop, and takes up again from the start of the section it had reached. A piece for
//!   an age or a cloud goes straight round instead of resting.
//!
//! Nothing here allocates while playing, so [`player::Player::fill`] may run on the audio thread.
//! To hear it without the game: `cargo run --release -p timefly_score --example render out.wav`.
pub mod ages;
pub mod bank;
#[cfg(test)]
mod check;
pub mod clouds;
pub mod player;
pub mod reverb;
pub mod score;
pub mod synth;
