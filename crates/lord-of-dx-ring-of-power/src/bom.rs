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

#[derive(Debug, Serialize)]
#[serde(rename = "bom")]
#[serde(rename_all = "camelCase")]
pub(crate) struct XmlBom {
    #[serde(rename = "@xmlns")]
    pub xmlns: String,
    #[serde(rename = "@serialNumber")]
    pub serial_number: String,
    #[serde(rename = "@version")]
    pub version: u8,
    #[serde(rename = "@specVersion")]
    pub spec_version: String,
    pub components: XmlComponents,
}

#[derive(Debug, Serialize)]
pub(crate) struct XmlComponents {
    #[serde(rename = "component")]
    pub components: Vec<XmlComponent>,
}

#[derive(Debug, Serialize)]
pub(crate) struct XmlComponent {
    #[serde(rename = "@type")]
    pub component_type: String,
    pub name: String,
    pub version: String,
    pub purl: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub licenses: Option<XmlLicenses>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hashes: Option<XmlHashes>,
}

#[derive(Debug, Serialize)]
pub(crate) struct XmlLicenses {
    #[serde(rename = "license")]
    pub licenses: Vec<XmlLicense>,
}

#[derive(Debug, Serialize)]
pub(crate) struct XmlLicense {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Debug, Serialize)]
pub(crate) struct XmlHashes {
    #[serde(rename = "hash")]
    pub hashes: Vec<XmlHash>,
}

#[derive(Debug, Serialize)]
pub(crate) struct XmlHash {
    #[serde(rename = "@alg")]
    pub alg: String,
    #[serde(rename = "$text")]
    pub content: String,
}

impl XmlBom {
    pub(crate) fn new(components: Vec<Component>, serial_number: String) -> Self {
        Self {
            xmlns: "http://cyclonedx.org/schema/bom/1.5".to_string(),
            serial_number,
            version: 1,
            spec_version: "1.5".to_string(),
            components: XmlComponents {
                components: components.into_iter().map(XmlComponent::from).collect(),
            },
        }
    }
}

impl From<Component> for XmlComponent {
    fn from(component: Component) -> Self {
        Self {
            component_type: "library".to_string(),
            name: component.name,
            version: component.version,
            purl: component.purl,
            author: component.author,
            description: component.description,
            licenses: XmlLicenses::from_licenses(component.licenses),
            hashes: XmlHashes::from_hashes(component.hashes),
        }
    }
}

impl XmlLicenses {
    fn from_licenses(licenses: Vec<License>) -> Option<Self> {
        if licenses.is_empty() {
            return None;
        }

        Some(Self {
            licenses: licenses.into_iter().map(XmlLicense::from).collect(),
        })
    }
}

impl From<License> for XmlLicense {
    fn from(license: License) -> Self {
        match license {
            License::Spdx(id) => Self {
                id: Some(id),
                name: None,
            },
            License::Named(name) => Self {
                id: None,
                name: Some(name),
            },
        }
    }
}

impl XmlHashes {
    fn from_hashes(hashes: Vec<Hash>) -> Option<Self> {
        if hashes.is_empty() {
            return None;
        }

        Some(Self {
            hashes: hashes.into_iter().map(XmlHash::from).collect(),
        })
    }
}

impl From<Hash> for XmlHash {
    fn from(hash: Hash) -> Self {
        Self {
            alg: hash.alg,
            content: hash.content,
        }
    }
}
