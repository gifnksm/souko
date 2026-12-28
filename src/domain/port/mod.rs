use std::sync::Arc;

use crate::domain::port::{repo_origin::RepoOrigin, repo_probe::RepoProbe};

use self::{
    dir_editor::DirEditor, dir_walker::DirWalker, path_canonicalizer::PathCanonicalizer,
    repo_cache::RepoCache, repo_clone::RepoClone,
};

pub(crate) mod dir_editor;
pub(crate) mod dir_walker;
pub(crate) mod path_canonicalizer;
pub(crate) mod repo_cache;
pub(crate) mod repo_clone;
pub(crate) mod repo_origin;
pub(crate) mod repo_probe;

#[derive(Debug, Clone)]
pub(crate) struct Ports {
    pub(crate) path_canonicalizer: Arc<dyn PathCanonicalizer>,
    pub(crate) dir_walker: Arc<dyn DirWalker>,
    pub(crate) dir_editor: Arc<dyn DirEditor>,
    pub(crate) repo_clone: Arc<dyn RepoClone>,
    pub(crate) repo_probe: Arc<dyn RepoProbe>,
    pub(crate) repo_cache: Arc<dyn RepoCache>,
    pub(crate) repo_origin: Arc<dyn RepoOrigin>,
}
