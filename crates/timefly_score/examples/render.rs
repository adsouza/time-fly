//! Plays a piece, the globe's if none is named, into a WAV file, faster than it would be heard:
//!
//! ```sh
//! cargo run --release -p timefly_score --example render out.wav [score.mid] [--only=CHANNEL]
//! ```
use std::collections::HashMap;
use std::io::Write;
use std::path::Path;
use std::sync::Arc;

use kira::sound::static_sound::StaticSoundData;
use timefly_score::bank::{self, Bank, Recording};
use timefly_score::player::{Player, RING_S};
use timefly_score::score::{DEEP_TIME, Score};

const RATE: u32 = 44_100;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (flags, paths): (Vec<_>, Vec<_>) =
        std::env::args().skip(1).partition(|a| a.starts_with("--"));
    let out = paths
        .first()
        .ok_or("where to? render out.wav [score.mid]")?;
    let midi = match paths.get(1) {
        Some(path) => std::fs::read(path)?,
        None => DEEP_TIME.to_vec(),
    };
    let mut score = Score::parse(&midi)?;
    if let Some(only) = flags.iter().find_map(|f| f.strip_prefix("--only=")) {
        let only: u8 = only.parse()?;
        score.events.retain(|e| e.channel == only);
    }
    // A piece that goes round is played twice, to hear its seam.
    let seconds = score.again_s.map_or(score.length_s, |s| 2.0 * s) + RING_S;
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../timefly/assets/sounds/score");
    let mut sounds = HashMap::new();
    for file in bank::files(&score) {
        let sound =
            StaticSoundData::from_file(folder.join(&file)).map_err(|e| format!("{file}: {e}"))?;
        let samples = sound.frames.iter().map(|f| 0.5 * (f.left + f.right));
        sounds.insert(file, Recording::new(samples, sound.sample_rate));
    }
    let bank = Bank::load(|file| sounds.remove(file));
    let goes_round = score.again_s.is_some();
    let mut player = Player::new(Arc::new(score), bank, RATE);
    let mut sound = vec![[0.0; 2]; (seconds * f64::from(RATE)) as usize];
    let started = std::time::Instant::now();
    let ending = (RING_S * f64::from(RATE)) as usize;
    let started_ending = sound.len() - ending;
    let (playing, stopping) = sound.split_at_mut(started_ending);
    player.fill(playing, true);
    player.fill(stopping, !goes_round);
    let took = started.elapsed().as_secs_f64();
    println!("{seconds:.1} s of music in {took:.2} s");

    let mut file = std::io::BufWriter::new(std::fs::File::create(out)?);
    let bytes = sound.len() as u32 * 4;
    file.write_all(b"RIFF")?;
    file.write_all(&(36 + bytes).to_le_bytes())?;
    file.write_all(b"WAVEfmt ")?;
    file.write_all(&16u32.to_le_bytes())?;
    file.write_all(&1u16.to_le_bytes())?;
    file.write_all(&2u16.to_le_bytes())?;
    file.write_all(&RATE.to_le_bytes())?;
    file.write_all(&(RATE * 4).to_le_bytes())?;
    file.write_all(&4u16.to_le_bytes())?;
    file.write_all(&16u16.to_le_bytes())?;
    file.write_all(b"data")?;
    file.write_all(&bytes.to_le_bytes())?;
    for x in sound.iter().flatten() {
        file.write_all(&((x * 32767.0).round() as i16).to_le_bytes())?;
    }
    Ok(())
}
