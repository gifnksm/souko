use std::{io, path::PathBuf};

use snafu::{IntoError as _, Snafu};

use crate::domain::{
    model::{path_buf_pair::PathBufPair, path_like::PathLike},
    port::path_canonicalizer::{PathCanonicalizer, PathCanonicalizerError},
};

#[derive(Debug)]
pub(in crate::infrastructure) struct FsPathCanonicalizer {}

impl FsPathCanonicalizer {
    pub(in crate::infrastructure) fn new() -> Self {
        Self {}
    }
}

#[derive(Debug, Snafu)]
enum Error {
    #[snafu(display("failed to get absolute path of {}", path.display()))]
    Canonicalize { path: PathBuf, source: io::Error },
}

impl PathCanonicalizer for FsPathCanonicalizer {
    fn canonicalize(&self, path: &dyn PathLike) -> Result<PathBuf, PathCanonicalizerError> {
        match dunce::canonicalize(path.as_real_path()) {
            Ok(path) => Ok(path),
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                Err(PathCanonicalizerError::PathNotFound {
                    path: PathBufPair::new(path),
                })
            }
            Err(source) => Err(PathCanonicalizerError::Backend {
                source: CanonicalizeSnafu {
                    path: path.as_real_path(),
                }
                .into_error(source)
                .into(),
            }),
        }
    }
}
