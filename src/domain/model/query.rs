use std::{
    collections::{HashMap, HashSet},
    fmt::{self, Display},
    path::{Component, Path, PathBuf},
};

use bstr::{BString, ByteSlice as _};
use gix_url::Scheme as GitScheme;
use serde::Serialize;
use snafu::{OptionExt as _, ResultExt as _, Snafu, ensure};

use crate::domain::model::template::TemplateContext;

use super::{scheme::Scheme, template::Template};

#[derive(Debug, Clone)]
pub(crate) struct Query {
    original_query: String,
    clone_source: String,
    clone_relative_path: PathBuf,
}

#[derive(Debug, Snafu)]
pub(crate) enum ParseError {
    #[snafu(display("repository URL has no host"))]
    MissingHost,
    #[snafu(display("invalid URL {}", ErrorDisplayHelper { original_query, expanded_query }))]
    InvalidUrl {
        original_query: String,
        expanded_query: String,
        source: gix_error::Error,
    },
    #[snafu(display("unsupported repository URL syntax {}", ErrorDisplayHelper { original_query, expanded_query }))]
    UnsupportedUrlSyntax {
        original_query: String,
        expanded_query: String,
    },
    #[snafu(display("no scheme specified {}", ErrorDisplayHelper { original_query, expanded_query }))]
    NoSchemeSpecified {
        original_query: String,
        expanded_query: String,
    },
    #[snafu(display("invalid option: circular alias {}", ErrorDisplayHelper { original_query, expanded_query }))]
    CircularAlias {
        original_query: String,
        expanded_query: String,
    },
    #[snafu(display("repository URL component cannot be represented as a local path"))]
    PathEncoding { source: bstr::Utf8Error },
    #[snafu(display("invalid repository directory name component {component:?}"))]
    InvalidPathComponent { component: BString },
}

#[derive(Debug)]
struct ErrorDisplayHelper<'a> {
    original_query: &'a str,
    expanded_query: &'a str,
}

impl Display for ErrorDisplayHelper<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.original_query == self.expanded_query {
            write!(f, "`{}`", self.original_query)
        } else {
            write!(
                f,
                "`{}` (expanded to `{}`)",
                self.original_query, self.expanded_query
            )
        }
    }
}

#[derive(Debug, Clone, Default)]
pub(crate) struct ParseOption {
    pub(crate) default_scheme: Option<Scheme>,
    pub(crate) scheme_alias: HashMap<Scheme, Scheme>,
    pub(crate) custom_scheme: HashMap<Scheme, Template<CustomSchemeTemplateContext<'static>>>,
}

#[derive(Debug, Default, Serialize)]
pub(crate) struct CustomSchemeTemplateContext<'a> {
    path: &'a str,
}

impl<'a> TemplateContext for CustomSchemeTemplateContext<'a> {}

impl<'a> CustomSchemeTemplateContext<'a> {
    fn new(path: &'a str) -> Self {
        Self { path }
    }
}

const URL_SCHEMES: &[&str] = &[
    "http://", "https://", "ssh://", "git://", "ftp://", "ftps://",
];

impl Query {
    pub(crate) fn parse(query: &str, option: &ParseOption, bare: bool) -> Result<Self, ParseError> {
        let original_query = query;
        let query = expand_query(query, option)?;
        let url = gix_url::parse(&query).context(InvalidUrlSnafu {
            original_query,
            expanded_query: &query,
        })?;

        let default_port = match &url.scheme {
            GitScheme::Http => 80,
            GitScheme::Https => 443,
            GitScheme::Ssh => 22,
            GitScheme::Git => 9418,
            GitScheme::HelperUrl(scheme) if scheme == "ftp" => 21,
            GitScheme::HelperUrl(scheme) if scheme == "ftps" => 990,
            _ => {
                return Err(UnsupportedUrlSyntaxSnafu {
                    original_query,
                    expanded_query: query,
                }
                .build());
            }
        };
        let host = url.host().context(MissingHostSnafu)?;
        let host_and_port = match url.port {
            Some(port) if port != default_port => format!("{host}:{port}"),
            _ => host.to_owned(),
        };
        let clone_relative_path =
            build_clone_relative_path(&host_and_port, url.path_query_fragment().path, bare)?;

        Ok(Self {
            original_query: original_query.to_owned(),
            clone_source: query,
            clone_relative_path,
        })
    }

    pub(crate) fn original_query(&self) -> &str {
        &self.original_query
    }

    /// Returns the expanded repository URL passed to `git clone`.
    pub(crate) fn clone_source(&self) -> &str {
        &self.clone_source
    }

    pub(crate) fn clone_relative_path(&self) -> &Path {
        &self.clone_relative_path
    }
}

