use std::{fs, path::Path, time::Duration};

use lord_of_dx_ring_of_power::{Component, Warning};

mod parser;
mod registry;

pub use parser::{NpmPackage, NpmParseError, parse_package_lock};
pub use registry::NPM_REGISTRY_BASE;

const REGISTRY_REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
const CONCURRENT_ENRICHMENT_REQUESTS: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NpmComponents {
    pub components: Vec<Component>,
    pub warnings: Vec<Warning>,
}

pub async fn components_from_package_lock(path: &Path) -> Result<NpmComponents, NpmError> {
    let content = fs::read_to_string(path)?;
    let packages = parse_package_lock(&content)?;
    let Some(client) = registry_client() else {
        let components = components_from_packages_without_enrichment(packages);
        let warnings = components
            .iter()
            .map(|component| Warning {
                package: component.purl.clone(),
                message: "registry client could not be created".to_string(),
            })
            .collect();
        return Ok(NpmComponents {
            components,
            warnings,
        });
    };
    let mut components = Vec::new();
    let mut warnings = Vec::new();
    let mut packages = packages.into_iter();

    loop {
        let batch = packages
            .by_ref()
            .take(CONCURRENT_ENRICHMENT_REQUESTS)
            .collect::<Vec<_>>();
        if batch.is_empty() {
            break;
        }

        let handles = batch
            .into_iter()
            .map(|package| {
                let client = client.clone();
                let component = component_from_package(package);
                let fallback = component.clone();
                let handle = tokio::spawn(async move {
                    let mut component = component;
                    let warning = registry::enrich_component(&client, &mut component).await;
                    (component, warning)
                });
                (handle, fallback)
            })
            .collect::<Vec<_>>();

        for (handle, fallback) in handles {
            match handle.await {
                Ok((component, warning)) => {
                    if let Some(warning) = warning {
                        warnings.push(warning);
                    }
                    components.push(component);
                }
                Err(_) => {
                    warnings.push(Warning {
                        package: fallback.purl.clone(),
                        message: "registry enrichment task failed".to_string(),
                    });
                    components.push(fallback);
                }
            }
        }
    }

    Ok(NpmComponents {
        components,
        warnings,
    })
}

#[doc(hidden)]
pub fn components_from_package_lock_without_enrichment(
    path: &Path,
) -> Result<Vec<Component>, NpmError> {
    let content = fs::read_to_string(path)?;
    let packages = parse_package_lock(&content)?;

    Ok(components_from_packages_without_enrichment(packages))
}

fn registry_client() -> Option<reqwest::Client> {
    reqwest::Client::builder()
        .timeout(REGISTRY_REQUEST_TIMEOUT)
        .build()
        .ok()
}

fn components_from_packages_without_enrichment(packages: Vec<NpmPackage>) -> Vec<Component> {
    packages.into_iter().map(component_from_package).collect()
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

    use super::components_from_package_lock_without_enrichment;

    #[test]
    fn creates_components_from_package_lock() {
        let path = Path::new("tests/fixtures/package-lock.json");
        let components = components_from_package_lock_without_enrichment(path).unwrap();

        assert_eq!(components.len(), 2);
        assert_eq!(components[0].ecosystem, "npm");
        assert_eq!(components[0].name, "@scope/widget");
        assert_eq!(components[0].version, "2.3.4");
        assert_eq!(components[0].purl, "pkg:npm/%40scope/widget@2.3.4");
        assert_eq!(components[1].purl, "pkg:npm/lodash@4.17.21");
    }
}
