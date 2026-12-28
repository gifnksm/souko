use std::sync::Arc;

use crate::{
    application::support::workdir_guard::WorkdirGuard,
    domain::{
        model::{path_buf_pair::PathBufPair, path_like::PathLike as _, query::Query, root::Root},
        port::{
            Ports,
            clone_repo::RepoClone,
            dir_editor::DirEditor,
            repo_origin::RepoOrigin,
            repo_probe::{RepoProbe, RepoProbeError},
        },
    },
};

#[derive(Debug, thiserror::Error)]
pub(crate) enum CloneUsecaseError {
    #[error("failed to create clone destination directory: {}", path.display())]
    CreateCloneDestinationDir {
        path: PathBufPair,
        #[source]
        source: Box<dyn std::error::Error + Send + Sync + 'static>,
    },
    #[error("clone destination directory already exists and is not a git repository: {}", path.display())]
    ExistingDestinationDirIsNotARepo { path: PathBufPair },
    #[error("cannot probe existing clone destination directory: {}", path.display())]
    CannotProbeExistingDestinationDir {
        path: PathBufPair,
        source: Box<dyn std::error::Error + Send + Sync + 'static>,
    },
    #[error(
        "clone destination directory already exists and is a git repository, but its type (bare or non-bare) does not match the expected type"
    )]
    MismatchedExistingDestinationDirRepoType,
    // Do not include the origin URL in the error message, as it may contain sensitive information (e.g., a personal access token).
    #[error(
        "clone destination directory already exists and is a git repository, but its origin URL does not match the expected origin URL"
    )]
    MismatchedExistingDestinationDirOrigin,
    #[error(transparent)]
    CloneRepo(Box<dyn std::error::Error + Send + Sync + 'static>),
}

#[derive(Debug)]
pub(crate) struct CloneUsecase {
    dir_editor: Arc<dyn DirEditor>,
    repo_clone: Arc<dyn RepoClone>,
    repo_probe: Arc<dyn RepoProbe>,
    repo_origin: Arc<dyn RepoOrigin>,
}

#[derive(Debug)]
pub(crate) enum CloneUsecaseResult {
    ClonePerformed,
    AlreadyCloned,
}

impl CloneUsecase {
    pub(crate) fn new(ports: &Ports) -> Self {
        Self {
            dir_editor: Arc::clone(&ports.dir_editor),
            repo_clone: Arc::clone(&ports.repo_clone),
            repo_probe: Arc::clone(&ports.repo_probe),
            repo_origin: Arc::clone(&ports.repo_origin),
        }
    }

    pub(crate) fn clone_repo(
        &self,
        root: &Root,
        query: &Query,
        bare: bool,
    ) -> Result<CloneUsecaseResult, CloneUsecaseError> {
        let clone_path = root.path().join(&query.clone_relative_path());

        let dir_editor = Arc::clone(&self.dir_editor);
        let mut dest_dir = WorkdirGuard::create(dir_editor, &clone_path).map_err(|err| {
            CloneUsecaseError::CreateCloneDestinationDir {
                path: clone_path.clone(),
                source: err,
            }
        })?;

        // Git allows cloning into an existing empty directory. Only a
        // non-empty destination needs to be checked for a matching clone.
        if is_existing_nonempty_destination(&dest_dir, &clone_path)? {
            self.check_existing_repo(query.clone_source(), &clone_path, bare)?;
            return Ok(CloneUsecaseResult::AlreadyCloned);
        }

        self.repo_clone
            .clone_repo(query.clone_source(), &clone_path, bare)
            .map_err(CloneUsecaseError::CloneRepo)?;
        dest_dir.persist();

        Ok(CloneUsecaseResult::ClonePerformed)
    }

    pub(crate) fn check_existing_repo(
        &self,
        clone_source: &str,
        clone_path: &PathBufPair,
        bare: bool,
    ) -> Result<(), CloneUsecaseError> {
        let res = self
            .repo_probe
            .probe(&clone_path)
            .map_err(|source| match source {
                RepoProbeError::NotARepo => CloneUsecaseError::ExistingDestinationDirIsNotARepo {
                    path: clone_path.clone(),
                },
                RepoProbeError::Backend(err) => {
                    CloneUsecaseError::CannotProbeExistingDestinationDir {
                        path: clone_path.clone(),
                        source: err,
                    }
                }
            })?;
        if res.is_bare != bare {
            return Err(CloneUsecaseError::MismatchedExistingDestinationDirRepoType);
        }
        let origin = self.repo_origin.origin(clone_path).map_err(|source| {
            CloneUsecaseError::CannotProbeExistingDestinationDir {
                path: clone_path.clone(),
                source,
            }
        })?;
        if origin.as_deref() != Some(clone_source) {
            return Err(CloneUsecaseError::MismatchedExistingDestinationDirOrigin);
        }
        Ok(())
    }
}

fn is_existing_nonempty_destination(
    dest_dir: &WorkdirGuard,
    clone_path: &PathBufPair,
) -> Result<bool, CloneUsecaseError> {
    if dest_dir.leaf_dir_was_created() {
        return Ok(false);
    }

    let is_empty = dest_dir.leaf_dir_is_empty().map_err(|source| {
        CloneUsecaseError::CannotProbeExistingDestinationDir {
            path: clone_path.clone(),
            source,
        }
    })?;
    Ok(!is_empty)
}
