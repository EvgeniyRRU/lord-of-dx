use lord_of_dx_ring_of_power::{Component, Hash, License, Warning};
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
    platform: Option<&str>,
) -> Option<Warning> {
    let url = format!("{base_url}/api/v1/versions/{}.json", component.name);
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
    let versions = response.json::<Vec<RubyGemVersionResponse>>().await;
    let Ok(versions) = versions else {
        return Some(warning(component, "registry response JSON was invalid"));
    };
    if let Some(metadata) = metadata_for_requested_version(versions, &component.version, platform) {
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
    platform: Option<&str>,
) -> Option<Warning> {
    enrich_component_from_base_url(client, component, RUBYGEMS_API_BASE, platform).await
}

#[derive(Debug, Deserialize)]
struct RubyGemVersionResponse {
    authors: String,
    number: String,
    platform: Option<String>,
    summary: String,
    sha: String,
    licenses: Option<Vec<String>>,
}

fn matches_requested_version(
    item: &RubyGemVersionResponse,
    version: &str,
    platform: Option<&str>,
) -> bool {
    if item.number != version {
        return false;
    }

    match platform {
        Some(platform) => item.platform.as_deref() == Some(platform),
        None => item.platform.as_deref().unwrap_or("ruby") == "ruby",
    }
}

fn metadata_for_requested_version(
    versions: Vec<RubyGemVersionResponse>,
    version: &str,
    platform: Option<&str>,
) -> Option<RubyGemVersion> {
    versions
        .into_iter()
        .find(|item| matches_requested_version(item, version, platform))
        .map(RubyGemVersion::from)
}

fn warning(component: &Component, message: &str) -> Warning {
    Warning {
        package: component.purl.clone(),
        message: message.to_string(),
    }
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
    use super::{
        RubyGemVersion, RubyGemVersionResponse, enrich_component_from_base_url,
        metadata_for_requested_version, metadata_to_component,
    };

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

        let warning =
            enrich_component_from_base_url(&client, &mut component, &server.uri(), None).await;

        assert_eq!(component, lockfile_component());
        assert!(warning.is_some());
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

        let warning =
            enrich_component_from_base_url(&client, &mut component, &server.uri(), None).await;

        assert_eq!(component, lockfile_component());
        assert!(warning.is_some());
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

        let warning =
            enrich_component_from_base_url(&client, &mut component, &server.uri(), None).await;

        assert_eq!(component, lockfile_component());
        assert!(warning.is_some());
    }

    #[test]
    fn selects_platform_specific_rubygems_metadata() {
        let versions = vec![
            RubyGemVersionResponse {
                authors: "Nokogiri Team".to_string(),
                number: "1.16.5".to_string(),
                platform: Some("ruby".to_string()),
                summary: "source build".to_string(),
                sha: "ruby-sha".to_string(),
                licenses: Some(vec!["MIT".to_string()]),
            },
            RubyGemVersionResponse {
                authors: "Nokogiri Team".to_string(),
                number: "1.16.5".to_string(),
                platform: Some("arm64-darwin".to_string()),
                summary: "darwin build".to_string(),
                sha: "darwin-sha".to_string(),
                licenses: Some(vec!["MIT".to_string()]),
            },
        ];

        let metadata =
            metadata_for_requested_version(versions, "1.16.5", Some("arm64-darwin")).unwrap();

        assert_eq!(metadata.summary, "darwin build");
        assert_eq!(metadata.sha, "darwin-sha");
    }
}
