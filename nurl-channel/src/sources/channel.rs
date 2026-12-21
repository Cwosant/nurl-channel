//! Follow a channel link.
//!
//! A channel url redirects to the real tarball. The version is in that url.
use eyre::{Result, WrapErr};
use nurl::tls_agent;
use serde::{Deserialize, Serialize};
use ureq::ResponseExt;

use crate::sources::Source;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Channel {
    /// channel link, e.g. <https://channels.nixos.org/nixos-26.05/nixexprs.tar.xz>
    pub url:String,
}

impl Channel {
    /// shortcut ctr
    pub fn new(url:&str) -> Self {
        Self {
            url:url.to_string(),
        }
    }
}

impl Source for Channel {
    /// Follow the redirections and return the final url
    fn latest(&self) -> Result<String> {
        let mut attempt = 1;
        loop {
            match tls_agent().head(&self.url).call() {
                Ok(response) => return Ok(response.get_uri().to_string()),
                // transient network errors (broken pipe, reset) : try again
                Err(ureq::Error::Io(_)) if attempt < 3 => attempt += 1,
                Err(e) => return Err(e).wrap_err_with(|| format!("HEAD {}", self.url)),
            }
        }
    }

    /// `nurl` will pick fetchzip
    fn nurl_args(&self, rev:&str) -> Vec<String> {
        vec![rev.to_owned()]
    }

    /// default name of the channel is either
    fn name(&self) -> &str {
        if self.url.contains("channels.nixos.org/nixos") {
            return "nixpkgs";
        }
        let filename = self
            .url
            .split(['?', '#'])
            .next()
            .unwrap_or("") // remove queries
            .split('/')
            .next_back()
            .unwrap_or(""); // get last part
        // remove extensions
        filename.split('.').next().unwrap_or(filename)
    }
}
