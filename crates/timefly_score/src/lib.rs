//! "Deep Time", the music that plays over the globe, and the small orchestra that plays it.
//!
//! The piece is kept as notes, not as a recording: `data/deep_time.mid` is a General MIDI file
//! (written by `tools/music/compose.py`, and open to any notation program), and the game performs
//! it as it is heard.
//!
//! - [`score`] reads the MIDI file into timed events.
//! - [`bank`] holds the instruments: short recordings of single notes (`data/instruments.json`
//!   lists them; the game loads the files), each played a few keys up or down.
//! - [`synth`] turns events into sound, a block at a time: the voices, their tone and loudness,
//!   and the hall round them ([`reverb`]).
//! - [`player`] runs the piece: it fades in, plays, rests and starts over; it fades out when told
//!   to stop, and takes up again from the start of the section it had reached.
//!
//! Nothing here allocates while playing, so [`player::Player::fill`] may run on the audio thread.
//! To hear it without the game: `cargo run --release -p timefly_score --example render out.wav`.
pub mod bank;
pub mod player;
pub mod reverb;
pub mod score;
pub mod synth;
