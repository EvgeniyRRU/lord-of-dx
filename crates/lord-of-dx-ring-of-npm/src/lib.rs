use std::{fs, path::Path};

use lord_of_dx_ring_of_power::Component;

mod parser;
mod registry;

pub use parser::{NpmPackage, NpmParseError, parse_package_lock};
pub use registry::NPM_REGISTRY_BASE;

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
    let purl_name = purl_name_from_package_name(&package.name);
    let purl = format!("pkg:npm/{}@{}", purl_name, package.version);
    Component::new("npm", &package.name, &package.version, &purl)
}

fn purl_name_from_package_name(name: &str) -> String {
    match name.strip_prefix('@') {
        Some(scoped_name) => format!("%40{scoped_name}"),
        None => name.to_string(),
    }
}

#[derive(Debug, thiserror::Error)]
pub enum NpmError {
    #[error("failed to read package-lock.json: {0}")]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Parse(#[from] NpmParseError),
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::components_from_package_lock;

    #[tokio::test]
    async fn creates_components_from_package_lock() {
        let path = Path::new("tests/fixtures/package-lock.json");
        let components = components_from_package_lock(path).await.unwrap();

        assert_eq!(components.len(), 2);
        assert_eq!(components[0].ecosystem, "npm");
        assert_eq!(components[0].name, "@scope/widget");
        assert_eq!(components[0].version, "2.3.4");
        assert_eq!(components[0].purl, "pkg:npm/%40scope/widget@2.3.4");
        assert_eq!(components[1].purl, "pkg:npm/lodash@4.17.21");
    }
}
