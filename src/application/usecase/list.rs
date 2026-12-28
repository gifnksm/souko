use std::{path::PathBuf, sync::Arc};

use color_eyre::eyre::eyre;
use jiff::{SignedDuration, Timestamp};
use snafu::{IntoError as _, ResultExt as _, Snafu};

use crate::{
    domain::{
        model::{
            path_buf_pair::PathBufPair,
            path_like::PathLike,
            repo::CanonicalRepo,
            root::{CanonicalRoot, Root},
        },
        port::{
            Ports,
            path_canonicalizer::{PathCanonicalizer, PathCanonicalizerError},
            repo_cache::RepoCache,
        },
        service::repo_scan::{OwnedEntry, RepoScanService, Repos, ResolveRepoError},
    },
    error::BoxedError,
    util::error::FormatErrorChain as _,
};

#[derive(Debug, Clone)]
pub(crate) struct ListOptions {
    pub(crate) cache_expire_duration: SignedDuration,
}

impl Default for ListOptions {
    fn default() -> Self {
        Self {
            cache_expire_duration: SignedDuration::from_hours(3 * 24),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct ListContext {
    pub(crate) now: Timestamp,
    pub(crate) repo_cache_path: PathBufPair,
}

#[derive(Debug)]
pub(crate) struct ListRootInput {
    pub(crate) allow_missing_root: bool,
    pub(crate) visit_hidden_dirs: bool,
    pub(crate) visit_repo_subdirs: bool,
    pub(crate) include_bare_repo: bool,
    pub(crate) root: Root,
}

#[derive(Debug, Snafu)]
pub(crate) enum ListUsecaseError {
    #[snafu(display("root `{root_name}` does not exist: {}", path.display()))]
    RootNotExist {
        root_name: String,
        path: PathBufPair,
    },
    #[snafu(display("failed to get canonical path of root `{root_name}`"))]
    CanonicalizeRoot {
        root_name: String,
        source: BoxedError,
    },
    #[snafu(display("failed to scan repositories under root `{root_name}`"))]
    RepoScan {
        root_name: String,
        source: BoxedError,
    },
    #[snafu(display("failed to resolve repository under root `{root_name}`: {}", relative_path.display()))]
    ResolveRepo {
        root_name: String,
        relative_path: PathBuf,
        source: ResolveRepoError,
    },
}

#[derive(Debug)]
pub(crate) struct ListUsecase {
    path_canonicalizer: Arc<dyn PathCanonicalizer>,
    repo_cache: Arc<dyn RepoCache>,
    repo_scan_service: RepoScanService,
}

impl ListUsecase {
    pub(crate) fn new(ports: &Ports) -> Self {
        Self {
            path_canonicalizer: Arc::clone(&ports.path_canonicalizer),
            repo_cache: Arc::clone(&ports.repo_cache),
            repo_scan_service: RepoScanService::new(ports),
        }
    }

    pub(crate) fn list_repos<I>(
        &self,
        roots: I,
        context: ListContext,
        options: ListOptions,
    ) -> ListRoots<'_, I::IntoIter>
    where
        I: IntoIterator<Item = ListRootInput>,
    {
        self.load_repo_cache(&context, &options);
        ListRoots {
            usecase: self,
            path_canonicalizer: Arc::clone(&self.path_canonicalizer),
            repo_cache: Arc::clone(&self.repo_cache),
            repo_scan_service: self.repo_scan_service.clone(),
            context,
            roots: roots.into_iter(),
        }
    }

    fn load_repo_cache(&self, context: &ListContext, options: &ListOptions) {
        if let Err(err) = self.repo_cache.load(
            &context.repo_cache_path,
            context.now,
            options.cache_expire_duration,
        ) {
            let err = eyre!(err).wrap_err(format!(
                "failed to load repo cache ({})",
                context.repo_cache_path.display()
            ));
            tracing::warn!("{}", err.format_error_chain());
            self.repo_cache.clear();
        }
    }

    fn persist_repo_cache(&self, context: &ListContext) {
        if let Err(err) = self.repo_cache.persist(&context.repo_cache_path) {
            let err = eyre!(err).wrap_err(format!(
                "failed to store repo cache ({})",
                context.repo_cache_path.display()
            ));
            tracing::warn!("{}", err.format_error_chain());
        }
    }
}

#[derive(Debug)]
pub(crate) struct ListRoots<'a, I> {
    usecase: &'a ListUsecase,
    path_canonicalizer: Arc<dyn PathCanonicalizer>,
    repo_cache: Arc<dyn RepoCache>,
    repo_scan_service: RepoScanService,
    context: ListContext,
    roots: I,
}

impl<I> Drop for ListRoots<'_, I> {
    fn drop(&mut self) {
        self.usecase.persist_repo_cache(&self.context);
    }
}

impl<I> ListRoots<'_, I> {
    fn canonicalize_root(&self, root: &Root) -> Result<CanonicalRoot, ListUsecaseError> {
        let canonical_path =
            self.path_canonicalizer
                .canonicalize(root.path())
                .map_err(|source| match source {
                    PathCanonicalizerError::PathNotFound { path } => RootNotExistSnafu {
                        root_name: root.name(),
                        path,
                    }
                    .build(),
                    PathCanonicalizerError::Backend { source } => CanonicalizeRootSnafu {
                        root_name: root.name(),
                    }
                    .into_error(source),
                })?;
        let canonical_root = CanonicalRoot::new(root.clone(), canonical_path);
        Ok(canonical_root)
    }
}

