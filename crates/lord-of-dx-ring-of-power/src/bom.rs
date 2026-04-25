use serde::Serialize;

use crate::{Component, Hash, License};

#[derive(Debug, Serialize)]
#[serde(rename = "bom")]
#[serde(rename_all = "camelCase")]
pub(crate) struct Bom {
    pub bom_format: String,
    pub spec_version: String,
    pub serial_number: String,
    pub version: u8,
    pub components: Vec<BomComponent>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BomComponent {
    #[serde(rename = "type")]
    pub component_type: String,
    pub name: String,
    pub version: String,
    pub purl: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub licenses: Vec<BomLicense>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub hashes: Vec<Hash>,
}

#[derive(Debug, Serialize)]
pub(crate) struct BomLicense {
    pub license: BomLicenseValue,
}

#[derive(Debug, Serialize)]
pub(crate) struct BomLicenseValue {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl Bom {
    pub(crate) fn new(components: Vec<Component>, serial_number: String) -> Self {
        Self {
            bom_format: "CycloneDX".to_string(),
            spec_version: "1.5".to_string(),
            serial_number,
            version: 1,
            components: components.into_iter().map(BomComponent::from).collect(),
        }
    }
}

impl From<Component> for BomComponent {
    fn from(component: Component) -> Self {
        Self {
            component_type: "library".to_string(),
            name: component.name,
            version: component.version,
            purl: component.purl,
            author: component.author,
            description: component.description,
            licenses: component
                .licenses
                .into_iter()
                .map(BomLicense::from)
                .collect(),
            hashes: component.hashes,
        }
    }
}

impl From<License> for BomLicense {
    fn from(license: License) -> Self {
        let license = match license {
            License::Spdx(id) => BomLicenseValue {
                id: Some(id),
                name: None,
            },
            License::Named(name) => BomLicenseValue {
                id: None,
                name: Some(name),
            },
        };

        Self { license }
    }
}
