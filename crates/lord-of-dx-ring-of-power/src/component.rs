use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component {
    pub ecosystem: String,
    pub name: String,
    pub version: String,
    pub purl: String,
    pub author: Option<String>,
    pub description: Option<String>,
    pub licenses: Vec<License>,
    pub hashes: Vec<Hash>,
}

impl Component {
    pub fn new(ecosystem: &str, name: &str, version: &str, purl: &str) -> Self {
        Self {
            ecosystem: ecosystem.to_string(),
            name: name.to_string(),
            version: version.to_string(),
            purl: purl.to_string(),
            author: None,
            description: None,
            licenses: Vec::new(),
            hashes: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum License {
    Spdx(String),
    Named(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Hash {
    pub alg: String,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warning {
    pub package: String,
    pub message: String,
}
