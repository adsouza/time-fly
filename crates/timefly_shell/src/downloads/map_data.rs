//! Which version of each surveyed file and world table the game draws: its size, its SHA-256 and
//! where it can be downloaded for good.
//!
//! A build has its own versions compiled in ([`MapData::built`]). An installed game can take newer
//! ones from a [`List`] that was tried with its code (`updates::data`).
use super::Index;
use crate::region::tiles::FileEntry;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashSet},
    path::Path,
    sync::{LazyLock, OnceLock},
};
use timefly_core::{
    packed::{self, Table},
    sha256::sha256_hex,
};

/// Every commit of this repository and the data repository, file by file.
const REPOSITORIES: &str = match super::STAND_IN_REPOSITORIES {
    Some(stand_in) => stand_in,
    None => "https://raw.githubusercontent.com/adsouza",
};

/// A folder of `data/` that pins files kept in the data repository.
struct Compiled {
    folder: &'static str,
    packs: &'static str,
    revision: &'static str,
}

macro_rules! compiled {
    ($folder:literal) => {
        Compiled {
            folder: $folder,
            packs: include_str!(concat!("../../../../data/", $folder, "/packs.json")),
            revision: include_str!(concat!("../../../../data/", $folder, "/revision.txt")),
        }
    };
}

const RAILWAYS: &str = "railways";
/// The packs of `historical` that stay the build's own: the lists of their cells, dates and names
/// are compiled in.
const BORDERS: [&str; 2] = ["ohm-political", "today-districts"];
/// No file is in two of them.
const COMPILED: [Compiled; 4] = [
    compiled!("historical"),
    compiled!("modern"),
    compiled!("osm/history"),
    // The tiles as they were baked. `railways-web/` has them compressed, for the browser.
    compiled!("railways"),
];

#[derive(Debug, thiserror::Error)]
pub(crate) enum ListError {
    #[error("the list names no {0}")]
    Lacks(String),
    #[error("the list has a malformed commit, date or hash")]
    Malformed,
    #[error("the pins of {0} are missing or unreadable")]
    Pins(String),
}

/// Versions of everything, as published for one package and as kept between launches. The packs'
/// own pins are too many for it, so it pins the files that hold them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct List {
    /// The commit of this repository that it describes.
    pub commit: String,
    /// The day of that commit, for the credits: "28 December 2026". Empty in a build's own.
    pub date: String,
    /// The data repository's commit for the tables kept there.
    pub tables_revision: String,
    pub tables: BTreeMap<String, TablePin>,
    /// By folder under `data/`.
    pub packs: BTreeMap<String, PacksPin>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct TablePin {
    pub bytes: u64,
    pub sha256: String,
    /// In the data repository, not in this one.
    #[serde(default)]
    pub data_repo: bool,
}

/// One folder's `packs.json`, and the data repository's commit that has the packs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct PacksPin {
    pub revision: String,
    pub bytes: u64,
    pub sha256: String,
}

impl PacksPin {
    pub fn file(&self) -> FileEntry {
        FileEntry {
            bytes: self.bytes,
            sha256: self.sha256.clone(),
        }
    }
}

fn is_hex(text: &str, digits: usize) -> bool {
    text.len() == digits && text.bytes().all(|b| b.is_ascii_hexdigit())
}

impl List {
    /// What this build has compiled in. `commit` is its own.
    pub fn of_build(commit: &str) -> Self {
        let table = |t: &Table| {
            let pin = TablePin {
                bytes: t.bytes,
                sha256: t.sha256.to_owned(),
                data_repo: t.data_repo,
            };
            (t.path.to_owned(), pin)
        };
        let packs = |c: &Compiled| {
            let pin = PacksPin {
                revision: c.revision.trim().to_owned(),
                bytes: c.packs.len() as u64,
                sha256: sha256_hex(c.packs.as_bytes()),
            };
            (c.folder.to_owned(), pin)
        };
        Self {
            commit: commit.to_owned(),
            date: String::new(),
            tables_revision: packed::TABLES_REVISION.to_owned(),
            tables: packed::fetched_tables().iter().map(table).collect(),
            packs: COMPILED.iter().map(packs).collect(),
        }
    }

