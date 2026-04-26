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

pub async fn enrich_component_from_base_url(
    client: &reqwest::Client,
    component: &mut Component,
    base_url: &str,
) {
    let url = format!("{base_url}/api/v1/versions/{}.json", component.name);
    let response = client.get(url).send().await;
    let Ok(response) = response else { return };
    let Ok(response) = response.error_for_status() else {
        return;
    };
    let versions = response.json::<Vec<RubyGemVersionResponse>>().await;
    let Ok(versions) = versions else { return };
    if let Some(metadata) = versions
        .into_iter()
        .find(|item| item.number == component.version)
        .map(RubyGemVersion::from)
    {
        metadata_to_component(component, metadata);
    }
}

pub async fn enrich_component(client: &reqwest::Client, component: &mut Component) {
    enrich_component_from_base_url(client, component, RUBYGEMS_API_BASE).await;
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

#[cfg(test)]
mod tests {
    use super::{RubyGemVersion, enrich_component_from_base_url, metadata_to_component};

    fn lockfile_component() -> lord_of_dx_ring_of_power::Component {
        lord_of_dx_ring_of_power::Component::new("gem", "rake", "13.0.6", "pkg:gem/rake@13.0.6")
    }

    #[test]
    fn maps_rubygems_metadata_to_component_fields() {
        let mut component = lockfile_component();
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
        assert_eq!(component.hashes[0].content, "abc123");
        assert!(matches!(
            component.licenses.first(),
            Some(lord_of_dx_ring_of_power::License::Named(value)) if value == "MIT"
        ));
    }

    #[tokio::test]
    async fn keeps_lockfile_component_when_rubygems_request_fails() {
        use wiremock::{
            Mock, ResponseTemplate,
            matchers::{method, path},
        };

        let server = wiremock::MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v1/versions/rake.json"))
            .respond_with(ResponseTemplate::new(500).set_body_string(
                r#"[{"authors":"Hiroshi SHIBATA","number":"13.0.6","summary":"Ruby build program","sha":"abc123","licenses":["MIT"]}]"#,
            ))
            .mount(&server)
            .await;
        let client = reqwest::Client::new();
        let mut component = lockfile_component();

        enrich_component_from_base_url(&client, &mut component, &server.uri()).await;

        assert_eq!(component, lockfile_component());
    }

    #[tokio::test]
    async fn keeps_lockfile_component_when_rubygems_json_is_invalid() {
        use wiremock::{
            Mock, ResponseTemplate,
            matchers::{method, path},
        };

        let server = wiremock::MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v1/versions/rake.json"))
            .respond_with(ResponseTemplate::new(200).set_body_string("not json"))
            .mount(&server)
            .await;
        let client = reqwest::Client::new();
        let mut component = lockfile_component();

        enrich_component_from_base_url(&client, &mut component, &server.uri()).await;

        assert_eq!(component, lockfile_component());
    }

    #[tokio::test]
    async fn keeps_lockfile_component_when_rubygems_version_is_missing() {
        use wiremock::{
            Mock, ResponseTemplate,
            matchers::{method, path},
        };

        let server = wiremock::MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v1/versions/rake.json"))
            .respond_with(ResponseTemplate::new(200).set_body_string(
                r#"[{"authors":"Hiroshi SHIBATA","number":"12.3.3","summary":"Ruby build program","sha":"abc123","licenses":["MIT"]}]"#,
            ))
            .mount(&server)
            .await;
        let client = reqwest::Client::new();
        let mut component = lockfile_component();

        enrich_component_from_base_url(&client, &mut component, &server.uri()).await;

        assert_eq!(component, lockfile_component());
    }
}