impl<I> Iterator for ListRoots<'_, I>
where
    I: Iterator<Item = ListRootInput>,
{
    type Item = Result<ListRoot, ListUsecaseError>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let input = self.roots.next()?;
            return match self.canonicalize_root(&input.root) {
                Ok(root) => Some(Ok(ListRoot {
                    repo_cache: Arc::clone(&self.repo_cache),
                    repo_scan: self.repo_scan_service.clone(),
                    visit_hidden_dirs: input.visit_hidden_dirs,
                    visit_repo_subdirs: input.visit_repo_subdirs,
                    include_bare_repo: input.include_bare_repo,
                    root,
                })),
                Err(ListUsecaseError::RootNotExist { .. }) if input.allow_missing_root => continue,
                Err(e) => Some(Err(e)),
            };
        }
    }
}

#[derive(Debug)]
pub(crate) struct ListRoot {
    repo_scan: RepoScanService,
    repo_cache: Arc<dyn RepoCache>,
    visit_hidden_dirs: bool,
    visit_repo_subdirs: bool,
    include_bare_repo: bool,
    root: CanonicalRoot,
}

impl ListRoot {
    pub(crate) fn root(&self) -> &CanonicalRoot {
        &self.root
    }

    pub(crate) fn repos(&self) -> Result<ListRepos, ListUsecaseError> {
        let mut repos = self.repo_scan.repos(&self.root).context(RepoScanSnafu {
            root_name: self.root.name(),
        })?;
        if !self.visit_hidden_dirs {
            repos.filter_entry(|e| !e.is_hidden());
        }
        Ok(ListRepos {
            repo_cache: Arc::clone(&self.repo_cache),
            visit_repo_subdirs: self.visit_repo_subdirs,
            include_bare_repo: self.include_bare_repo,
            root: self.root.clone(),
            repos,
        })
    }
}

#[derive(Debug)]
pub(crate) struct ListRepos {
    repo_cache: Arc<dyn RepoCache>,
    visit_repo_subdirs: bool,
    include_bare_repo: bool,
    root: CanonicalRoot,
    repos: Repos,
}

impl ListRepos {
    fn entry_to_repo(&self, entry: &OwnedEntry) -> Result<Option<CanonicalRepo>, ListUsecaseError> {
        let cache_entry = self.repo_cache.entry(entry.root(), entry.relative_path());
        if let Some(repo) = cache_entry.get() {
            // TODO: check if the repo is still valid (e.g. by checking the mtime of the .git directory)
            return Ok(Some(repo));
        }

        match entry.resolve_repo().with_context(|_| ResolveRepoSnafu {
            root_name: entry.root().name(),
            relative_path: entry.relative_path(),
        })? {
            Some(repo) => {
                cache_entry.publish(repo.clone());
                Ok(Some(repo))
            }
            None => Ok(None),
        }
    }
}

impl Iterator for ListRepos {
    type Item = Result<CanonicalRepo, ListUsecaseError>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let entry = itry!(self.repos.next()?.context(RepoScanSnafu {
                root_name: self.root.name(),
            }));
            let Some(repo) = itry!(self.entry_to_repo(&entry)) else {
                tracing::trace!("skipping non-git-repository: {}", entry.path().display());
                continue;
            };
            if !self.visit_repo_subdirs {
                self.repos.skip_subdir();
            }
            if !self.include_bare_repo && repo.bare() {
                tracing::trace!("skipping bare repo: {}", repo.path().display());
                continue;
            }
            return Some(Ok(repo));
        }
    }
}