    /// Whether it has everything that this build reads, and only names that are safe in a path or
    /// an address.
    pub fn check(&self) -> Result<(), ListError> {
        let lacks = |name: &str| ListError::Lacks(name.to_owned());
        for table in packed::fetched_tables() {
            self.tables
                .get(table.path)
                .ok_or_else(|| lacks(table.path))?;
        }
        for layer in &COMPILED {
            self.packs
                .get(layer.folder)
                .ok_or_else(|| lacks(layer.folder))?;
        }
        let revisions = self.packs.values().map(|p| &p.revision);
        let hashes = self.tables.values().map(|t| &t.sha256);
        let commits = revisions.chain([&self.commit, &self.tables_revision]);
        let in_date = |c: char| c.is_ascii_alphanumeric() || c == ' ';
        let sound = commits.into_iter().all(|c| is_hex(c, 40))
            && self.date.len() < 30
            && self.date.chars().all(in_date)
            && hashes
                .chain(self.packs.values().map(|p| &p.sha256))
                .all(|h| is_hex(h, 64));
        sound.then_some(()).ok_or(ListError::Malformed)
    }

    /// The address of `folder`'s pins.
    pub fn packs_url(&self, folder: &str) -> String {
        let commit = &self.commit;
        format!("{REPOSITORIES}/time-fly/{commit}/data/{folder}/packs.json")
    }

    /// The hash of every file it leads to. `read` gives the files that hold the packs' pins. The
    /// packs of one that is gone are left out.
    pub fn hashes(&self, read: impl Fn(&FileEntry) -> Option<Vec<u8>>) -> HashSet<String> {
        let mut hashes: HashSet<_> = self.tables.values().map(|t| t.sha256.clone()).collect();
        for pin in self.packs.values() {
            let index = read(&pin.file()).and_then(|b| serde_json::from_slice::<Index>(&b).ok());
            let packs = index.into_iter().flat_map(Index::into_values);
            hashes.extend(packs.map(|pack| pack.sha256));
            hashes.insert(pin.sha256.clone());
        }
        hashes
    }
}

/// The compiled pins of the folder whose pins are `pin`.
pub(crate) fn compiled_packs(pin: &FileEntry) -> Option<&'static str> {
    let texts = COMPILED.iter().map(|c| c.packs);
    let mut same_size = texts.filter(|text| text.len() as u64 == pin.bytes);
    same_size.find(|text| sha256_hex(text.as_bytes()) == pin.sha256)
}

/// Files of the data repository at one commit.
struct Layer {
    revision: String,
    packs: Index,
}

fn is_border(name: &Path) -> bool {
    BORDERS.iter().any(|folder| name.starts_with(folder))
}

impl Layer {
    /// The build's own borders, for use with other surveys.
    fn borders() -> Self {
        let built = MapData::built().layers.iter();
        let mut layers = built.filter(|layer| layer.packs.keys().any(|name| is_border(name)));
        let historical = layers.next().expect("compiled borders");
        let packs = historical.packs.iter().filter(|(name, _)| is_border(name));
        Self {
            revision: historical.revision.clone(),
            packs: packs
                .map(|(name, pin)| (name.clone(), pin.clone()))
                .collect(),
        }
    }

    fn new(folder: &str, revision: &str, packs: &[u8]) -> Option<Self> {
        let packs: Index = serde_json::from_slice(packs).ok()?;
        if !packs.values().all(|pack| is_hex(&pack.sha256, 64)) {
            return None;
        }
        let named = |(name, pin)| (Path::new(RAILWAYS).join(name), pin);
        let packs = if folder == RAILWAYS {
            packs.into_iter().map(named).collect()
        } else {
            packs
        };
        let revision = revision.trim().to_owned();
        Some(Self { revision, packs })
    }
}

pub(crate) struct MapData {
    /// The commit of this repository that newer versions come from, and its day; none for the
    /// build's own.
    source: Option<[String; 2]>,
    layers: Vec<Layer>,
    tables: &'static [Table],
    tables_revision: String,
}

