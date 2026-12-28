use std::fmt::Debug;

use snafu::Snafu;

use crate::{domain::model::path_like::PathLike, error::BoxedError};

#[derive(Debug, Snafu)]
pub(crate) enum RepoProbeError {
    #[snafu(display("not a git repository"))]
    NotARepo,
    #[snafu(transparent)]
    Backend { source: BoxedError },
}

pub(crate) trait RepoProbe: Debug {
    /// Probes the repository at the given path.
    ///
    /// The path must identify the repository itself. Parent directories are outside the
    /// search scope.
    fn probe(&self, path: &dyn PathLike) -> Result<RepoProbeResult, RepoProbeError>;
}

#[derive(Debug)]
pub(crate) struct RepoProbeResult {
    pub(crate) is_bare: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    // Assert object safety for trait object.
    const _: Option<&dyn RepoProbe> = None;
}