fn build_clone_relative_path(
    host_and_port: &str,
    path: &[u8],
    bare: bool,
) -> Result<PathBuf, ParseError> {
    let mut components = vec![host_and_port.as_bytes()];
    let path_components = path
        .split(|&b| b == b'/')
        .filter(|part| !part.is_empty() && *part != b".");
    components.extend(path_components);

    if !bare && let [_, .., name] = components.as_mut_slice() {
        *name = name.strip_suffix(b".git").unwrap_or(name);
    }
    let append_git_suffix = bare
        && components
            .last()
            .is_some_and(|name| !name.ends_with(b".git"));
    let mut relative_path = PathBuf::new();
    for component in components {
        push_component(&mut relative_path, component)?;
    }
    if append_git_suffix {
        relative_path.as_mut_os_string().push(".git");
    }
    Ok(relative_path)
}

fn push_component(path: &mut PathBuf, component: &[u8]) -> Result<(), ParseError> {
    let component_path = component.to_path().context(PathEncodingSnafu)?;
    let mut components = component_path.components();
    match (components.next(), components.next()) {
        (Some(Component::Normal(component)), None) if component == component_path.as_os_str() => {
            path.push(component);
            Ok(())
        }
        _ => Err(InvalidPathComponentSnafu { component }.build()),
    }
}

fn expand_query(query: &str, option: &ParseOption) -> Result<String, ParseError> {
    let original_query = query.to_string();
    let mut visited_scheme = HashSet::new();
    let mut query = query.to_string();

    loop {
        if URL_SCHEMES.iter().any(|scheme| query.starts_with(scheme)) {
            return Ok(query);
        }

        if let Some((scheme, rest)) = query.split_once(':') {
            ensure!(
                !visited_scheme.contains(scheme),
                CircularAliasSnafu {
                    original_query,
                    expanded_query: query,
                }
            );
            visited_scheme.insert(scheme.to_owned());

            // scheme alias
            if let Some(scheme) = option.scheme_alias.get(scheme) {
                query = format!("{scheme}:{rest}");
                continue;
            }

            // custom scheme
            if let Some(template) = option.custom_scheme.get(scheme) {
                let context = CustomSchemeTemplateContext::new(rest);
                query = template.expand(&context);
                continue;
            }

            // scp like syntax
            return Ok(query);
        }

        // no scheme, add default scheme
        if let Some(scheme) = &option.default_scheme {
            query = format!("{scheme}:{query}");
            continue;
        }

        return Err(NoSchemeSpecifiedSnafu {
            original_query,
            expanded_query: query,
        }
        .build());
    }
}

#[cfg(test)]
mod tests {
    use std::{assert_matches, ffi::OsStr, path::Path};

    use super::*;

    #[test]
    fn parse_explicit_clone_sources() {
        for source in [
            "ssh://github.com/gifnksm/souko.git",
            "ssh://github.com:22/gifnksm/souko.git",
            "https://github.com/gifnksm/souko.git",
            "https://github.com:443/gifnksm/souko.git",
            "git@github.com:gifnksm/souko.git",
            "git@github.com:/gifnksm/souko.git",
        ] {
            let query = Query::parse(source, &ParseOption::default(), false).unwrap();
            assert_eq!(query.clone_source(), source);
            assert_eq!(
                query.clone_relative_path().iter().next(),
                Some(OsStr::new("github.com")),
                "{source}"
            );
        }
    }

    #[test]
    fn expand_requires_scheme_without_default() {
        assert_matches!(
            expand_query("gifnksm/souko", &ParseOption::default()),
            Err(ParseError::NoSchemeSpecified { original_query, expanded_query })
                if original_query == "gifnksm/souko" && expanded_query == "gifnksm/souko"
        );
    }

    #[test]
    fn host_and_port_for_clone() {
        for (source, host_and_port) in [
            (
                "https://owner@example.com:50443/repo.git",
                "example.com:50443",
            ),
            (
                "https://owner:password@example.com:50443/repo.gitx",
                "example.com:50443",
            ),
            ("ftp://example.com:21/repo.git", "example.com"),
            ("ftps://example.com:990/repo.git", "example.com"),
        ] {
            let query = Query::parse(source, &ParseOption::default(), false).unwrap();
            assert_eq!(
                query.clone_relative_path().iter().next(),
                Some(OsStr::new(host_and_port)),
                "{source}"
            );
        }
    }

    #[test]
    fn clone_relative_path() {
        for (source, expected) in [
            ("https://example.git", "example.git"),
            (
                "https://example.com/owner///repo.git",
                "example.com/owner/repo",
            ),
            ("https://example.com/repo.gitx", "example.com/repo.gitx"),
            (
                "https://example.com/owner%2F%E6%97%A5%E6%9C%AC%E8%AA%9E.git?ref=main#readme",
                "example.com/owner/日本語",
            ),
            ("git@example.com:owner/a%2Fb.git", "example.com/owner/a%2Fb"),
            (
                "git@example.com:./owner/repo.git/.",
                "example.com/owner/repo",
            ),
        ] {
            let query = Query::parse(source, &ParseOption::default(), false).unwrap();
            assert_eq!(query.clone_relative_path(), Path::new(expected), "{source}");
        }
    }

