//! Follow a branch of a git repository

use eyre::{Result, eyre};
use serde::{Deserialize, Serialize};
use url::Url;

use crate::sources::Source;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Git {
    /// repository url
    pub url:String,
    /// branch to follow
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch:Option<String>,
}

impl Git {
    /// create a git source directly
    pub fn new(url:&str, branch:Option<&str>) -> Self {
        match branch {
            Some(ref x) => Self {
                url:url.to_string(),
                branch:Some(x.to_string()),
            },
            None => match extract_branch(url) {
                Some(x) => Self {
                    url:url.to_string(),
                    branch:Some(x),
                },
                None => Self {
                    url:url.to_string(),
                    branch:get_default_branch(url).ok(),
                },
            },
        }
    }
}

impl Source for Git {
    /// Same as `git ls-remote <url> refs/heads/<branch>`, without git.
    fn latest(&self) -> Result<String> {
        match self.branch {
            Some(ref x) => remote_head(&self.url, x),
            None => remote_head(&self.url, &get_default_branch(&self.url)?),
        }
    }

    fn nurl_args(&self, rev:&str) -> nurl::Opts {
        nurl::Opts::new(self.url.clone(), Some(rev.to_owned()))
    }

    fn name(&self) -> &str {
        self.url
            .rsplit('/')
            .next()
            .unwrap_or(&self.url)
            .trim_end_matches(".git")
    }
}

/// helper function to extract branch from url
fn extract_branch(url:&str) -> Option<String> {
    let parsed = Url::parse(url).ok()?;

    let host = parsed.host_str()?;
    let segments:Vec<&str> = parsed.path_segments()?.collect();

    let marker = match host {
        "github.com" => &["tree"][..],
        "gitlab.com" => &["-", "tree"][..],
        _ => return None,
    };

    let pos = segments
        .windows(marker.len())
        .position(|window| window == marker)?;

    segments
        .get(pos + marker.len())
        .filter(|branch| !branch.is_empty())
        .map(|branch| branch.to_string())
}

// --- backend: libgit2 ------------------------------------------------------

#[cfg(feature = "git2")]
fn remote_head(url:&str, branch:&str) -> Result<String> {
    use git2::{Direction, Remote};
    let mut remote = Remote::create_detached(url)?;
    remote.connect(Direction::Fetch)?;
    let wanted = format!("refs/heads/{branch}");
    remote
        .list()?
        .iter()
        .find(|head| head.name() == wanted)
        .map(|head| head.oid().to_string())
        .ok_or_else(|| eyre!("branch {branch} not found in {url}"))
}

#[cfg(feature = "git2")]
fn get_default_branch(url:&str) -> Result<String> {
    use git2::{Direction, Remote};
    let mut remote = Remote::create_detached(url)?;
    remote.connect(Direction::Fetch)?;
    let buf = remote.default_branch()?;
    let name =
        std::str::from_utf8(&buf).map_err(|_| git2::Error::from_str("Invalid branch name"))?;
    Ok(name.strip_prefix("refs/heads/").unwrap_or(name).to_string())
}

// --- backend: ureq ---------------------------------------------------------

#[cfg(not(feature = "git2"))]
fn remote_head(url:&str, branch:&str) -> Result<String> {
    let wanted = format!("refs/heads/{branch}");
    super::remote::ls_remote(url, &[&wanted])?
        .into_iter()
        .find(|r| r.name == wanted)
        .map(|r| r.oid)
        .ok_or_else(|| eyre!("branch {branch} not found in {url}"))
}

#[cfg(not(feature = "git2"))]
fn get_default_branch(url:&str) -> Result<String> {
    super::remote::ls_remote(url, &["HEAD"])?
        .into_iter()
        .find(|r| r.name == "HEAD")
        .and_then(|r| r.symref)
        .and_then(|s| s.strip_prefix("refs/heads/").map(str::to_owned))
        .ok_or_else(|| eyre!("no default branch advertised by {url}"))
}
