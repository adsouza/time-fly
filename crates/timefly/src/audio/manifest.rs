//! The ledger of recorded sounds (`data/sounds/manifest.json`, sound plan D2): where each file
//! came from and under which licence. The game doesn't read it; the tests hold the files, the
//! ledger and the credits to each other.
#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use std::path::{Path, PathBuf};

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Manifest {
        sounds: Vec<Entry>,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Entry {
        file: String,
        title: String,
        author: String,
        source: String,
        licence: String,
        edits: String,
    }

    const LICENCES: [&str; 4] = ["CC0-1.0", "public-domain", "CC-BY-3.0", "CC-BY-4.0"];

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
    }

    fn manifest() -> Manifest {
        let path = root().join("../../data/sounds/manifest.json");
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap()
    }

    fn files(dir: &Path, base: &Path, out: &mut Vec<String>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                files(&path, base, out);
            } else if path.extension().is_some_and(|e| e == "ogg") {
                let relative = path.strip_prefix(base).unwrap();
                out.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }

    #[test]
    fn every_sound_file_is_in_the_ledger_with_an_allowed_licence() {
        let manifest = manifest();
        let sounds = root().join("assets/sounds");
        let mut on_disk = Vec::new();
        files(&sounds, &sounds, &mut on_disk);
        on_disk.sort();
        let mut listed: Vec<_> = manifest.sounds.iter().map(|e| e.file.clone()).collect();
        listed.sort();
        let mut unique = listed.clone();
        unique.dedup();
        assert_eq!(unique, listed, "a file is listed twice");
        assert_eq!(on_disk, listed, "assets/sounds and the ledger differ");
        let credits = crate::ui::credits::CREDITS_TEXT;
        for e in &manifest.sounds {
            assert!(
                LICENCES.contains(&e.licence.as_str()),
                "{}: {}",
                e.file,
                e.licence
            );
            assert!(e.source.starts_with("https://"), "{}: {}", e.file, e.source);
            assert!(!e.title.is_empty() && !e.author.is_empty() && !e.edits.is_empty());
            if e.licence.starts_with("CC-BY") {
                assert!(
                    credits.contains(&e.author),
                    "{} by {} is not credited",
                    e.file,
                    e.author
                );
            }
        }
    }
}
