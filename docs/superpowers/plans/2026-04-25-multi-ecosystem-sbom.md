# Multi-Ecosystem SBOM Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build the MVP `lordofdx` CLI that scans a project for Ruby `Gemfile.lock` and npm `package-lock.json`, dispatches to ecosystem crates, and writes one CycloneDX JSON or XML BOM.

**Architecture:** Convert the repository into a Cargo workspace with four crates: CLI, core ring-of-power, Ruby ring, and npm ring. Ecosystem crates parse lockfiles and return core components; `lord-of-dx-ring-of-power` deduplicates, builds, and serializes the BOM as an owned `String`; the CLI writes that string to disk.

**Tech Stack:** Rust 2021/2024 workspace, `clap`, `serde`, `serde_json`, `quick-xml`, `thiserror`, `uuid`, `tokio`, `reqwest`, `wiremock`, `tempfile`, `assert_cmd`, `predicates`.

---

## File Structure

- `Cargo.toml`: workspace manifest.
- `crates/lord-of-dx-cli/Cargo.toml`: binary crate manifest, executable `lordofdx`.
- `crates/lord-of-dx-cli/src/main.rs`: thin process entrypoint.
- `crates/lord-of-dx-cli/src/lib.rs`: CLI parsing, discovery, dispatch, file output.
- `crates/lord-of-dx-ring-of-power/Cargo.toml`: core crate manifest.
- `crates/lord-of-dx-ring-of-power/src/lib.rs`: public exports.
- `crates/lord-of-dx-ring-of-power/src/component.rs`: shared component, hash, license, warning types.
- `crates/lord-of-dx-ring-of-power/src/bom.rs`: CycloneDX BOM structs.
- `crates/lord-of-dx-ring-of-power/src/serialize.rs`: JSON/XML serialization and `build_bom_content`.
- `crates/lord-of-dx-ring-of-power/src/error.rs`: shared errors.
- `crates/lord-of-dx-ring-of-rubygem/Cargo.toml`: Ruby ecosystem crate manifest.
- `crates/lord-of-dx-ring-of-rubygem/src/lib.rs`: Ruby adapter public API.
- `crates/lord-of-dx-ring-of-rubygem/src/parser.rs`: `Gemfile.lock` parser.
- `crates/lord-of-dx-ring-of-rubygem/src/registry.rs`: RubyGems metadata client.
- `crates/lord-of-dx-ring-of-rubygem/tests/fixtures/Gemfile.lock`: Ruby fixture.
- `crates/lord-of-dx-ring-of-npm/Cargo.toml`: npm ecosystem crate manifest.
- `crates/lord-of-dx-ring-of-npm/src/lib.rs`: npm adapter public API.
- `crates/lord-of-dx-ring-of-npm/src/parser.rs`: `package-lock.json` parser.
- `crates/lord-of-dx-ring-of-npm/src/registry.rs`: npm registry metadata client.
- `crates/lord-of-dx-ring-of-npm/tests/fixtures/package-lock.json`: npm fixture.

---

### Task 1: Convert Repository To Workspace

**Files:**
- Modify: `Cargo.toml`
- Delete after migration: `src/main.rs`
- Create: `crates/lord-of-dx-cli/Cargo.toml`
- Create: `crates/lord-of-dx-cli/src/main.rs`
- Create: `crates/lord-of-dx-cli/src/lib.rs`
- Create: `crates/lord-of-dx-ring-of-power/Cargo.toml`
- Create: `crates/lord-of-dx-ring-of-power/src/lib.rs`
- Create: `crates/lord-of-dx-ring-of-rubygem/Cargo.toml`
- Create: `crates/lord-of-dx-ring-of-rubygem/src/lib.rs`
- Create: `crates/lord-of-dx-ring-of-npm/Cargo.toml`
- Create: `crates/lord-of-dx-ring-of-npm/src/lib.rs`

- [ ] **Step 1: Replace root manifest with a workspace**

```toml
[workspace]
resolver = "2"
members = [
    "crates/lord-of-dx-cli",
    "crates/lord-of-dx-ring-of-power",
    "crates/lord-of-dx-ring-of-rubygem",
    "crates/lord-of-dx-ring-of-npm",
]

[workspace.package]
version = "0.1.0"
edition = "2024"
license = "MIT"
repository = "https://github.com/EvgeniyRRU/lord-of-dx"

[workspace.dependencies]
anyhow = "1.0.102"
assert_cmd = "2.1.1"
clap = { version = "4.6.0", features = ["derive"] }
predicates = "3.1.3"
quick-xml = { version = "0.39.2", features = ["serialize"] }
regex = "1.12.3"
reqwest = { version = "0.13.2", features = ["json"] }
serde = { version = "1.0.228", features = ["derive"] }
serde_json = "1.0.149"
tempfile = "3.23.0"
thiserror = "2.0.18"
tokio = { version = "1.51.1", features = ["macros", "rt-multi-thread"] }
urlencoding = "2.1.3"
uuid = { version = "1.20.0", features = ["v4", "fast-rng"] }
wiremock = "0.6.5"
```

