//! Define tools for manifest operations

use super::pin::Record;
use crate::check_name;
use crate::sources::Source;
use eyre::Result;

/// The status of a manifest Entry
#[derive(Clone)]
pub enum Status {
    UpToDate(String),
    UpdateAvailable(/* old */ String, /* new */ String),
    InvalidOutput(/* exists */ bool),
}

/// did the command change the manifest/output ?
/// more verbose than a simple bool
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome<T> {
    Change(T),
    NoChange(T),
}

impl<T> Outcome<T> {
    pub const fn is_change(&self) -> bool {
        matches!(self, Self::Change(_))
    }

    pub const fn unwrap(&self) -> &T {
        match self {
            Self::NoChange(x) | Self::Change(x) => x,
        }
    }

    pub fn into_inner(self) -> T {
        match self {
            Self::NoChange(x) | Self::Change(x) => x,
        }
    }

    pub fn result(self) -> Result<T> {
        Ok(self.into_inner())
    }

    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Outcome<U> {
        match self {
            Self::Change(x) => Outcome::Change(f(x)),
            Self::NoChange(x) => Outcome::NoChange(f(x)),
        }
    }
}

/// a named struct to represent a pair in the manifest
pub struct Entry {
    #[serde(flatten)]
    pub source: Pin,
    /// what was fetched last
    #[serde(default)]
    pub fetched: Option<String>,
    //
    #[serde(default)]
    pub last_updated: u64,
    //
    #[serde(default)]
    pub last_notified: u64,
    // where the file is saved
    #[serde(default)]
    pub output: Output,
}

impl Entry {
    /// CTR
    pub fn new(source: Pin, output: Option<impl Into<Output>>) -> Self {
        let rev = source.latest();
        Self {
            source: source.clone(),
            fetched: match rev {
                Ok(x) => Some(x),
                _ => None,
            },
            last_updated: timestamp(), // right when creating it
            last_notified: 0,          //UNIX_EPOCH -> 1/1/70 -> just like the nix store
            output: match output {
                Some(x) => x.into(),
                None => {
                    let filename = source.name();
                    Output::new_default(PathBuf::from(format!("{filename}.nix")))
                }
            },
        }
    }

    /// return true if updated, false otherwise, error if encountered a problem
    pub fn update(&mut self, rev: &Option<String>, force: bool) -> Result<bool> {
        // get new revision
        let new_rev = match rev {
            None => Some(self.source.latest()?),
            x => x.clone(),
        };
        // handle non forced case
        if !force {
            // skip when nothing changed and the file exists
            if self.fetched == new_rev && self.output.exists() {
                return Ok(false);
            }
        }
        // update and write output
        self.fetched = new_rev;
        self.last_updated = timestamp();
        self.write()?;
        Ok(true)
    }

    /// write the entry output, as is
    pub fn write(&self) -> Result<()> {
        self.output
            .write(&self.source, self.fetched.as_deref().unwrap_or(""))
    }
}
