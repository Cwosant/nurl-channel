//! minimal `git ls-remote` over smart http (protocol v2), without libgit2

use eyre::{Result, WrapErr, bail, eyre};
use ureq::Agent;
use ureq::tls::{TlsConfig, TlsProvider};

/// create a minimal ureq Agent
/// allows minimizing ureq
fn tls_agent() -> Agent {
    let config = Agent::config_builder()
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .build(),
        )
        .build();
    Agent::new_with_config(config)
}

/// a ref advertised by the remote
pub struct Ref {
    pub oid:String,
    pub name:String,
    /// target, for symbolic refs like HEAD
    pub symref:Option<String>,
}

/// append one pkt-line
fn pkt(out:&mut Vec<u8>, data:&str) {
    out.extend(format!("{:04x}", data.len() + 4).bytes());
    out.extend(data.bytes());
}

/// data lines of a pkt-line stream (flush/delim packets are skipped)
fn pkt_lines(mut buf:&[u8]) -> Result<Vec<&str>> {
    let mut lines = Vec::new();
    while buf.len() >= 4 {
        let len = usize::from_str_radix(std::str::from_utf8(&buf[..4])?, 16)?;
        if len < 4 {
            buf = &buf[4..];
            continue;
        }
        let data = buf.get(4..len).ok_or_else(|| eyre!("truncated pkt-line"))?;
        lines.push(std::str::from_utf8(data)?.trim_end_matches('\n'));
        buf = &buf[len..];
    }
    Ok(lines)
}

/// list the refs of `url` that start with one of `prefixes`
pub fn ls_remote(url:&str, prefixes:&[&str]) -> Result<Vec<Ref>> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        bail!("only http(s) remotes are supported without the `git2` feature: {url}");
    }
    let base = url.trim_end_matches('/');
    let agent = tls_agent();

    // capability advertisement
    let endpoint = format!("{base}/info/refs?service=git-upload-pack");
    let adv = agent
        .get(&endpoint)
        .header("Git-Protocol", "version=2")
        .header("User-Agent", "git/2")
        .call()
        .wrap_err_with(|| format!("GET {endpoint}"))?
        .into_body()
        .read_to_vec()?;
    if !pkt_lines(&adv)?.contains(&"version 2") {
        bail!("{url} does not support git protocol v2");
    }

    // ls-refs command
    let mut req = Vec::new();
    pkt(&mut req, "command=ls-refs\n");
    pkt(&mut req, "agent=git/2\n");
    req.extend(b"0001");
    pkt(&mut req, "symrefs\n");
    for prefix in prefixes {
        pkt(&mut req, &format!("ref-prefix {prefix}\n"));
    }
    req.extend(b"0000");

    let endpoint = format!("{base}/git-upload-pack");
    let body = agent
        .post(&endpoint)
        .header("Git-Protocol", "version=2")
        .header("User-Agent", "git/2")
        .header("Content-Type", "application/x-git-upload-pack-request")
        .header("Accept", "application/x-git-upload-pack-result")
        .send(&req[..])
        .wrap_err_with(|| format!("POST {endpoint}"))?
        .into_body()
        .read_to_vec()?;

    pkt_lines(&body)?
        .into_iter()
        .map(|line| {
            let mut it = line.split(' ');
            let oid = it.next().ok_or_else(|| eyre!("bad ref line: {line}"))?;
            let name = it.next().ok_or_else(|| eyre!("bad ref line: {line}"))?;
            let symref = it
                .find_map(|a| a.strip_prefix("symref-target:"))
                .map(str::to_owned);
            Ok(Ref {
                oid:oid.to_owned(),
                name:name.to_owned(),
                symref,
            })
        })
        .collect()
}