- [ ] **Step 2: Add crate manifests**

`crates/lord-of-dx-cli/Cargo.toml`:

```toml
[package]
name = "lord-of-dx-cli"
version.workspace = true
edition.workspace = true
license.workspace = true
repository.workspace = true

[[bin]]
name = "lordofdx"
path = "src/main.rs"

[dependencies]
anyhow.workspace = true
clap.workspace = true
lord-of-dx-ring-of-npm = { path = "../lord-of-dx-ring-of-npm" }
lord-of-dx-ring-of-power = { path = "../lord-of-dx-ring-of-power" }
lord-of-dx-ring-of-rubygem = { path = "../lord-of-dx-ring-of-rubygem" }
tokio.workspace = true

[dev-dependencies]
assert_cmd.workspace = true
predicates.workspace = true
tempfile.workspace = true
```

`crates/lord-of-dx-ring-of-power/Cargo.toml`:

```toml
[package]
name = "lord-of-dx-ring-of-power"
version.workspace = true
edition.workspace = true
license.workspace = true
repository.workspace = true

[dependencies]
quick-xml.workspace = true
serde.workspace = true
serde_json.workspace = true
thiserror.workspace = true
uuid.workspace = true
```

`crates/lord-of-dx-ring-of-rubygem/Cargo.toml`:

```toml
[package]
name = "lord-of-dx-ring-of-rubygem"
version.workspace = true
edition.workspace = true
license.workspace = true
repository.workspace = true

[dependencies]
lord-of-dx-ring-of-power = { path = "../lord-of-dx-ring-of-power" }
regex.workspace = true
reqwest.workspace = true
serde.workspace = true
thiserror.workspace = true
tokio.workspace = true

[dev-dependencies]
wiremock.workspace = true
```

`crates/lord-of-dx-ring-of-npm/Cargo.toml`:

```toml
[package]
name = "lord-of-dx-ring-of-npm"
version.workspace = true
edition.workspace = true
license.workspace = true
repository.workspace = true

[dependencies]
lord-of-dx-ring-of-power = { path = "../lord-of-dx-ring-of-power" }
reqwest.workspace = true
serde.workspace = true
serde_json.workspace = true
thiserror.workspace = true
tokio.workspace = true
urlencoding.workspace = true

[dev-dependencies]
wiremock.workspace = true
```

- [ ] **Step 3: Add minimal crate code**

`crates/lord-of-dx-cli/src/main.rs`:

```rust
fn main() {
    if let Err(error) = lord_of_dx_cli::run_blocking() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
```

`crates/lord-of-dx-cli/src/lib.rs`:

```rust
use anyhow::Result;

pub fn run_blocking() -> Result<()> {
    Ok(())
}
```

Each ecosystem/core `src/lib.rs`:

```rust
pub const CRATE_READY: bool = true;
```

- [ ] **Step 4: Remove old single-crate entrypoint**

Delete `src/main.rs` after the workspace binary exists.

- [ ] **Step 5: Verify workspace builds**

Run: `cargo test --workspace`

Expected: all four crates compile and tests report `ok`.

- [ ] **Step 6: Commit**

```bash
git add Cargo.toml crates
git rm src/main.rs
git commit -m "chore: create lord-of-dx workspace"
```

---

### Task 2: Implement Core BOM Builder

**Files:**
- Create: `crates/lord-of-dx-ring-of-power/src/component.rs`
- Create: `crates/lord-of-dx-ring-of-power/src/bom.rs`
- Create: `crates/lord-of-dx-ring-of-power/src/serialize.rs`
- Create: `crates/lord-of-dx-ring-of-power/src/error.rs`
- Modify: `crates/lord-of-dx-ring-of-power/src/lib.rs`

- [ ] **Step 1: Write failing core tests**

Create tests inside `crates/lord-of-dx-ring-of-power/src/serialize.rs`:

```rust
#[cfg(test)]
mod tests {
    use crate::{build_bom_content, Component, Hash, License, OutputFormat};

    #[test]
    fn json_deduplicates_components_by_purl() {
        let components = vec![
            Component::new("gem", "rake", "13.0.6", "pkg:gem/rake@13.0.6"),
            Component::new("gem", "rake", "13.0.6", "pkg:gem/rake@13.0.6"),
            Component::new("npm", "rake", "13.0.6", "pkg:npm/rake@13.0.6"),
        ];

        let json = build_bom_content(components, OutputFormat::Json).unwrap();

        assert!(json.contains(r#""bomFormat": "CycloneDX""#));
        assert_eq!(json.matches(r#""purl": "pkg:gem/rake@13.0.6""#).count(), 1);
        assert_eq!(json.matches(r#""purl": "pkg:npm/rake@13.0.6""#).count(), 1);
    }

    #[test]
    fn xml_contains_cyclonedx_components() {
        let mut component = Component::new("gem", "rake", "13.0.6", "pkg:gem/rake@13.0.6");
        component.licenses.push(License::Named("MIT".to_string()));
        component.hashes.push(Hash {
            alg: "SHA-256".to_string(),
            content: "abc123".to_string(),
        });

        let xml = build_bom_content(vec![component], OutputFormat::Xml).unwrap();

        assert!(xml.contains("<bom"));
        assert!(xml.contains("<name>rake</name>"));
        assert!(xml.contains("<purl>pkg:gem/rake@13.0.6</purl>"));
    }
}
```

