// src/analysis/manifest.rs
use crate::analysis::{AndroidManifest, Permission, Component, IntentFilter};
use anyhow::Result;
use quick_xml::de::from_str;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct ManifestXml {
    #[serde(default)]
    #[serde(rename = "@package")]
    package: String,
    #[serde(default)]
    #[serde(rename = "@android:versionCode")]
    version_code: String,
    #[serde(default)]
    #[serde(rename = "@android:versionName")]
    version_name: String,
    #[serde(default)]
    #[serde(rename = "uses-sdk")]
    uses_sdk: Option<UseSdk>,
    #[serde(default)]
    #[serde(rename = "uses-permission")]
    uses_permissions: Vec<UsesPermission>,
    #[serde(default)]
    #[serde(rename = "application")]
    application: Option<Application>,
}

#[derive(Debug, Deserialize)]
struct UseSdk {
    #[serde(default)]
    #[serde(rename = "@android:minSdkVersion")]
    min_sdk: String,
    #[serde(default)]
    #[serde(rename = "@android:targetSdkVersion")]
    target_sdk: String,
}

#[derive(Debug, Deserialize)]
struct UsesPermission {
    #[serde(default)]
    #[serde(rename = "@android:name")]
    name: String,
    #[serde(default)]
    #[serde(rename = "@android:protectionLevel")]
    protection_level: String,
}

#[derive(Debug, Deserialize)]
struct Application {
    #[serde(default)]
    #[serde(rename = "activity")]
    activities: Vec<ComponentXml>,
    #[serde(default)]
    #[serde(rename = "service")]
    services: Vec<ComponentXml>,
    #[serde(default)]
    #[serde(rename = "receiver")]
    receivers: Vec<ComponentXml>,
    #[serde(default)]
    #[serde(rename = "provider")]
    providers: Vec<ComponentXml>,
}

#[derive(Debug, Deserialize)]
struct ComponentXml {
    #[serde(default)]
    #[serde(rename = "@android:name")]
    name: String,
    #[serde(default)]
    #[serde(rename = "@android:exported")]
    exported: String,
    #[serde(default)]
    #[serde(rename = "@android:enabled")]
    enabled: String,
    #[serde(default)]
    #[serde(rename = "intent-filter")]
    intent_filters: Vec<IntentFilterXml>,
}

#[derive(Debug, Deserialize)]
struct IntentFilterXml {
    #[serde(default)]
    #[serde(rename = "action")]
    actions: Vec<NamedXml>,
    #[serde(default)]
    #[serde(rename = "category")]
    categories: Vec<NamedXml>,
    #[serde(default)]
    #[serde(rename = "data")]
    data: Vec<DataXml>,
}

#[derive(Debug, Deserialize)]
struct NamedXml {
    #[serde(default)]
    #[serde(rename = "@android:name")]
    name: String,
}

#[derive(Debug, Deserialize)]
struct DataXml {
    #[serde(default)]
    #[serde(rename = "@android:scheme")]
    scheme: String,
}

pub struct ManifestParser;

impl ManifestParser {
    pub fn parse(xml_content: &str) -> Result<AndroidManifest> {
        let manifest_xml: ManifestXml = from_str(xml_content)?;

        let version_code = manifest_xml
            .version_code
            .parse::<u32>()
            .unwrap_or(1);
        
        let (min_sdk, target_sdk) = if let Some(sdk) = manifest_xml.uses_sdk {
            (
                sdk.min_sdk.parse::<u32>().unwrap_or(14),
                sdk.target_sdk.parse::<u32>().unwrap_or(31),
            )
        } else {
            (14, 31)
        };

        let permissions = manifest_xml
            .uses_permissions
            .into_iter()
            .map(|p| Permission {
                name: p.name,
                protection_level: p.protection_level.unwrap_or_else(|| "normal".to_string()),
            })
            .collect();

        let (activities, services, broadcast_receivers, content_providers) =
            if let Some(app) = manifest_xml.application {
                (
                    Self::parse_components(&manifest_xml.package, app.activities),
                    Self::parse_components(&manifest_xml.package, app.services),
                    Self::parse_components(&manifest_xml.package, app.receivers),
                    Self::parse_components(&manifest_xml.package, app.providers),
                )
            } else {
                (Vec::new(), Vec::new(), Vec::new(), Vec::new())
            };

        Ok(AndroidManifest {
            package_name: manifest_xml.package,
            version_code,
            version_name: manifest_xml.version_name,
            target_sdk,
            min_sdk,
            permissions,
            activities,
            services,
            broadcast_receivers,
            content_providers,
        })
    }

    fn parse_components(package: &str, components_xml: Vec<ComponentXml>) -> Vec<Component> {
        components_xml
            .into_iter()
            .map(|c| {
                let full_name = if c.name.starts_with('.') {
                    format!("{}{}", package, c.name)
                } else if !c.name.contains('.') {
                    format!("{}.{}", package, c.name)
                } else {
                    c.name.clone()
                };

                Component {
                    name: c.name,
                    full_name,
                    exported: c.exported.parse().unwrap_or(false),
                    enabled: c.enabled.parse().unwrap_or(true),
                    intent_filters: c
                        .intent_filters
                        .into_iter()
                        .map(|if_xml| IntentFilter {
                            actions: if_xml.actions.into_iter().map(|a| a.name).collect(),
                            categories: if_xml.categories.into_iter().map(|c| c.name).collect(),
                            data_schemes: if_xml.data.into_iter().map(|d| d.scheme).collect(),
                        })
                        .collect(),
                }
            })
            .collect()
    }
}
