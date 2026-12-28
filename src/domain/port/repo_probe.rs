use std::fmt::Debug;

use crate::domain::model::path_like::PathLike;

#[derive(Debug, thiserror::Error)]
pub(crate) enum RepoProbeError {
    #[error("not a git repository")]
    NotARepo,
    #[error(transparent)]
    Backend(#[from] Box<dyn std::error::Error + Send + Sync + 'static>),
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