- [ ] **Step 2: Run tests to verify failure**

Run: `cargo test -p lord-of-dx-ring-of-power`

Expected: FAIL because `Component`, `OutputFormat`, and `build_bom_content` do not exist.

- [ ] **Step 3: Implement public core types**

`component.rs`:

```rust
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component {
    pub ecosystem: String,
    pub name: String,
    pub version: String,
    pub purl: String,
    pub author: Option<String>,
    pub description: Option<String>,
    pub licenses: Vec<License>,
    pub hashes: Vec<Hash>,
}

impl Component {
    pub fn new(ecosystem: &str, name: &str, version: &str, purl: &str) -> Self {
        Self {
            ecosystem: ecosystem.to_string(),
            name: name.to_string(),
            version: version.to_string(),
            purl: purl.to_string(),
            author: None,
            description: None,
            licenses: Vec::new(),
            hashes: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum License {
    Spdx(String),
    Named(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Hash {
    pub alg: String,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warning {
    pub package: String,
    pub message: String,
}
```

`error.rs`:

```rust
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("failed to serialize CycloneDX BOM: {0}")]
    Serialize(String),
}
```

- [ ] **Step 4: Implement BOM model and serialization**

`bom.rs`:

```rust
use serde::Serialize;

use crate::{Component, Hash, License};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Bom {
    pub bom_format: String,
    pub spec_version: String,
    pub serial_number: String,
    pub version: u8,
    pub components: Vec<BomComponent>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BomComponent {
    #[serde(rename = "type")]
    pub component_type: String,
    pub name: String,
    pub version: String,
    pub purl: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub licenses: Vec<BomLicense>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub hashes: Vec<Hash>,
}

#[derive(Debug, Serialize)]
pub(crate) struct BomLicense {
    pub license: BomLicenseValue,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum BomLicenseValue {
    Id(String),
    Name(String),
}

impl Bom {
    pub(crate) fn new(components: Vec<Component>, serial_number: String) -> Self {
        Self {
            bom_format: "CycloneDX".to_string(),
            spec_version: "1.5".to_string(),
            serial_number,
            version: 1,
            components: components.into_iter().map(BomComponent::from).collect(),
        }
    }
}

impl From<Component> for BomComponent {
    fn from(component: Component) -> Self {
        Self {
            component_type: "library".to_string(),
            name: component.name,
            version: component.version,
            purl: component.purl,
            author: component.author,
            description: component.description,
            licenses: component.licenses.into_iter().map(BomLicense::from).collect(),
            hashes: component.hashes,
        }
    }
}

impl From<License> for BomLicense {
    fn from(license: License) -> Self {
        let license = match license {
            License::Spdx(id) => BomLicenseValue::Id(id),
            License::Named(name) => BomLicenseValue::Name(name),
        };

        Self { license }
    }
}
```

`serialize.rs`:

```rust
use std::collections::BTreeMap;

use uuid::Uuid;

use crate::{bom::Bom, Component, CoreError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Json,
    Xml,
}

pub fn build_bom_content(
    components: Vec<Component>,
    format: OutputFormat,
) -> Result<String, CoreError> {
    let components = deduplicate_by_purl(components);
    let bom = Bom::new(components, format!("urn:uuid:{}", Uuid::new_v4()));

    match format {
        OutputFormat::Json => serde_json::to_string_pretty(&bom)
            .map_err(|error| CoreError::Serialize(error.to_string())),
        OutputFormat::Xml => quick_xml::se::to_string(&bom)
            .map_err(|error| CoreError::Serialize(error.to_string())),
    }
}

fn deduplicate_by_purl(components: Vec<Component>) -> Vec<Component> {
    let mut by_purl = BTreeMap::new();

    for component in components {
        by_purl.entry(component.purl.clone()).or_insert(component);
    }

    by_purl.into_values().collect()
}
```

`lib.rs`:

```rust
mod bom;
mod component;
mod error;
mod serialize;

pub use component::{Component, Hash, License, Warning};
pub use error::CoreError;
pub use serialize::{build_bom_content, OutputFormat};
```

- [ ] **Step 5: Run tests**

Run: `cargo test -p lord-of-dx-ring-of-power`

Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add crates/lord-of-dx-ring-of-power
git commit -m "feat: add core CycloneDX BOM builder"
```

---

### Task 3: Implement Ruby Gemfile.lock Ring

**Files:**
- Create: `crates/lord-of-dx-ring-of-rubygem/src/parser.rs`
- Create: `crates/lord-of-dx-ring-of-rubygem/src/registry.rs`
- Modify: `crates/lord-of-dx-ring-of-rubygem/src/lib.rs`
- Create: `crates/lord-of-dx-ring-of-rubygem/tests/fixtures/Gemfile.lock`

- [ ] **Step 1: Add Ruby fixture**

`tests/fixtures/Gemfile.lock`:

```text
GEM
  remote: https://rubygems.org/
  specs:
    actionpack (7.0.8.4)
      activesupport (= 7.0.8.4)
    nokogiri (1.16.5-arm64-darwin)
    rake (13.0.6)

