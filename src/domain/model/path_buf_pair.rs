use std::path::{Path, PathBuf};

use super::path_like::PathLike;

#[derive(Debug, Default, Clone)]
pub(crate) struct PathBufPair {
    real_path: PathBuf,
    display_path: PathBuf,
}

impl PathBufPair {
    pub(crate) fn new<P>(path: P) -> Self
    where
        P: PathLike,
    {
        Self {
            real_path: path.as_real_path().to_owned(),
            display_path: path.as_display_path().to_owned(),
        }
    }

    pub(crate) fn from_pair(real_path: PathBuf, display_path: PathBuf) -> Self {
        Self {
            real_path,
            display_path,
        }
    }

    pub(crate) fn join(&self, path: &dyn PathLike) -> Self {
        Self {
            real_path: self.real_path.join(path.as_real_path()),
            display_path: self.display_path.join(path.as_display_path()),
        }
    }
}

impl PathLike for PathBufPair {
    fn as_display_path(&self) -> &Path {
        &self.display_path
    }

    fn as_real_path(&self) -> &Path {
        &self.real_path
    }
}

impl From<&PathBufPair> for PathBufPair {
    fn from(value: &PathBufPair) -> Self {
        value.clone()
    }
}
