//! Follow a branch of a git repository

use eyre::{Result, eyre};
use git2::{Direction, Remote};
use serde::{Deserialize, Serialize};
use url::Url;

use crate::sources::Source;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Git {
    /// repository url
    pub url: String,
    /// branch to follow
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
}

impl Git {
    /// create a git source directly
    pub fn new(url: &str, branch: Option<&str>) -> Self {
        match branch {
            Some(ref x) => Self {
                url: url.to_string(),
                branch: Some(x.to_string()),
            },
            None => match extract_branch(url) {
                Some(x) => Self {
                    url: url.to_string(),
                    branch: Some(x),
                },
                None => Self {
                    url: url.to_string(),
                    branch: get_default_branch(url).ok(),
                },
            },
        }
    }
}

impl Source for Git {
    /// Same as `git ls-remote <url> refs/heads/<branch>`, without git.
    fn latest(&self) -> Result<String> {
        let mut remote = Remote::create_detached(self.url.as_str())?;
        remote.connect(Direction::Fetch)?;
        let branch = match self.branch {
            Some(ref x) => x,
            None => &get_default_branch(&self.url)?,
        };
        let wanted = format!("refs/heads/{}", branch);
        let rev = remote
            .list()?
            .iter()
            .find(|head| head.name() == wanted)
            .map(|head| head.oid().to_string())
            .ok_or_else(|| eyre!("branch {} not found in {}", branch, self.url))?;
        Ok(rev)
    }

    fn nurl_args(&self, rev: &str) -> Vec<String> {
        vec![self.url.clone(), rev.to_owned()]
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
fn extract_branch(url: &str) -> Option<String> {
    let parsed = Url::parse(url).ok()?;

    let host = parsed.host_str()?;
    let segments: Vec<&str> = parsed.path_segments()?.collect();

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

fn get_default_branch(url: &str) -> Result<String> {
    let mut remote = Remote::create_detached(url)?;
    remote.connect(Direction::Fetch)?;
    let buf = remote.default_branch()?;
    let default_branch =
        std::str::from_utf8(&buf).map_err(|_| git2::Error::from_str("Invalid branch name"))?;
    Ok(default_branch.to_string())
}