    #[test]
    fn bare_clone_relative_path() {
        for source in [
            "https://example.com/owner/repo",
            "https://example.com/owner/repo.git",
        ] {
            let query = Query::parse(source, &ParseOption::default(), true).unwrap();
            assert_eq!(
                query.clone_relative_path(),
                Path::new("example.com/owner/repo.git")
            );
        }

        assert_matches!(
            Query::parse("https://example.com/owner/..", &ParseOption::default(), true),
            Err(ParseError::InvalidPathComponent{ component }) if component == ".."
        );
    }

    #[test]
    fn parse_rejects_invalid_destination_names() {
        for (source, invalid) in [
            ("https://example.com/owner%2F..%2Frepo.git", ".."),
            ("https://example.com/owner/...git", ".."),
            ("https://example.com/owner/..git", "."),
            ("https://example.com/owner/.git", ""),
        ] {
            assert_matches!(
                Query::parse(source, &ParseOption::default(), false),
                Err(ParseError::InvalidPathComponent { component} ) if component == invalid
            );
        }
    }

    #[test]
    fn rejects_invalid_local_components() {
        let mut path = PathBuf::from("example.com");
        for invalid in [&b""[..], b".", b"..", b"owner/repo"] {
            assert_matches!(
                push_component(&mut path, invalid),
                Err(ParseError::InvalidPathComponent { component }) if component == invalid
            );
        }
        assert_eq!(path, Path::new("example.com"));
    }

    #[test]
    fn parse_rejects_unsupported_syntax() {
        let option = ParseOption::default();
        for source in [
            "file:///tmp/project.git",
            "transport::project.git",
            "./dir:project.git",
        ] {
            assert_matches!(
                Query::parse(source, &option, false),
                Err(ParseError::UnsupportedUrlSyntax { .. })
            );
        }
    }

    #[test]
    fn expand_with_default_scheme_and_aliases() {
        let option = ParseOption {
            default_scheme: Some("gh".parse().unwrap()),
            scheme_alias: HashMap::from_iter([
                ("gh".parse().unwrap(), "github".parse().unwrap()),
                ("gl".parse().unwrap(), "gitlab".parse().unwrap()),
            ]),
            custom_scheme: HashMap::from_iter([
                (
                    "github".parse().unwrap(),
                    "https://github.com/{path}.git".parse().unwrap(),
                ),
                (
                    "gitlab".parse().unwrap(),
                    "https://gitlab.com/{path}.git".parse().unwrap(),
                ),
            ]),
        };

        for (input, source) in [
            (
                "ssh://github.com/gifnksm/souko.git",
                "ssh://github.com/gifnksm/souko.git",
            ),
            (
                "https://github.com/gifnksm/souko.git",
                "https://github.com/gifnksm/souko.git",
            ),
            (
                "git@github.com:gifnksm/souko.git",
                "git@github.com:gifnksm/souko.git",
            ),
            ("gh:gifnksm/souko", "https://github.com/gifnksm/souko.git"),
            ("gl:gifnksm/souko", "https://gitlab.com/gifnksm/souko.git"),
            ("gifnksm/souko", "https://github.com/gifnksm/souko.git"),
        ] {
            assert_eq!(expand_query(input, &option).unwrap(), source);
        }
    }

    #[test]
    fn expand_rejects_cycles() {
        let option = ParseOption {
            default_scheme: Some("gh".parse().unwrap()),
            scheme_alias: HashMap::from_iter([
                ("c1".parse().unwrap(), "c2".parse().unwrap()),
                ("c2".parse().unwrap(), "c3".parse().unwrap()),
                ("c3".parse().unwrap(), "c1".parse().unwrap()),
                ("d1".parse().unwrap(), "d2".parse().unwrap()),
                ("d3".parse().unwrap(), "d4".parse().unwrap()),
            ]),
            custom_scheme: HashMap::from_iter([
                ("d2".parse().unwrap(), "d3:x{path}".parse().unwrap()),
                ("d4".parse().unwrap(), "d1:y{path}".parse().unwrap()),
            ]),
        };

        for (input, expanded) in [("c1:test", "c1:test"), ("d4:test", "d4:xytest")] {
            assert_matches!(
                expand_query(input, &option),
                Err(ParseError::CircularAlias { original_query, expanded_query })
                    if original_query == input && expanded_query == expanded
            );
        }
    }
}
