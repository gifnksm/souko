use std::path::Path;

use gix_discover::repository::Kind;

use crate::domain::{
    model::{path_buf_pair::PathBufPair, path_like::PathLike},
    port::repo_probe::{RepoProbe, RepoProbeError, RepoProbeResult},
};

#[derive(Debug)]
pub(in crate::infrastructure) struct GixRepoProbe {}

impl GixRepoProbe {
    pub(in crate::infrastructure) fn new() -> Self {
        Self {}
    }
}

impl RepoProbe for GixRepoProbe {
    fn probe(&self, path: &dyn PathLike) -> Result<RepoProbeResult, RepoProbeError> {
        let real_path = path.as_real_path();
        if let Some(kind) = is_git(&real_path.join(gix_discover::DOT_GIT_DIR))? {
            return Ok(RepoProbeResult {
                is_bare: kind.is_bare(),
            });
        }
        if let Some(kind) = is_git(real_path)? {
            return Ok(RepoProbeResult {
                is_bare: kind.is_bare(),
            });
        }
        Err(RepoProbeError::NotARepo {
            path: PathBufPair::new(path),
        })
    }
}

fn is_git(path: &Path) -> Result<Option<Kind>, RepoProbeError> {
    match gix_discover::is_git(path) {
        Ok(kind) => Ok(Some(kind)),
        Err(err) if err.is_not_found() => Ok(None),
        Err(err) => Err(RepoProbeError::Backend(err.into())),
    }
}
