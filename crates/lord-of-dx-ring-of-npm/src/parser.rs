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
            let name = package
                .name
                .unwrap_or_else(|| package_name_from_node_modules_path(&path));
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

#[cfg(test)]
mod tests {
    use super::{NpmParseError, parse_package_lock};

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

    #[test]
    fn parses_lockfile_v2_packages() {
        let content = r#"{
            "lockfileVersion": 2,
            "packages": {
                "": {
                    "name": "demo",
                    "version": "1.0.0"
                },
                "node_modules/left-pad": {
                    "version": "1.3.0"
                }
            }
        }"#;
        let packages = parse_package_lock(content).unwrap();

        assert_eq!(packages.len(), 1);
        assert_eq!(packages[0].name, "left-pad");
        assert_eq!(packages[0].version, "1.3.0");
    }

    #[test]
    fn rejects_unsupported_lockfile_versions() {
        let content = r#"{"lockfileVersion":1,"packages":{}}"#;
        let error = parse_package_lock(content).unwrap_err();

        assert!(matches!(error, NpmParseError::UnsupportedVersion(1)));
    }
}
