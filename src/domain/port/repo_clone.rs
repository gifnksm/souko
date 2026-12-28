use std::fmt::Debug;

use crate::{domain::model::path_like::PathLike, error::BoxedError};

pub(crate) trait RepoClone: Debug {
    fn clone_repo(&self, source: &str, path: &dyn PathLike, bare: bool) -> Result<(), BoxedError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    // Assert object safety for trait object.
    const _: Option<&dyn RepoClone> = None;
}
