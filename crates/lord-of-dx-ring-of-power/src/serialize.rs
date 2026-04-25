use std::collections::BTreeMap;

use uuid::Uuid;

use crate::{
    Component, CoreError,
    bom::{Bom, XmlBom},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Json,
    Xml,
}

pub fn build_bom_content(
    components: Vec<Component>,
    format: OutputFormat,
) -> Result<String, CoreError> {
    let components = deduplicate_by_purl(components);
    let serial_number = format!("urn:uuid:{}", Uuid::new_v4());

    match format {
        OutputFormat::Json => serde_json::to_string_pretty(&Bom::new(components, serial_number))
            .map_err(|error| CoreError::Serialize(error.to_string())),
        OutputFormat::Xml => quick_xml::se::to_string(&XmlBom::new(components, serial_number))
            .map_err(|error| CoreError::Serialize(error.to_string())),
    }
}

fn deduplicate_by_purl(components: Vec<Component>) -> Vec<Component> {
    let mut by_purl = BTreeMap::new();

    for component in components {
        by_purl.entry(component.purl.clone()).or_insert(component);
    }

    by_purl.into_values().collect()
}

#[cfg(test)]
mod tests {
    use crate::{Component, Hash, License, OutputFormat, build_bom_content};

    #[test]
    fn json_deduplicates_components_by_purl() {
        let components = vec![
            Component::new("gem", "rake", "13.0.6", "pkg:gem/rake@13.0.6"),
            Component::new("gem", "rake", "13.0.6", "pkg:gem/rake@13.0.6"),
            Component::new("npm", "rake", "13.0.6", "pkg:npm/rake@13.0.6"),
        ];

        let json = build_bom_content(components, OutputFormat::Json).unwrap();

        assert!(json.contains(r#""bomFormat": "CycloneDX""#));
        assert_eq!(json.matches(r#""purl": "pkg:gem/rake@13.0.6""#).count(), 1);
        assert_eq!(json.matches(r#""purl": "pkg:npm/rake@13.0.6""#).count(), 1);
    }

    #[test]
    fn xml_contains_cyclonedx_components() {
        let mut component = Component::new("gem", "rake", "13.0.6", "pkg:gem/rake@13.0.6");
        component.licenses.push(License::Named("MIT".to_string()));
        component.hashes.push(Hash {
            alg: "SHA-256".to_string(),
            content: "abc123".to_string(),
        });

        let xml = build_bom_content(vec![component], OutputFormat::Xml).unwrap();

        assert!(xml.contains("<bom"));
        assert!(!xml.contains("<bomFormat>"));
        assert!(xml.contains(r#"specVersion="1.5""#));
        assert!(xml.contains(r#"<component type="library">"#));
        assert!(xml.contains("<name>rake</name>"));
        assert!(xml.contains("<purl>pkg:gem/rake@13.0.6</purl>"));
        assert!(xml.contains(r#"<hash alg="SHA-256">abc123</hash>"#));
    }
}
