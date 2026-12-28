use std::{fmt::Debug, path::PathBuf};

use snafu::Snafu;

use crate::{
    domain::model::{path_buf_pair::PathBufPair, path_like::PathLike},
    error::BoxedError,
};

#[derive(Debug, Snafu)]
pub(crate) enum PathCanonicalizerError {
    #[snafu(display("path not found: {}", path.display()))]
    PathNotFound { path: PathBufPair },
    #[snafu(transparent)]
    Backend { source: BoxedError },
}

pub(crate) trait PathCanonicalizer: Debug {
    fn canonicalize(&self, path: &dyn PathLike) -> Result<PathBuf, PathCanonicalizerError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    // Assert object safety for trait object.
    const _: Option<&dyn PathCanonicalizer> = None;
}
