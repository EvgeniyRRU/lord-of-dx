use std::collections::BTreeMap;

use lord_of_dx_ring_of_power::{Component, License};
use serde::Deserialize;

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
    let Ok(response) = response else { return };
    let package = response.json::<NpmPackageMetadata>().await;
    let Ok(package) = package else { return };
    if let Some(metadata) = package.versions.get(&component.version).cloned() {
        metadata_to_component(component, metadata);
    }
}

#[derive(Debug, Deserialize)]
struct NpmPackageMetadata {
    versions: BTreeMap<String, NpmVersionMetadata>,
}

#[cfg(test)]
mod tests {
    use super::{NpmVersionMetadata, metadata_to_component};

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

        assert_eq!(
            component.description.as_deref(),
            Some("Lodash modular utilities.")
        );
        assert!(matches!(
            component.licenses.first(),
            Some(lord_of_dx_ring_of_power::License::Named(value)) if value == "MIT"
        ));
    }
}
