use std::collections::BTreeMap;

use lord_of_dx_ring_of_power::{Component, License, Warning};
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

pub async fn enrich_component_from_base_url(
    client: &reqwest::Client,
    component: &mut Component,
    base_url: &str,
) -> Option<Warning> {
    let encoded_name = urlencoding::encode(&component.name);
    let url = format!("{base_url}/{encoded_name}");
    let response = client.get(url).send().await;
    let Ok(response) = response else {
        return Some(warning(component, "registry request failed"));
    };
    let Ok(response) = response.error_for_status() else {
        return Some(warning(
            component,
            "registry returned an unsuccessful status",
        ));
    };
    let package = response.json::<NpmPackageMetadata>().await;
    let Ok(package) = package else {
        return Some(warning(component, "registry response JSON was invalid"));
    };
    if let Some(metadata) = package.versions.get(&component.version).cloned() {
        metadata_to_component(component, metadata);
        return None;
    }

    Some(warning(
        component,
        "registry metadata for version was not found",
    ))
}

pub async fn enrich_component(
    client: &reqwest::Client,
    component: &mut Component,
) -> Option<Warning> {
    enrich_component_from_base_url(client, component, NPM_REGISTRY_BASE).await
}

#[derive(Debug, Deserialize)]
struct NpmPackageMetadata {
    versions: BTreeMap<String, NpmVersionMetadata>,
}

fn warning(component: &Component, message: &str) -> Warning {
    Warning {
        package: component.purl.clone(),
        message: message.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::{NpmVersionMetadata, enrich_component_from_base_url, metadata_to_component};

    fn lockfile_component() -> lord_of_dx_ring_of_power::Component {
        lord_of_dx_ring_of_power::Component::new(
            "npm",
            "lodash",
            "4.17.21",
            "pkg:npm/lodash@4.17.21",
        )
    }

    #[test]
    fn maps_npm_metadata_to_component_fields() {
        let mut component = lockfile_component();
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

    #[tokio::test]
    async fn keeps_lockfile_component_when_npm_request_fails() {
        use wiremock::{
            Mock, ResponseTemplate,
            matchers::{method, path},
        };

        let server = wiremock::MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/lodash"))
            .respond_with(ResponseTemplate::new(500).set_body_string(
                r#"{"versions":{"4.17.21":{"description":"Lodash modular utilities.","license":"MIT"}}}"#,
            ))
            .mount(&server)
            .await;
        let client = reqwest::Client::new();
        let mut component = lockfile_component();

        let warning = enrich_component_from_base_url(&client, &mut component, &server.uri()).await;

        assert_eq!(component, lockfile_component());
        assert!(warning.is_some());
    }

    #[tokio::test]
    async fn keeps_lockfile_component_when_npm_json_is_invalid() {
        use wiremock::{
            Mock, ResponseTemplate,
            matchers::{method, path},
        };

        let server = wiremock::MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/lodash"))
            .respond_with(ResponseTemplate::new(200).set_body_string("not json"))
            .mount(&server)
            .await;
        let client = reqwest::Client::new();
        let mut component = lockfile_component();

        let warning = enrich_component_from_base_url(&client, &mut component, &server.uri()).await;

        assert_eq!(component, lockfile_component());
        assert!(warning.is_some());
    }

    #[tokio::test]
    async fn keeps_lockfile_component_when_npm_version_is_missing() {
        use wiremock::{
            Mock, ResponseTemplate,
            matchers::{method, path},
        };

        let server = wiremock::MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/lodash"))
            .respond_with(ResponseTemplate::new(200).set_body_string(
                r#"{"versions":{"4.17.20":{"description":"Lodash modular utilities.","license":"MIT"}}}"#,
            ))
            .mount(&server)
            .await;
        let client = reqwest::Client::new();
        let mut component = lockfile_component();

        let warning = enrich_component_from_base_url(&client, &mut component, &server.uri()).await;

        assert_eq!(component, lockfile_component());
        assert!(warning.is_some());
    }
}
