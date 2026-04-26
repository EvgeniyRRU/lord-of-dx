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

pub async fn enrich_component(client: &reqwest::Client, component: &mut Component) {
    let url = format!(
        "{RUBYGEMS_API_BASE}/api/v1/versions/{}.json",
        component.name
    );
    let response = client.get(url).send().await;
    let Ok(response) = response else { return };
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
    use super::{RubyGemVersion, metadata_to_component};

    #[test]
    fn maps_rubygems_metadata_to_component_fields() {
        let mut component = lord_of_dx_ring_of_power::Component::new(
            "gem",
            "rake",
            "13.0.6",
            "pkg:gem/rake@13.0.6",
        );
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
}
