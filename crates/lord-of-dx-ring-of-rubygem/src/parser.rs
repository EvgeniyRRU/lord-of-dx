use regex::Regex;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RubyPackage {
    pub name: String,
    pub version: String,
    pub platform: Option<String>,
}

#[derive(Debug, Error)]
pub enum RubyParseError {
    #[error("invalid Gemfile.lock parser regex: {0}")]
    Regex(String),
}

pub fn parse_gemfile_lock(content: &str) -> Result<Vec<RubyPackage>, RubyParseError> {
    let section =
        Regex::new(r"^[A-Z]+$").map_err(|error| RubyParseError::Regex(error.to_string()))?;
    let spec = Regex::new(r"^\s{4}(\S+?)\s+\((\S+?)\)$")
        .map_err(|error| RubyParseError::Regex(error.to_string()))?;
    let mut in_gem_section = false;
    let mut packages = Vec::new();

    for line in content.lines() {
        if section.is_match(line) {
            if line == "GEM" {
                in_gem_section = true;
            } else if in_gem_section {
                break;
            }
            continue;
        }

        if in_gem_section {
            if let Some(captures) = spec.captures(line) {
                let (version, platform) = split_version(captures.get(2).unwrap().as_str());
                packages.push(RubyPackage {
                    name: captures.get(1).unwrap().as_str().to_string(),
                    version,
                    platform,
                });
            }
        }
    }

    Ok(packages)
}

fn split_version(value: &str) -> (String, Option<String>) {
    match value.split_once('-') {
        Some((version, platform)) => (version.to_string(), Some(platform.to_string())),
        None => (value.to_string(), None),
    }
}

#[cfg(test)]
mod tests {
    use super::parse_gemfile_lock;

    #[test]
    fn parses_gem_section_and_platform() {
        let content = include_str!("../tests/fixtures/Gemfile.lock");
        let packages = parse_gemfile_lock(content).unwrap();

        assert_eq!(packages.len(), 3);
        assert_eq!(packages[0].name, "actionpack");
        assert_eq!(packages[0].version, "7.0.8.4");
        assert_eq!(packages[0].platform, None);
        assert_eq!(packages[1].name, "nokogiri");
        assert_eq!(packages[1].version, "1.16.5");
        assert_eq!(packages[1].platform.as_deref(), Some("arm64-darwin"));
        assert_eq!(packages[2].name, "rake");
        assert_eq!(packages[2].version, "13.0.6");
        assert_eq!(packages[2].platform, None);
    }
}
