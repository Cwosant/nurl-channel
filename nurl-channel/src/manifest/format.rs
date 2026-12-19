//! formats for manifest formatting

use std::ops::{Deref, DerefMut};
use std::path::Path;

use eyre::{Report, Result, bail, eyre};
use serde_json::Value;

/// supported text format
#[derive(Debug, Clone, Copy)]
pub enum Format {
    Json,
    #[cfg(feature = "toml")]
    Toml,
    #[cfg(feature = "yaml")]
    Yaml,
}

/// `serde_json` text
// #[derive(Clone)] ( should already be the case)
pub struct Content(pub Value);
impl Deref for Content {
    type Target = Value;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl DerefMut for Content {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Format {
    pub fn from_path(path: &Path) -> Result<Self> {
        match path.extension().and_then(|e| e.to_str()) {
            Some("json") => Ok(Self::Json),
            #[cfg(feature = "toml")]
            Some("toml") => Ok(Self::Toml),
            #[cfg(feature = "yaml")]
            Some("yaml" | "yml") => Ok(Self::Yaml),
            other => bail!("unsupported manifest format: {other:?}"),
        }
    }

    /// static function to help create iterators
    pub fn iter() -> impl Iterator<Item = Self> {
        [
            Self::Json,
            #[cfg(feature = "toml")]
            Self::Toml,
            #[cfg(feature = "yaml")]
            Self::Yaml,
        ]
        .into_iter()
    }
}

impl Content {
    // turn the string into formatted text
    pub fn parse(text: &str, format: &Format) -> Result<Self> {
        // build from format
        let res = Self(match format {
            Format::Json => serde_json::from_str(text)?,
            #[cfg(feature = "toml")]
            Format::Toml => toml::from_str(text)?,
            #[cfg(feature = "yaml")]
            Format::Yaml => serde_yaml_ng::from_str(text)?,
            // default arm :
            // _ => Err(eyre!("unknown format"))?
        });
        Ok(res)
    }

    /// try to auto detect format by trying each parser
    pub fn try_parse(text: &str) -> Result<Self> {
        for format in Format::iter() {
            let result = Self::parse(text, &format);
            if result.is_ok() {
                return result;
            }
        }
        Err(eyre!("failed to autodetect format of text"))
    }

    /// convert to string according to the desired format
    pub fn to_string(&self, format: &Format) -> Result<String> {
        match format {
            Format::Json => Ok(serde_json::to_string_pretty(&self.0)?),
            #[cfg(feature = "toml")]
            Format::Toml => Ok(toml::to_string_pretty(&self.0)?),
            #[cfg(feature = "yaml")]
            Format::Yaml => Ok(serde_yaml_ng::to_string(&self.0)?),
            // default arm :
            // _ => Err(eyre!("unknown format")),
        }
    }

    /// this will most likely default to json
    pub fn try_to_string(&self) -> Result<String> {
        for format in Format::iter() {
            let result = self.to_string(&format);
            if result.is_ok() {
                return result;
            }
        }
        Err(eyre!("failed to autodetect target format"))
    }
}

// allow "try_into"
impl TryFrom<&str> for Content {
    type Error = Report;

    fn try_from(value: &str) -> Result<Self> {
        Self::try_parse(value)
    }
}

// allow "try_into"
impl TryFrom<&Content> for String {
    type Error = Report;

    fn try_from(value: &Content) -> Result<Self> {
        value.try_to_string()
    }
}
