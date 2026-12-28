use std::sync::Arc;

use crate::{
    domain::port::Ports,
    infrastructure::{
        fs::{FsDirEditor, FsDirWalker, FsPathCanonicalizer},
        git_cli::{GitCliRepoClone, GitCliRepoOrigin},
        gix::GixRepoProbe,
        persistence::JsonRepoCache,
    },
};

mod fs;
mod git_cli;
mod gix;
mod persistence;

pub(crate) fn ports() -> Ports {
    Ports {
        path_canonicalizer: Arc::new(FsPathCanonicalizer::new()),
        dir_walker: Arc::new(FsDirWalker::new()),
        dir_editor: Arc::new(FsDirEditor::new()),
        repo_clone: Arc::new(GitCliRepoClone::new()),
        repo_probe: Arc::new(GixRepoProbe::new()),
        repo_origin: Arc::new(GitCliRepoOrigin::new()),
        repo_cache: Arc::new(JsonRepoCache::new()),
    }
}