PLATFORMS
  arm64-darwin-23

DEPENDENCIES
  actionpack
  nokogiri
  rake

BUNDLED WITH
   2.5.9
```

- [ ] **Step 2: Write failing parser tests**

Create tests in `parser.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::parse_gemfile_lock;

    #[test]
    fn parses_gem_section_and_platform() {
        let content = include_str!("../tests/fixtures/Gemfile.lock");
        let packages = parse_gemfile_lock(content).unwrap();

        assert_eq!(packages.len(), 3);
        assert_eq!(packages[0].name, "actionpack");
        assert_eq!(packages[0].version, "7.0.8.4");
        assert_eq!(packages[0].platform, None);
        assert_eq!(packages[1].name, "nokogiri");
        assert_eq!(packages[1].version, "1.16.5");
        assert_eq!(packages[1].platform.as_deref(), Some("arm64-darwin"));
    }
}
```

- [ ] **Step 3: Run tests to verify failure**

Run: `cargo test -p lord-of-dx-ring-of-rubygem`

Expected: FAIL because `parse_gemfile_lock` is missing.

- [ ] **Step 4: Implement Ruby parser and adapter**

`parser.rs`:

```rust
use regex::Regex;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RubyPackage {
    pub name: String,
    pub version: String,
    pub platform: Option<String>,
}

#[derive(Debug, Error)]
pub enum RubyParseError {
    #[error("invalid Gemfile.lock parser regex: {0}")]
    Regex(String),
}

pub fn parse_gemfile_lock(content: &str) -> Result<Vec<RubyPackage>, RubyParseError> {
    let section = Regex::new(r"^[A-Z]+$").map_err(|error| RubyParseError::Regex(error.to_string()))?;
    let spec = Regex::new(r"^\s{4}(\S+?)\s+\((\S+?)\)$")
        .map_err(|error| RubyParseError::Regex(error.to_string()))?;
    let mut in_gem_section = false;
    let mut packages = Vec::new();

    for line in content.lines() {
        if section.is_match(line) {
            if line == "GEM" {
                in_gem_section = true;
            } else if in_gem_section {
                break;
            }
            continue;
        }

        if in_gem_section {
            if let Some(captures) = spec.captures(line) {
                let (version, platform) = split_version(captures.get(2).unwrap().as_str());
                packages.push(RubyPackage {
                    name: captures.get(1).unwrap().as_str().to_string(),
                    version,
                    platform,
                });
            }
        }
    }

    Ok(packages)
}

fn split_version(value: &str) -> (String, Option<String>) {
    match value.split_once('-') {
        Some((version, platform)) => (version.to_string(), Some(platform.to_string())),
        None => (value.to_string(), None),
    }
}
```

`lib.rs`:

```rust
use std::{fs, path::Path};

use lord_of_dx_ring_of_power::Component;

mod parser;
mod registry;

pub use parser::{parse_gemfile_lock, RubyPackage, RubyParseError};

pub async fn components_from_gemfile_lock(path: &Path) -> Result<Vec<Component>, RubyError> {
    let content = fs::read_to_string(path)?;
    let packages = parse_gemfile_lock(&content)?;

    Ok(packages.into_iter().map(component_from_package).collect())
}

fn component_from_package(package: RubyPackage) -> Component {
    let purl = match &package.platform {
        Some(platform) => format!("pkg:gem/{}@{}?platform={}", package.name, package.version, platform),
        None => format!("pkg:gem/{}@{}", package.name, package.version),
    };

    Component::new("gem", &package.name, &package.version, &purl)
}

#[derive(Debug, thiserror::Error)]
pub enum RubyError {
    #[error("failed to read Gemfile.lock: {0}")]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Parse(#[from] RubyParseError),
}
```

`registry.rs`:

```rust
pub const RUBYGEMS_API_BASE: &str = "https://rubygems.org";
```

- [ ] **Step 5: Run tests**

Run: `cargo test -p lord-of-dx-ring-of-rubygem`

Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add crates/lord-of-dx-ring-of-rubygem
git commit -m "feat: parse Ruby Gemfile lockfiles"
```

---

### Task 4: Implement npm package-lock Ring

**Files:**
- Create: `crates/lord-of-dx-ring-of-npm/src/parser.rs`
- Create: `crates/lord-of-dx-ring-of-npm/src/registry.rs`
- Modify: `crates/lord-of-dx-ring-of-npm/src/lib.rs`
- Create: `crates/lord-of-dx-ring-of-npm/tests/fixtures/package-lock.json`

- [ ] **Step 1: Add npm fixture**

