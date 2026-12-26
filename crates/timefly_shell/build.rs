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

    // HEAD belongs to this worktree, but refs and packed-refs are shared.
    // A packed branch becomes a loose ref on the next commit. Watch its
    // parent until it exists so Cargo notices that transition too.
    for name in ["HEAD", "packed-refs"]
        .into_iter()
        .map(String::from)
        .chain(git(&["symbolic-ref", "-q", "HEAD"]))
    {
        let Some(path) =
            git(&["rev-parse", "--path-format=absolute", "--git-path", &name]).map(PathBuf::from)
        else {
            continue;
        };
        if path.is_file() {
            println!("cargo:rerun-if-changed={}", path.display());
        } else if name.starts_with("refs/")
            && let Some(parent) = path.ancestors().find(|p| p.is_dir())
        {
            println!("cargo:rerun-if-changed={}", parent.display());
        }
    }

    // A shallow release checkout has HEAD. With history, use the last commit
    // touching the tables, even with newer local code edits.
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
        // Those kept in Time Fly Data may not be here, and a missing path reruns every build.
        for path in paths.iter().filter(|p| std::path::Path::new(p).exists()) {
            println!("cargo:rerun-if-changed={path}");
        }
        let mut args = vec!["log", "-1", "--format=%H", "--"];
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
