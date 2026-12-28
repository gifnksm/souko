use std::fmt::Debug;

use crate::domain::model::path_like::PathLike;

pub(crate) trait RepoOrigin: Debug {
    /// Returns the locally configured fetch URL for `origin`.
    ///
    /// The URL retains its spelling before Git applies URL rewrites. Returns `None` if
    /// the local configuration has no fetch URL.
    fn origin(
        &self,
        path: &dyn PathLike,
    ) -> Result<Option<String>, Box<dyn std::error::Error + Send + Sync + 'static>>;
}

#[cfg(test)]
mod tests {
    use super::*;

    // Assert object safety for trait object.
    const _: Option<&dyn RepoOrigin> = None;
}