`tests/fixtures/package-lock.json`:

```json
{
  "name": "demo",
  "lockfileVersion": 3,
  "packages": {
    "": {
      "name": "demo",
      "version": "1.0.0"
    },
    "node_modules/@scope/widget": {
      "version": "2.3.4",
      "resolved": "https://registry.npmjs.org/@scope/widget/-/widget-2.3.4.tgz",
      "integrity": "sha512-demo"
    },
    "node_modules/lodash": {
      "version": "4.17.21",
      "resolved": "https://registry.npmjs.org/lodash/-/lodash-4.17.21.tgz",
      "integrity": "sha512-demo"
    }
  }
}
```

- [ ] **Step 2: Write failing parser tests**

Create tests in `parser.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::parse_package_lock;

    #[test]
    fn parses_lockfile_v3_packages() {
        let content = include_str!("../tests/fixtures/package-lock.json");
        let packages = parse_package_lock(content).unwrap();

        assert_eq!(packages.len(), 2);
        assert_eq!(packages[0].name, "@scope/widget");
        assert_eq!(packages[0].version, "2.3.4");
        assert_eq!(packages[1].name, "lodash");
        assert_eq!(packages[1].version, "4.17.21");
    }
}
```

- [ ] **Step 3: Run tests to verify failure**

Run: `cargo test -p lord-of-dx-ring-of-npm`

Expected: FAIL because `parse_package_lock` is missing.

- [ ] **Step 4: Implement npm parser and adapter**

`parser.rs`:

```rust
use serde::Deserialize;
use std::collections::BTreeMap;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NpmPackage {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PackageLock {
    lockfile_version: u8,
    packages: BTreeMap<String, LockedPackage>,
}

#[derive(Debug, Deserialize)]
struct LockedPackage {
    name: Option<String>,
    version: Option<String>,
}

#[derive(Debug, Error)]
pub enum NpmParseError {
    #[error("failed to parse package-lock.json: {0}")]
    Json(String),
    #[error("unsupported npm lockfile version {0}; supported versions are 2 and 3")]
    UnsupportedVersion(u8),
}

pub fn parse_package_lock(content: &str) -> Result<Vec<NpmPackage>, NpmParseError> {
    let lock: PackageLock =
        serde_json::from_str(content).map_err(|error| NpmParseError::Json(error.to_string()))?;

    if lock.lockfile_version != 2 && lock.lockfile_version != 3 {
        return Err(NpmParseError::UnsupportedVersion(lock.lockfile_version));
    }

    let mut packages = Vec::new();

    for (path, package) in lock.packages {
        if path.is_empty() {
            continue;
        }

        if let Some(version) = package.version {
            let name = package.name.unwrap_or_else(|| package_name_from_node_modules_path(&path));
            packages.push(NpmPackage { name, version });
        }
    }

    Ok(packages)
}

fn package_name_from_node_modules_path(path: &str) -> String {
    path.rsplit("node_modules/")
        .next()
        .unwrap_or(path)
        .to_string()
}
```

`lib.rs`:

```rust
use std::{fs, path::Path};

use lord_of_dx_ring_of_power::Component;

mod parser;
mod registry;

pub use parser::{parse_package_lock, NpmPackage, NpmParseError};

pub async fn components_from_package_lock(path: &Path) -> Result<Vec<Component>, NpmError> {
    let content = fs::read_to_string(path)?;
    let packages = parse_package_lock(&content)?;

    Ok(packages.into_iter().map(component_from_package).collect())
}

fn component_from_package(package: NpmPackage) -> Component {
    let purl = format!("pkg:npm/{}@{}", package.name, package.version);
    Component::new("npm", &package.name, &package.version, &purl)
}

#[derive(Debug, thiserror::Error)]
pub enum NpmError {
    #[error("failed to read package-lock.json: {0}")]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Parse(#[from] NpmParseError),
}
```

`registry.rs`:

```rust
pub const NPM_REGISTRY_BASE: &str = "https://registry.npmjs.org";
```

- [ ] **Step 5: Run tests**

Run: `cargo test -p lord-of-dx-ring-of-npm`

Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add crates/lord-of-dx-ring-of-npm
git commit -m "feat: parse npm package lockfiles"
```

---

### Task 5: Implement Auto-Discovery CLI

**Files:**
- Modify: `crates/lord-of-dx-cli/src/lib.rs`
- Modify: `crates/lord-of-dx-cli/src/main.rs`
- Create: `crates/lord-of-dx-cli/tests/cli.rs`

- [ ] **Step 1: Write failing CLI tests**

`tests/cli.rs`:

```rust
use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;

#[test]
fn fails_when_no_supported_lockfiles_exist() {
    let temp = tempfile::tempdir().unwrap();

    let mut cmd = Command::cargo_bin("lordofdx").unwrap();
    cmd.arg("--path").arg(temp.path());

    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("no supported lockfiles found"));
}

