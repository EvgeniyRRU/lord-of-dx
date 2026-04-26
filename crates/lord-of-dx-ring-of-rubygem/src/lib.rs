use std::{fs, path::Path, time::Duration};

use lord_of_dx_ring_of_power::{Component, Warning};

mod parser;
mod registry;

pub use parser::{RubyPackage, RubyParseError, parse_gemfile_lock};
pub use registry::RUBYGEMS_API_BASE;

const REGISTRY_REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
const CONCURRENT_ENRICHMENT_REQUESTS: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RubyComponents {
    pub components: Vec<Component>,
    pub warnings: Vec<Warning>,
}

pub async fn components_from_gemfile_lock(path: &Path) -> Result<RubyComponents, RubyError> {
    let content = fs::read_to_string(path)?;
    let packages = parse_gemfile_lock(&content)?;
    let Some(client) = registry_client() else {
        let components = components_from_packages_without_enrichment(packages);
        let warnings = components
            .iter()
            .map(|component| Warning {
                package: component.purl.clone(),
                message: "registry client could not be created".to_string(),
            })
            .collect();
        return Ok(RubyComponents {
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
                let platform = package.platform.clone();
                let component = component_from_package(package);
                let fallback = component.clone();
                let handle = tokio::spawn(async move {
                    let mut component = component;
                    let warning =
                        registry::enrich_component(&client, &mut component, platform.as_deref())
                            .await;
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

    Ok(RubyComponents {
        components,
        warnings,
    })
}

#[doc(hidden)]
pub fn components_from_gemfile_lock_without_enrichment(
    path: &Path,
) -> Result<Vec<Component>, RubyError> {
    let content = fs::read_to_string(path)?;
    let packages = parse_gemfile_lock(&content)?;

    Ok(components_from_packages_without_enrichment(packages))
}

fn registry_client() -> Option<reqwest::Client> {
    reqwest::Client::builder()
        .timeout(REGISTRY_REQUEST_TIMEOUT)
        .build()
        .ok()
}

fn components_from_packages_without_enrichment(packages: Vec<RubyPackage>) -> Vec<Component> {
    packages.into_iter().map(component_from_package).collect()
}

fn component_from_package(package: RubyPackage) -> Component {
    let purl = match &package.platform {
        Some(platform) => format!(
            "pkg:gem/{}@{}?platform={}",
            package.name, package.version, platform
        ),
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

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::components_from_gemfile_lock_without_enrichment;

    #[test]
    fn creates_components_from_gemfile_lock() {
        let path = Path::new("tests/fixtures/Gemfile.lock");
        let components = components_from_gemfile_lock_without_enrichment(path).unwrap();

        assert_eq!(components.len(), 3);
        assert_eq!(components[0].ecosystem, "gem");
        assert_eq!(components[0].name, "actionpack");
        assert_eq!(components[0].version, "7.0.8.4");
        assert_eq!(components[0].purl, "pkg:gem/actionpack@7.0.8.4");
        assert_eq!(
            components[1].purl,
            "pkg:gem/nokogiri@1.16.5?platform=arm64-darwin"
        );
    }
}
