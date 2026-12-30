//! Eras' passes worked out ahead: the site ships each stop's [`EraHydrology`] as this build makes
//! it, so a phone needn't spend its first descent on the pass (about 13 s of one desktop core).
//!
//! `cargo run --release -p timefly_worldgen --example ready_rivers` writes the files, one per stop, and
//! the site's build compresses them (zstd, about 1.4 MB each). They lie in a folder named after
//! [`generation_digest`](crate::generation_digest), so a build of the game never reads those of
//! another site: where its own are missing, the pass runs as it always did. The site's build keeps
//! the files, and puts an earlier build's in the folder while all that the pass reads is the same
//! (`packaging/rivers_key.py`): code the pass comes to depend on must be in reach of that key.

use std::io::{Cursor, Read};

use ruzstd::decoding::{FrameDecoder, StreamingDecoder};
use timefly_core::deep_time::YearsBp;
use timefly_core::hydrology::EraHydrology;
use timefly_core::region::grid_codec::GridDecodeError;
use timefly_core::work::Checkpoint;

use crate::pass::HydroInputs;

/// Bytes opened between checkpoints: about 0.4 ms of a desktop core.
const OPEN_STEP_BYTES: usize = 1 << 16;
/// More than any packed era's bytes (3 MB): a broken file's size is not believed past it.
const ERA_MAX_BYTES: u64 = 1 << 25;
/// The first bytes of a zstd file.
const ZSTD_MAGIC: [u8; 4] = [0x28, 0xb5, 0x2f, 0xfd];

/// The folder of this build's files, relative to the asset root.
pub fn folder() -> String {
    format!("data/rivers/{}", &crate::generation_digest()[..16])
}

/// The name of the file of the stop at `age`.
pub fn file_name(age: YearsBp) -> String {
    format!("{}.era.zst", age.0)
}

/// Why a shipped era can't be used.
#[derive(Debug)]
pub enum ReadyError {
    Compression(std::io::Error),
    Era(GridDecodeError),
    /// It is another age's, or on another lattice.
    Other {
        age: YearsBp,
        n: u32,
    },
}

impl std::fmt::Display for ReadyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ReadyError::Compression(e) => write!(f, "{e}"),
            ReadyError::Era(e) => write!(f, "{e}"),
            ReadyError::Other { age, n } => {
                write!(f, "it holds {} years ago on a lattice of {n} a face", age.0)
            }
        }
    }
}

impl std::error::Error for ReadyError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ReadyError::Compression(e) => Some(e),
            ReadyError::Era(e) => Some(e),
            ReadyError::Other { .. } => None,
        }
    }
}

/// The era in `file`, which must be the one `inputs` ask for: a shipped file, compressed and
/// [packed](EraHydrology::pack), or an era's plain bytes as a browser saves one it worked out.
pub async fn open(
    file: &[u8],
    inputs: &HydroInputs,
    checkpoint: &mut impl Checkpoint,
) -> Result<EraHydrology, ReadyError> {
    let era = if file.starts_with(&ZSTD_MAGIC) {
        let packed = decompress(file, checkpoint).await?;
        EraHydrology::unpack_sliced(&packed, checkpoint).await
    } else {
        EraHydrology::from_bytes(file)
    };
    let era = era.map_err(ReadyError::Era)?;
    if era.age != inputs.age || era.lattice != inputs.lattice().0 {
        return Err(ReadyError::Other {
            age: era.age,
            n: era.lattice.n,
        });
    }
    Ok(era)
}

async fn decompress(file: &[u8], checkpoint: &mut impl Checkpoint) -> Result<Vec<u8>, ReadyError> {
    let broken = |e| ReadyError::Compression(std::io::Error::other(e));
    let mut frame: StreamingDecoder<_, FrameDecoder> =
        StreamingDecoder::new(Cursor::new(file)).map_err(broken)?;
    let size = frame.decoder.content_size().min(ERA_MAX_BYTES);
    let mut bytes = Vec::with_capacity(size as usize);
    while (&mut frame)
        .take(OPEN_STEP_BYTES as u64)
        .read_to_end(&mut bytes)
        .map_err(ReadyError::Compression)?
        > 0
    {
        checkpoint.checkpoint().await;
    }
    Ok(bytes)
}
