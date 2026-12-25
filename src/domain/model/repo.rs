use std::path::{Path, PathBuf};

use super::{path_buf_pair::PathBufPair, root::Root};

#[derive(Debug, Clone)]
pub(crate) struct Repo {
    relative_path: PathBuf,
    path: PathBufPair,
    bare: bool,
}

impl Repo {
    pub(crate) fn from_relative_path(root: &Root, relative_path: PathBuf, bare: bool) -> Self {
        let path = root.path().join(&relative_path);
        Self {
            relative_path,
            path,
            bare,
        }
    }

    pub(crate) fn relative_path(&self) -> &Path {
        &self.relative_path
    }

    pub(crate) fn path(&self) -> &PathBufPair {
        &self.path
    }

    pub(crate) fn bare(&self) -> bool {
        self.bare
    }
}

#[derive(Debug, Clone)]
pub(crate) struct CanonicalRepo {
    inner: Repo,
    canonical_path: PathBuf,
}

impl CanonicalRepo {
    pub(crate) fn new(repo: Repo, canonical_path: PathBuf) -> Self {
        Self {
            inner: repo,
            canonical_path,
        }
    }

    pub(crate) fn relative_path(&self) -> &Path {
        self.inner.relative_path()
    }

    pub(crate) fn path(&self) -> &PathBufPair {
        self.inner.path()
    }

    pub(crate) fn bare(&self) -> bool {
        self.inner.bare()
    }

    pub(crate) fn canonical_path(&self) -> &Path {
        &self.canonical_path
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::model::path_like::PathLike;

    #[test]
    fn from_relative_path_joins_root() {
        let root_path = PathBuf::from("/home/user/test");
        let root_display_path = PathBuf::from("~/test");
        let root = Root::new(
            "test".into(),
            PathBufPair::from_pair(root_path, root_display_path),
        );

        let relative_path = Path::new("example.com/owner/repo");
        let repo = Repo::from_relative_path(&root, relative_path.to_owned(), false);
        assert_eq!(repo.relative_path(), relative_path);
        assert_eq!(
            repo.path().as_real_path(),
            root.path().as_real_path().join(relative_path)
        );
        assert_eq!(
            repo.path().as_display_path(),
            root.path().as_display_path().join(relative_path)
        );
    }
}