impl MapData {
    /// The versions this build was made with, which its package holds.
    pub fn built() -> &'static Self {
        static BUILT: LazyLock<MapData> = LazyLock::new(|| {
            let layer = |c: &Compiled| {
                Layer::new(c.folder, c.revision, c.packs.as_bytes()).expect("compiled pack pins")
            };
            MapData {
                source: None,
                layers: COMPILED.iter().map(layer).collect(),
                tables: packed::fetched_tables(),
                tables_revision: packed::TABLES_REVISION.to_owned(),
            }
        });
        &BUILT
    }

    /// The versions in `list`. `read` gives the files that hold the packs' pins.
    pub fn listed(
        list: &List,
        read: impl Fn(&FileEntry) -> Option<Vec<u8>>,
    ) -> Result<Self, ListError> {
        list.check()?;
        let layer = |c: &Compiled| {
            let pin = &list.packs[c.folder];
            let packs = read(&pin.file());
            packs
                .and_then(|packs| Layer::new(c.folder, &pin.revision, &packs))
                .ok_or_else(|| ListError::Pins(c.folder.to_owned()))
        };
        let mut layers = COMPILED.iter().map(layer).collect::<Result<Vec<_>, _>>()?;
        for layer in &mut layers {
            layer.packs.retain(|name, _| !is_border(name));
        }
        layers.push(Layer::borders());
        // Kept for the whole game, like the tables themselves.
        let table = |t: &Table| {
            let pin = &list.tables[t.path];
            Table {
                path: t.path,
                bytes: pin.bytes,
                sha256: String::leak(pin.sha256.clone()),
                data_repo: pin.data_repo,
                for_globe: t.for_globe,
            }
        };
        Ok(Self {
            source: Some([list.commit.clone(), list.date.clone()]),
            layers,
            tables: Vec::leak(packed::fetched_tables().iter().map(table).collect()),
            tables_revision: list.tables_revision.clone(),
        })
    }

    /// What this game draws: the build's own unless [`Self::put_in_use`] came first.
    pub fn in_use() -> &'static Self {
        IN_USE.get().copied().unwrap_or_else(Self::built)
    }

    /// Once per launch, before anything reads [`Self::in_use`].
    pub fn put_in_use(&'static self) {
        let first = IN_USE.set(self).is_ok();
        debug_assert!(first, "the map data was chosen twice");
    }

    pub fn commit(&self) -> Option<&str> {
        self.source.as_ref().map(|[commit, _]| commit.as_str())
    }

    /// The day of [`Self::commit`].
    pub fn date(&self) -> Option<&str> {
        self.source.as_ref().map(|[_, date]| date.as_str())
    }

    pub fn tables(&self) -> &'static [Table] {
        self.tables
    }

    /// Where this version of `table` stays for good, when that is known.
    pub fn table_url(&self, table: &Table) -> Option<String> {
        let path = table.path;
        if table.data_repo {
            let revision = &self.tables_revision;
            return Some(format!(
                "{REPOSITORIES}/time-fly-data/{revision}/tables/{path}"
            ));
        }
        let revision = self.commit().or(super::DATA_REVISION)?;
        Some(format!("{REPOSITORIES}/time-fly/{revision}/data/{path}"))
    }

    fn layer(&self, name: &Path) -> Option<(&Layer, &FileEntry)> {
        let mut found = self
            .layers
            .iter()
            .filter_map(|l| Some((l, l.packs.get(name)?)));
        found.next()
    }

    /// The size and hash of the pack or railway tile called `name`.
    pub fn pack(&self, name: &Path) -> Option<&FileEntry> {
        Some(self.layer(name)?.1)
    }

    pub fn pack_names(&self) -> impl Iterator<Item = &Path> {
        let names = self.layers.iter().flat_map(|layer| layer.packs.keys());
        names.map(|name| name.as_path())
    }

    /// Where the pack or railway tile called `name` stays for good.
    pub fn pack_url(&self, name: &str) -> Option<String> {
        let revision = &self.layer(Path::new(name))?.0.revision;
        Some(format!("{REPOSITORIES}/time-fly-data/{revision}/{name}"))
    }

    /// Whether the package's own file called `name` is of another version than these.
    pub fn replaces_pack(&self, name: &Path) -> bool {
        self.source.is_some() && self.pack(name) != Self::built().pack(name)
    }

    /// Whether the package's own `table` is of another version than these.
    pub fn replaces_table(&self, table: &Table) -> bool {
        self.source.is_some() && !packed::fetched_tables().contains(table)
    }
}

static IN_USE: OnceLock<&'static MapData> = OnceLock::new();

#[cfg(test)]
pub(crate) mod tests;
