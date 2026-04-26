use std::{fs, path::Path};

use lord_of_dx_ring_of_power::Component;

mod parser;
mod registry;

pub use parser::{RubyPackage, RubyParseError, parse_gemfile_lock};
pub use registry::RUBYGEMS_API_BASE;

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

    use super::components_from_gemfile_lock;

    #[tokio::test]
    async fn creates_components_from_gemfile_lock() {
        let path = Path::new("tests/fixtures/Gemfile.lock");
        let components = components_from_gemfile_lock(path).await.unwrap();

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
