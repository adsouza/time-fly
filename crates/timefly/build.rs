//! Build facts for crash reports and session records (`BuildInfo`).

use std::env;
use std::path::PathBuf;
use std::process::Command;

#[path = "src/build_features.rs"]
mod build_features;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8(out.stdout).ok()?.trim().to_string();
    (!text.is_empty()).then_some(text)
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/build_features.rs");
    println!("cargo:rerun-if-env-changed=TIMEFLY_GIT_SHA");

    // CI sets TIMEFLY_GIT_SHA; local builds ask git, and fall back to "unknown".
    let sha = env::var("TIMEFLY_GIT_SHA")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .or_else(|| git(&["rev-parse", "--short", "HEAD"]))
        .unwrap_or_else(|| "unknown".to_string());

    // Rebuild when HEAD moves: watch HEAD, the branch it points at, and packed refs.
    if let Some(git_dir) = git(&["rev-parse", "--absolute-git-dir"]).map(PathBuf::from) {
        let head = git_dir.join("HEAD");
        println!("cargo:rerun-if-changed={}", head.display());
        if let Some(reference) = std::fs::read_to_string(&head)
            .ok()
            .and_then(|h| h.strip_prefix("ref: ").map(|r| r.trim().to_string()))
        {
            let ref_path = git_dir.join(reference);
            if ref_path.exists() {
                println!("cargo:rerun-if-changed={}", ref_path.display());
            }
        }
        let packed = git_dir.join("packed-refs");
        if packed.exists() {
            println!("cargo:rerun-if-changed={}", packed.display());
        }
    }

    // A shallow release checkout has HEAD. With history, use the last commit
    // touching the tables or building pins, even with newer local code edits.
    if env::var("CARGO_CFG_TARGET_ARCH").as_deref() != Ok("wasm32") {
        let list = "../../data/fetched_tables.txt";
        println!("cargo:rerun-if-changed={list}");
        let paths: Vec<_> = std::fs::read_to_string(list)
            .expect("table list")
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.starts_with('#'))
            .map(|s| format!("../../data/{s}"))
            .collect();
        let buildings = "../../data/native_buildings.json";
        println!("cargo:rerun-if-changed={buildings}");
        let mut args = vec!["log", "-1", "--format=%H", "--", buildings];
        args.extend(paths.iter().map(String::as_str));
        if let Some(revision) =
            git(&args).filter(|id| id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()))
        {
            println!("cargo:rustc-env=TIMEFLY_DATA_REVISION={revision}");
        }
    }

    let features = build_features::effective_features(
        env::vars()
            .filter_map(|(k, _)| {
                k.strip_prefix("CARGO_FEATURE_")
                    .map(|f| f.to_lowercase().replace('_', "-"))
            })
            .collect(),
        &env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default(),
    );

    println!("cargo:rustc-env=TIMEFLY_GIT_SHA={sha}");
    println!(
        "cargo:rustc-env=TIMEFLY_BUILD_PROFILE={}",
        env::var("PROFILE").unwrap_or_default()
    );
    println!(
        "cargo:rustc-env=TIMEFLY_BUILD_TARGET={}",
        env::var("TARGET").unwrap_or_default()
    );
    println!(
        "cargo:rustc-env=TIMEFLY_BUILD_FEATURES={}",
        features.join(",")
    );
}
