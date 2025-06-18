use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

/// Search for the first version file in `filenames` starting from `dir` and
/// walking up the directory hierarchy. Returns the path of the found file.
fn find_version_file(dir: &Path, filenames: &[&str]) -> Option<PathBuf> {
    let mut current = Some(dir);
    while let Some(d) = current {
        for name in filenames {
            let candidate = d.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        current = d.parent();
    }
    None
}

/// Read the first line of a version file if found.
pub fn detect_version(dir: &Path, filenames: &[&str]) -> Option<String> {
    let path = find_version_file(dir, filenames)?;
    read_first_line(&path)
}

fn read_first_line(path: &Path) -> Option<String> {
    let contents = fs::read_to_string(path).ok()?;
    Some(contents.lines().next().unwrap_or("").trim().to_string())
}

fn read_rust_toolchain(path: &Path) -> Option<String> {
    if path.extension().and_then(|s| s.to_str()) == Some("toml") {
        #[derive(Deserialize)]
        struct ToolchainToml {
            toolchain: HashMap<String, toml::Value>,
        }

        let contents = fs::read_to_string(path).ok()?;
        let parsed: ToolchainToml = toml::from_str(&contents).ok()?;
        parsed
            .toolchain
            .get("channel")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
    } else {
        read_first_line(path)
    }
}

fn read_global_json(path: &Path) -> Option<String> {
    #[derive(Deserialize)]
    struct GlobalJson {
        sdk: HashMap<String, serde_json::Value>,
    }
    let contents = fs::read_to_string(path).ok()?;
    let parsed: GlobalJson = serde_json::from_str(&contents).ok()?;
    parsed
        .sdk
        .get("version")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
}

fn read_tool_versions(path: &Path) -> HashMap<String, String> {
    let mut map = HashMap::new();
    if let Ok(contents) = fs::read_to_string(path) {
        for line in contents.lines() {
            let mut parts = line.split_whitespace();
            if let (Some(tool), Some(version)) = (parts.next(), parts.next()) {
                map.insert(tool.to_string(), version.to_string());
            }
        }
    }
    map
}

/// Detect versions of common runtimes starting from `dir` and walking upwards.
pub fn detect_runtime_versions(dir: &Path) -> HashMap<String, String> {
    let mut versions = HashMap::new();

    if let Some(v) = detect_version(dir, &[".python-version"]) {
        versions.insert("python".to_string(), v);
    }

    if let Some(v) = detect_version(dir, &[".nvmrc", ".node-version"]) {
        versions.insert("node".to_string(), v);
    }

    if let Some(v) = detect_version(dir, &[".ruby-version"]) {
        versions.insert("ruby".to_string(), v);
    }

    if let Some(path) = find_version_file(dir, &["rust-toolchain.toml", "rust-toolchain"]) {
        if let Some(v) = read_rust_toolchain(&path) {
            versions.insert("rust".to_string(), v);
        }
    }

    if let Some(v) = detect_version(dir, &[".go-version"]) {
        versions.insert("go".to_string(), v);
    }

    if let Some(v) = detect_version(dir, &[".terraform-version"]) {
        versions.insert("terraform".to_string(), v);
    }

    if let Some(v) = detect_version(dir, &[".java-version"]) {
        versions.insert("java".to_string(), v);
    }

    if let Some(path) = find_version_file(dir, &["global.json"]) {
        if let Some(v) = read_global_json(&path) {
            versions.insert("dotnet".to_string(), v);
        }
    }

    if let Some(v) = detect_version(dir, &[".phpenv-version"]) {
        versions.insert("php".to_string(), v);
    }

    if let Some(v) = detect_version(dir, &[".perl-version"]) {
        versions.insert("perl".to_string(), v);
    }

    if let Some(v) = detect_version(dir, &[".lua-version", ".luaenv-version"]) {
        versions.insert("lua".to_string(), v);
    }

    if let Some(v) = detect_version(dir, &[".dvm"]) {
        versions.insert("deno".to_string(), v);
    }

    if let Some(path) = find_version_file(dir, &[".tool-versions"]) {
        for (tool, version) in read_tool_versions(&path) {
            versions.entry(tool).or_insert(version);
        }
    }

    versions
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn finds_version_upwards() {
        let tmp = tempdir().unwrap();
        let root = tmp.path();
        fs::write(root.join(".python-version"), "3.11.5\n").unwrap();
        let child = root.join("sub/dir");
        fs::create_dir_all(&child).unwrap();

        let version = detect_version(&child, &[".python-version"]);
        assert_eq!(version, Some("3.11.5".to_string()));
    }

    #[test]
    fn returns_none_when_missing() {
        let tmp = tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("a/b")).unwrap();
        let version = detect_version(&root.join("a/b"), &[".nvmrc"]);
        assert!(version.is_none());
    }

    #[test]
    fn detects_from_tool_versions() {
        let tmp = tempdir().unwrap();
        let root = tmp.path();
        fs::write(root.join(".tool-versions"), "python 3.10.0\nnode 18.0.0").unwrap();

        let versions = detect_runtime_versions(root);
        assert_eq!(versions.get("python"), Some(&"3.10.0".to_string()));
        assert_eq!(versions.get("node"), Some(&"18.0.0".to_string()));
    }

    #[test]
    fn reads_rust_toolchain_toml() {
        let tmp = tempdir().unwrap();
        let root = tmp.path();
        let toml = "[toolchain]\nchannel = \"1.77\"";
        fs::write(root.join("rust-toolchain.toml"), toml).unwrap();

        let versions = detect_runtime_versions(root);
        assert_eq!(versions.get("rust"), Some(&"1.77".to_string()));
    }

    #[test]
    fn reads_node_version_file() {
        let tmp = tempdir().unwrap();
        let root = tmp.path();
        fs::write(root.join(".node-version"), "20.10.0\n").unwrap();

        let versions = detect_runtime_versions(root);
        assert_eq!(versions.get("node"), Some(&"20.10.0".to_string()));
    }
}
