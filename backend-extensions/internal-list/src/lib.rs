#![allow(clippy::default_constructed_unit_structs)]
#![allow(unused_imports)]

use shared::extensions::{ConstructedExtension, distr::MetadataToml};
use std::sync::Arc;

pub fn list() -> Vec<ConstructedExtension> {
    vec![
        ConstructedExtension {
            metadata_toml: MetadataToml {
                package_name: "gg.arix.theme".to_string(),
                name: "My Extension".to_string(),
                panel_version: semver::VersionReq::parse(">=1.1.3").unwrap(),
                license_text: None,
            },
            package_name: "gg.arix.theme",
            description: "Calagopus Extension Template 1 - Completely empty.",
            authors: &["You", "Me"],
            version: semver::Version::parse("1.0.0").unwrap(),
            extension: Arc::new(gg_arix_theme::ExtensionStruct::default()),
        },
    ]
}
