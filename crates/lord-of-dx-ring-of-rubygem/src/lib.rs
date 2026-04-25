use std::{fs, path::Path};

use lord_of_dx_ring_of_power::Component;

mod parser;
mod registry;

pub use parser::{RubyPackage, RubyParseError, parse_gemfile_lock};
pub use registry::RUBYGEMS_API_BASE;

pub async fn components_from_gemfile_lock(path: &Path) -> Result<Vec<Component>, RubyError> {
    let content = fs::read_to_string(path)?;
    let packages = parse_gemfile_lock(&content)?;

    Ok(packages.into_iter().map(component_from_package).collect())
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
