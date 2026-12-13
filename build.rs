//! Stamps the version into the crate as `GIT_ALONG_VERSION`.

use std::path::Path;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // The tag is the only version. A release passes its own, and git describes any other build.
    println!("cargo:rerun-if-env-changed=GIT_ALONG_VERSION");
    let released = std::env::var("GIT_ALONG_VERSION")
        .ok()
        .filter(|version| !version.is_empty());
    let version = released.unwrap_or_else(|| {
        watch_git();
        described()
            .unwrap_or_else(|| std::env::var("CARGO_PKG_VERSION").expect("cargo sets the version"))
    });
    println!("cargo:rustc-env=GIT_ALONG_VERSION={version}");
}

/// The last tag, with how far past it this commit is as semver build metadata: `1.1.0` or `1.1.0+3.gabc1234`.
fn described() -> Option<String> {
    let output = Command::new("git")
        .args([
            "describe",
            "--tags",
            "--long",
            "--match",
            "[0-9]*.[0-9]*.[0-9]*",
        ])
        .output()
        .ok()
        .filter(|output| output.status.success())?;
    let described = String::from_utf8(output.stdout).ok()?;
    let mut parts = described.trim().rsplitn(3, '-');
    let (hash, ahead, tag) = (parts.next()?, parts.next()?, parts.next()?);
    Some(if ahead == "0" {
        tag.to_owned()
    } else {
        format!("{tag}+{ahead}.{hash}")
    })
}

/// Describe again after a commit, a checkout or a new tag.
fn watch_git() {
    let Ok(output) = Command::new("git")
        .args([
            "rev-parse",
            "--git-path",
            "logs/HEAD",
            "--git-path",
            "refs/tags",
            "--git-path",
            "packed-refs",
        ])
        .output()
    else {
        return;
    };
    for path in String::from_utf8_lossy(&output.stdout).lines() {
        // Cargo reruns on every build for a path that does not exist.
        if Path::new(path).exists() {
            println!("cargo:rerun-if-changed={path}");
        }
    }
}
