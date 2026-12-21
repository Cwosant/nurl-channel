//! expose our submodules

// use our submodules
mod channel;
mod git;
#[cfg(not(feature = "git2"))]
mod remote;
mod source;


// expose our types direclty ( implicit "as")
pub use channel::Channel;
pub use git::Git;
pub use source::Source;
