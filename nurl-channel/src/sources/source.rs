//! General trait of a source

use eyre::Result;
use nurl::Opts;

/// A source we can follow.
pub trait Source {
    /// Identifier of the newest upstream version.
    /// A commit id for git, the resolved tarball url for a channel
    fn latest(&self) -> Result<String>;

    /// Arguments for `nurl` that fetch the version `rev`
    fn nurl_args(&self, rev:&str) -> Opts;

    /// produce a name for the source
    fn name(&self) -> &str;
}
