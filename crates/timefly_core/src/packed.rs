//! The large data tables listed in `data/fetched_tables.txt`. Native builds compile them in
//! (`build.rs` deflates the JSON). The web build fetches them before the game starts and hands
//! them in through [`TableBatch::publish`], which keeps them out of the wasm: GitHub Pages serves at most
//! 100 MB per file, and a table can change without the wasm changing, so returning players
//! download only what changed. Read a table with [`packed_text!`] or [`packed_bytes!`].

/// A fetched table: its path under `data/`, its size and its SHA-256 (hex).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Table {
    pub path: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/tables.rs"));

/// The tables the web build fetches before the game starts, in `data/fetched_tables.txt`'s
/// order.
pub fn fetched_tables() -> &'static [Table] {
    TABLES
}

/// Why a fetched table was refused.
#[derive(Debug, PartialEq, Eq)]
pub enum InstallError {
    /// Not in `data/fetched_tables.txt`.
    Unknown(String),
    /// Publishing an incomplete batch names its first missing table.
    Missing(&'static str),
    /// Its size or hash isn't the one this build was made with: a different deploy's table.
    Mismatch { path: String },
}

impl std::fmt::Display for InstallError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Missing(path) => write!(f, "missing table {path}"),
            Self::Unknown(path) => write!(f, "{path} is not a fetched table"),
            Self::Mismatch { path } => write!(f, "{path} is not the version this build expects"),
        }
    }
}

impl std::error::Error for InstallError {}

/// Published once for this build, indexed in manifest order.
static INSTALLED: std::sync::OnceLock<InstalledTables> = std::sync::OnceLock::new();

/// Proof that every table in this build's manifest has been verified and published.
#[derive(Debug)]
pub struct InstalledTables(Vec<Vec<u8>>);

impl InstalledTables {
    pub fn get(&self, path: &str) -> Option<&[u8]> {
        index_of(path).map(|k| self.0[k].as_slice())
    }
}

/// One loader's unpublished tables. Failed and concurrent attempts are isolated.
pub struct TableBatch(Vec<Option<Vec<u8>>>);

impl Default for TableBatch {
    fn default() -> Self {
        Self((0..TABLES.len()).map(|_| None).collect())
    }
}

fn index_of(path: &str) -> Option<usize> {
    TABLES.iter().position(|t| t.path == path)
}

impl TableBatch {
    /// Accept only the bytes pinned for this path by the build.
    pub fn insert(&mut self, path: &str, bytes: Vec<u8>) -> Result<(), InstallError> {
        let k = index_of(path).ok_or_else(|| InstallError::Unknown(path.to_owned()))?;
        let table = TABLES[k];
        if bytes.len() as u64 != table.bytes || crate::sha256::sha256_hex(&bytes) != table.sha256 {
            return Err(InstallError::Mismatch {
                path: path.to_owned(),
            });
        }
        self.0[k] = Some(bytes);
        Ok(())
    }

    /// A repeated successful load reuses the identical set already published.
    pub fn publish(self) -> Result<&'static InstalledTables, InstallError> {
        let tables = self
            .0
            .into_iter()
            .zip(TABLES)
            .map(|(slot, table)| slot.ok_or(InstallError::Missing(table.path)))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(INSTALLED.get_or_init(|| InstalledTables(tables)))
    }
}

/// A complete set is available only after successful publication.
pub fn installed_tables() -> Option<&'static InstalledTables> {
    INSTALLED.get()
}

/// Inflates a table that `build.rs` deflated.
pub fn inflate_text(packed: &[u8]) -> String {
    let bytes = miniz_oxide::inflate::decompress_to_vec(packed).expect("a packed table inflates");
    String::from_utf8(bytes).expect("a packed table is UTF-8")
}

/// The bytes of the binary table `data/<table>` (one in `data/fetched_tables.txt`).
#[cfg(not(target_arch = "wasm32"))]
macro_rules! packed_bytes {
    ($table:literal) => {
        &include_bytes!(concat!(env!("OUT_DIR"), "/", $table, ".native"))[..]
    };
}
#[cfg(target_arch = "wasm32")]
macro_rules! packed_bytes {
    ($table:literal) => {{
        // Found once per call site: some callers, like the coast mask, read in a hot loop.
        static AT: std::sync::OnceLock<&'static [u8]> = std::sync::OnceLock::new();
        *AT.get_or_init(|| {
            $crate::packed::installed_tables()
                .and_then(|tables| tables.get($table))
                .expect("the web app starts with a complete table set")
        })
    }};
}
pub(crate) use packed_bytes;

/// The text of the JSON table `data/<table>` (one in `data/fetched_tables.txt`), inflated on
/// first use and kept.
#[cfg(not(target_arch = "wasm32"))]
macro_rules! packed_text {
    ($table:literal) => {{
        static TEXT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        TEXT.get_or_init(|| {
            $crate::packed::inflate_text(include_bytes!(concat!(
                env!("OUT_DIR"),
                "/",
                $table,
                ".native"
            )))
        })
        .as_str()
    }};
}
#[cfg(target_arch = "wasm32")]
macro_rules! packed_text {
    ($table:literal) => {{
        static AT: std::sync::OnceLock<&'static str> = std::sync::OnceLock::new();
        *AT.get_or_init(|| {
            std::str::from_utf8(
                $crate::packed::installed_tables()
                    .and_then(|tables| tables.get($table))
                    .expect("the web app starts with a complete table set"),
            )
            .expect("a fetched table is UTF-8")
        })
    }};
}
pub(crate) use packed_text;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_packed_table_reads_as_its_source() {
        assert_eq!(
            packed_text!("culture/chronology.json"),
            include_str!("../../../data/culture/chronology.json")
        );
        assert_eq!(
            packed_bytes!("hydrology/ridged_steps.bin"),
            include_bytes!("../../../data/hydrology/ridged_steps.bin")
        );
    }

    #[test]
    fn a_packed_table_is_inflated_once() {
        let first: *const str = packed_text_of_regions();
        assert!(std::ptr::eq(first, packed_text_of_regions()));
    }

    fn packed_text_of_regions() -> &'static str {
        packed_text!("culture/regions.json")
    }

    #[test]
    fn the_list_names_each_table_once_with_its_size() {
        for (k, t) in TABLES.iter().enumerate() {
            assert_eq!(index_of(t.path), Some(k), "{} listed twice", t.path);
            let on_disk = std::fs::metadata(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../data")
                    .join(t.path),
            )
            .unwrap();
            assert_eq!(on_disk.len(), t.bytes, "{}", t.path);
        }
        assert!(
            TABLES
                .iter()
                .any(|t| t.path == "hydrology/rivers_hybrid.json")
        );
    }

    #[test]
    fn install_takes_only_this_builds_tables() {
        let mut batch = TableBatch::default();
        let path = "culture/chronology.json";
        let good = include_bytes!("../../../data/culture/chronology.json").to_vec();
        let mut stale = good.clone();
        stale[0] ^= 1;
        assert_eq!(
            batch.insert(path, stale),
            Err(InstallError::Mismatch {
                path: path.to_owned()
            })
        );
        assert_eq!(
            batch.insert(path, good[1..].to_vec()),
            Err(InstallError::Mismatch {
                path: path.to_owned()
            })
        );
        assert_eq!(
            batch.insert("culture/nowhere.json", good.clone()),
            Err(InstallError::Unknown("culture/nowhere.json".to_owned()))
        );
        assert_eq!(batch.insert(path, good.clone()), Ok(()));
        assert!(matches!(batch.publish(), Err(InstallError::Missing(_))));
    }
}