#[test]
fn writes_json_bom_for_multiple_lockfiles() {
    let temp = tempfile::tempdir().unwrap();
    fs::write(
        temp.path().join("Gemfile.lock"),
        "GEM\n  remote: https://rubygems.org/\n  specs:\n    rake (13.0.6)\n\nPLATFORMS\n  ruby\n",
    )
    .unwrap();
    fs::write(
        temp.path().join("package-lock.json"),
        r#"{"lockfileVersion":3,"packages":{"":{"name":"demo","version":"1.0.0"},"node_modules/lodash":{"version":"4.17.21"}}}"#,
    )
    .unwrap();

    let output = temp.path().join("bom.json");
    let mut cmd = Command::cargo_bin("lordofdx").unwrap();
    cmd.arg("--path")
        .arg(temp.path())
        .arg("--output")
        .arg(&output)
        .arg("--format")
        .arg("json");

    cmd.assert().success();

    let content = fs::read_to_string(output).unwrap();
    assert!(content.contains(r#""purl": "pkg:gem/rake@13.0.6""#));
    assert!(content.contains(r#""purl": "pkg:npm/lodash@4.17.21""#));
}
```

- [ ] **Step 2: Run tests to verify failure**

Run: `cargo test -p lord-of-dx-cli`

Expected: FAIL because CLI does not parse args or scan lockfiles.

- [ ] **Step 3: Implement CLI**

`lib.rs`:

```rust
use std::{fs, path::PathBuf};

use anyhow::{bail, Context, Result};
use clap::{Parser, ValueEnum};
use lord_of_dx_ring_of_power::{build_bom_content, Component, OutputFormat};

#[derive(Debug, Parser)]
#[command(name = "lordofdx")]
pub struct Args {
    #[arg(short, long, default_value = ".")]
    pub path: PathBuf,
    #[arg(short, long)]
    pub output: Option<PathBuf>,
    #[arg(short, long, value_enum, default_value_t = CliFormat::Json)]
    pub format: CliFormat,
    #[arg(short, long)]
    pub verbose: bool,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum CliFormat {
    Json,
    Xml,
}

pub fn run_blocking() -> Result<()> {
    let args = Args::parse();
    let runtime = tokio::runtime::Runtime::new()?;
    runtime.block_on(run(args))
}

pub async fn run(args: Args) -> Result<()> {
    let mut components: Vec<Component> = Vec::new();
    let gemfile = args.path.join("Gemfile.lock");
    let package_lock = args.path.join("package-lock.json");

    if gemfile.exists() {
        components.extend(lord_of_dx_ring_of_rubygem::components_from_gemfile_lock(&gemfile).await?);
    }

    if package_lock.exists() {
        components.extend(lord_of_dx_ring_of_npm::components_from_package_lock(&package_lock).await?);
    }

    if components.is_empty() {
        bail!("no supported lockfiles found in {}", args.path.display());
    }

    let format = match args.format {
        CliFormat::Json => OutputFormat::Json,
        CliFormat::Xml => OutputFormat::Xml,
    };
    let content = build_bom_content(components, format)?;
    let output = args.output.unwrap_or_else(|| match args.format {
        CliFormat::Json => args.path.join("bom.json"),
        CliFormat::Xml => args.path.join("bom.xml"),
    });

    fs::write(&output, content)
        .with_context(|| format!("failed to write BOM file {}", output.display()))?;

    if args.verbose {
        eprintln!("wrote {}", output.display());
    }

    Ok(())
}
```

- [ ] **Step 4: Run CLI tests**

Run: `cargo test -p lord-of-dx-cli`

Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/lord-of-dx-cli
git commit -m "feat: add auto-discovery CLI"
```

---

### Task 6: Add Non-Fatal Registry Enrichment

**Files:**
- Modify: `crates/lord-of-dx-ring-of-rubygem/src/registry.rs`
- Modify: `crates/lord-of-dx-ring-of-rubygem/src/lib.rs`
- Modify: `crates/lord-of-dx-ring-of-npm/src/registry.rs`
- Modify: `crates/lord-of-dx-ring-of-npm/src/lib.rs`

- [ ] **Step 1: Write failing registry mapping tests**

Ruby test in `registry.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::{metadata_to_component, RubyGemVersion};

    #[test]
    fn maps_rubygems_metadata_to_component_fields() {
        let mut component = lord_of_dx_ring_of_power::Component::new(
            "gem",
            "rake",
            "13.0.6",
            "pkg:gem/rake@13.0.6",
        );
        let metadata = RubyGemVersion {
            authors: "Hiroshi SHIBATA".to_string(),
            summary: "Ruby build program".to_string(),
            sha: "abc123".to_string(),
            licenses: Some(vec!["MIT".to_string()]),
        };

        metadata_to_component(&mut component, metadata);

        assert_eq!(component.author.as_deref(), Some("Hiroshi SHIBATA"));
        assert_eq!(component.description.as_deref(), Some("Ruby build program"));
        assert_eq!(component.hashes[0].alg, "SHA-256");
    }
}
```

npm test in `registry.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::{metadata_to_component, NpmVersionMetadata};

    #[test]
    fn maps_npm_metadata_to_component_fields() {
        let mut component = lord_of_dx_ring_of_power::Component::new(
            "npm",
            "lodash",
            "4.17.21",
            "pkg:npm/lodash@4.17.21",
        );
        let metadata = NpmVersionMetadata {
            description: Some("Lodash modular utilities.".to_string()),
            license: Some("MIT".to_string()),
        };

        metadata_to_component(&mut component, metadata);

        assert_eq!(component.description.as_deref(), Some("Lodash modular utilities."));
        assert_eq!(component.licenses.len(), 1);
    }
}
```

- [ ] **Step 2: Run tests to verify failure**

Run: `cargo test -p lord-of-dx-ring-of-rubygem -p lord-of-dx-ring-of-npm`

Expected: FAIL because registry metadata structs and mapping functions do not exist.

- [ ] **Step 3: Implement metadata mapping without making network mandatory**

Ruby `registry.rs`:

```rust
use lord_of_dx_ring_of_power::{Component, Hash, License};
use serde::Deserialize;

pub const RUBYGEMS_API_BASE: &str = "https://rubygems.org";

#[derive(Debug, Deserialize)]
pub struct RubyGemVersion {
    pub authors: String,
    pub summary: String,
    pub sha: String,
    pub licenses: Option<Vec<String>>,
}

pub fn metadata_to_component(component: &mut Component, metadata: RubyGemVersion) {
    component.author = Some(metadata.authors);
    component.description = Some(metadata.summary);
    if !metadata.sha.is_empty() {
        component.hashes.push(Hash {
            alg: "SHA-256".to_string(),
            content: metadata.sha,
        });
    }
    if let Some(licenses) = metadata.licenses {
        component
            .licenses
            .extend(licenses.into_iter().map(License::Named));
    }
}

pub async fn enrich_component(client: &reqwest::Client, component: &mut Component) {
    let url = format!("{RUBYGEMS_API_BASE}/api/v1/versions/{}.json", component.name);
    let response = client.get(url).send().await;
    let Ok(response) = response else {
        return;
    };
    let Ok(versions) = response.json::<Vec<RubyGemVersionResponse>>().await else {
        return;
    };
    if let Some(metadata) = versions
        .into_iter()
        .find(|item| item.number == component.version)
        .map(RubyGemVersion::from)
    {
        metadata_to_component(component, metadata);
    }
}

#[derive(Debug, Deserialize)]
struct RubyGemVersionResponse {
    authors: String,
    number: String,
    summary: String,
    sha: String,
    licenses: Option<Vec<String>>,
}

impl From<RubyGemVersionResponse> for RubyGemVersion {
    fn from(value: RubyGemVersionResponse) -> Self {
        Self {
            authors: value.authors,
            summary: value.summary,
            sha: value.sha,
            licenses: value.licenses,
        }
    }
}
```

npm `registry.rs`:

```rust
use lord_of_dx_ring_of_power::{Component, License};
use serde::Deserialize;
use std::collections::BTreeMap;

pub const NPM_REGISTRY_BASE: &str = "https://registry.npmjs.org";

#[derive(Debug, Clone, Deserialize)]
pub struct NpmVersionMetadata {
    pub description: Option<String>,
    pub license: Option<String>,
}

pub fn metadata_to_component(component: &mut Component, metadata: NpmVersionMetadata) {
    component.description = metadata.description;
    if let Some(license) = metadata.license {
        component.licenses.push(License::Named(license));
    }
}

pub async fn enrich_component(client: &reqwest::Client, component: &mut Component) {
    let encoded_name = urlencoding::encode(&component.name);
    let url = format!("{NPM_REGISTRY_BASE}/{encoded_name}");
    let response = client.get(url).send().await;
    let Ok(response) = response else {
        return;
    };
    let Ok(package) = response.json::<NpmPackageMetadata>().await else {
        return;
    };
    if let Some(metadata) = package.versions.get(&component.version).cloned() {
        metadata_to_component(component, metadata);
    }
}

#[derive(Debug, Deserialize)]
struct NpmPackageMetadata {
    versions: BTreeMap<String, NpmVersionMetadata>,
}
```

- [ ] **Step 4: Integrate enrichment into ecosystem adapters**

Ruby `lib.rs`:

```rust
use std::{fs, path::Path};

use lord_of_dx_ring_of_power::Component;

mod parser;
mod registry;

pub use parser::{parse_gemfile_lock, RubyPackage, RubyParseError};

pub async fn components_from_gemfile_lock(path: &Path) -> Result<Vec<Component>, RubyError> {
    let content = fs::read_to_string(path)?;
    let packages = parse_gemfile_lock(&content)?;
    let client = reqwest::Client::new();
    let mut components = Vec::new();

    for package in packages {
        let mut component = component_from_package(package);
        registry::enrich_component(&client, &mut component).await;
        components.push(component);
    }

    Ok(components)
}

fn component_from_package(package: RubyPackage) -> Component {
    let purl = match &package.platform {
        Some(platform) => format!("pkg:gem/{}@{}?platform={}", package.name, package.version, platform),
        None => format!("pkg:gem/{}@{}", package.name, package.version),
    };

    Component::new("gem", &package.name, &package.version, &purl)
}

#[derive(Debug, thiserror::Error)]
pub enum RubyError {
    #[error("failed to read Gemfile.lock: {0}")]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Parse(#[from] RubyParseError),
}
```

npm `lib.rs`:

```rust
use std::{fs, path::Path};

use lord_of_dx_ring_of_power::Component;

mod parser;
mod registry;

pub use parser::{parse_package_lock, NpmPackage, NpmParseError};

pub async fn components_from_package_lock(path: &Path) -> Result<Vec<Component>, NpmError> {
    let content = fs::read_to_string(path)?;
    let packages = parse_package_lock(&content)?;
    let client = reqwest::Client::new();
    let mut components = Vec::new();

    for package in packages {
        let mut component = component_from_package(package);
        registry::enrich_component(&client, &mut component).await;
        components.push(component);
    }

    Ok(components)
}

fn component_from_package(package: NpmPackage) -> Component {
    let purl = format!("pkg:npm/{}@{}", package.name, package.version);
    Component::new("npm", &package.name, &package.version, &purl)
}

#[derive(Debug, thiserror::Error)]
pub enum NpmError {
    #[error("failed to read package-lock.json: {0}")]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Parse(#[from] NpmParseError),
}
```

- [ ] **Step 5: Run tests**

Run: `cargo test --workspace`

Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add crates/lord-of-dx-ring-of-rubygem crates/lord-of-dx-ring-of-npm
git commit -m "feat: add non-fatal registry enrichment"
```

---

### Task 7: Add End-To-End Integration Tests

**Files:**
- Create: `crates/lord-of-dx-cli/tests/mixed_project.rs`

- [ ] **Step 1: Write mixed project tests**

`crates/lord-of-dx-cli/tests/mixed_project.rs`:

```rust
use assert_cmd::Command;
use std::fs;

#[test]
fn mixed_project_writes_one_combined_xml_bom() {
    let temp = tempfile::tempdir().unwrap();
    fs::write(
        temp.path().join("Gemfile.lock"),
        "GEM\n  remote: https://rubygems.org/\n  specs:\n    rake (13.0.6)\n\nPLATFORMS\n  ruby\n",
    )
    .unwrap();
    fs::write(
        temp.path().join("package-lock.json"),
        r#"{"lockfileVersion":3,"packages":{"":{"name":"demo","version":"1.0.0"},"node_modules/lodash":{"version":"4.17.21"}}}"#,
    )
    .unwrap();

    let output = temp.path().join("bom.xml");
    let mut cmd = Command::cargo_bin("lordofdx").unwrap();
    cmd.arg("--path")
        .arg(temp.path())
        .arg("--output")
        .arg(&output)
        .arg("--format")
        .arg("xml");

    cmd.assert().success();

    let content = fs::read_to_string(output).unwrap();
    assert!(content.contains("<name>rake</name>"));
    assert!(content.contains("<purl>pkg:gem/rake@13.0.6</purl>"));
    assert!(content.contains("<name>lodash</name>"));
    assert!(content.contains("<purl>pkg:npm/lodash@4.17.21</purl>"));
}
```

- [ ] **Step 2: Run integration tests**

Run: `cargo test --workspace`

Expected: PASS.

- [ ] **Step 3: Commit**

```bash
git add crates/lord-of-dx-cli/tests
git commit -m "test: cover mixed lockfile projects"
```

---

### Task 8: Documentation And Final Verification

**Files:**
- Create: `README.md`
- Modify: `docs/superpowers/specs/2026-04-25-multi-ecosystem-sbom-design.md` only if implementation intentionally differs from the approved design.

- [ ] **Step 1: Add user README**

`README.md`:

```markdown
# Lord of DX

`lordofdx` generates CycloneDX SBOM files from existing dependency lockfiles.

The MVP supports:

- Ruby `Gemfile.lock`
- npm `package-lock.json` lockfile versions 2 and 3
- CycloneDX JSON output
- CycloneDX XML output

It does not run package managers or modify projects. It reads existing lockfiles and combines all supported lockfiles found in a project into one BOM.

## Usage

```shell
cargo run -p lord-of-dx-cli -- --path /path/to/project --format json
cargo run -p lord-of-dx-cli -- --path /path/to/project --output /tmp/bom.xml --format xml
```

The executable name is `lordofdx`.
```

- [ ] **Step 2: Run formatting**

Run: `cargo fmt --all -- --check`

Expected: PASS. If it fails, run `cargo fmt --all`, then rerun the check.

- [ ] **Step 3: Run tests**

Run: `cargo test --workspace`

Expected: PASS.

- [ ] **Step 4: Run clippy**

Run: `cargo clippy --workspace --all-targets -- -D warnings`

Expected: PASS.

- [ ] **Step 5: Commit docs**

```bash
git add README.md
git commit -m "docs: add lordofdx usage"
```
