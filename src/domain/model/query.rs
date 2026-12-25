use std::{
    collections::{HashMap, HashSet},
    fmt::{self, Display},
};

use serde::Serialize;
use thiserror::Error;
use url::Url;

use crate::domain::model::template::TemplateContext;

use super::{scheme::Scheme, template::Template};

#[derive(Debug, Clone)]
pub(crate) struct Query {
    original_query: String,
    clone_source: String,
    url: Url,
}

#[derive(Debug, Error)]
pub(crate) enum ParseError {
    #[error("invalid URL {}", ErrorDisplayHelper { original_query, expanded_query })]
    InvalidUrl {
        original_query: String,
        expanded_query: String,
        source: url::ParseError,
    },
    #[error("unsupported repository URL syntax {}", ErrorDisplayHelper { original_query, expanded_query })]
    UnsupportedUrlSyntax {
        original_query: String,
        expanded_query: String,
    },
    #[error("no scheme specified {}", ErrorDisplayHelper { original_query, expanded_query })]
    NoSchemeSpecified {
        original_query: String,
        expanded_query: String,
    },
    #[error("invalid option: circular alias {}", ErrorDisplayHelper { original_query, expanded_query })]
    CircularAlias {
        original_query: String,
        expanded_query: String,
    },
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

impl Query {
    pub(crate) fn parse(query: &str, option: &ParseOption) -> Result<Self, ParseError> {
        let url_schemes = [
            "http://", "https://", "ssh://", "git://", "ftp://", "ftps://",
        ];
        let mut visited_scheme = HashSet::new();

        let original_query = query.to_string();
        let mut scp_like_source = None;
        let mut query = query.to_string();
        loop {
            if url_schemes.iter().any(|scheme| query.starts_with(scheme)) {
                // URL detected, no need to expand
                let mut url = Url::parse(&query).map_err(|e| ParseError::InvalidUrl {
                    original_query: original_query.clone(),
                    expanded_query: query.clone(),
                    source: e,
                })?;

                // To normalize URL, remove default port
                if let Some(port) = url.port() {
                    match (url.scheme(), port) {
                        ("http", 80)
                        | ("https", 443)
                        | ("ssh", 22)
                        | ("git", 9418)
                        | ("ftp", 21)
                        | ("ftps", 990) => {
                            url.set_port(None).unwrap();
                        }
                        _ => {}
                    }
                }

                return Ok(Self {
                    original_query,
                    clone_source: scp_like_source.unwrap_or(query),
                    url,
                });
            }

            if let Some((scheme, rest)) = query.split_once(':') {
                if visited_scheme.contains(scheme) {
                    return Err(ParseError::CircularAlias {
                        original_query,
                        expanded_query: query,
                    });
                }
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

                // Git recognizes scheme://, transport::, and paths with a
                // slash before the colon separately from SCP-like syntax.
                if rest.starts_with("//") || rest.starts_with(':') || scheme.contains('/') {
                    return Err(ParseError::UnsupportedUrlSyntax {
                        original_query,
                        expanded_query: query,
                    });
                }

                let ssh_url = format!("ssh://{scheme}/{rest}");
                scp_like_source = Some(query);
                query = ssh_url;
                continue;
            }

            // no scheme, add default scheme
            if let Some(scheme) = &option.default_scheme {
                query = format!("{scheme}:{query}");
                continue;
            }

            return Err(ParseError::NoSchemeSpecified {
                original_query,
                expanded_query: query,
            });
        }
    }

    pub(crate) fn original_query(&self) -> &str {
        &self.original_query
    }

    pub(crate) fn clone_source(&self) -> &str {
        &self.clone_source
    }

    pub(crate) fn url(&self) -> &Url {
        &self.url
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_with_empty_config() {
        let option = ParseOption {
            default_scheme: None,
            scheme_alias: HashMap::new(),
            custom_scheme: HashMap::new(),
        };

        let query = Query::parse("ssh://github.com/gifnksm/souko.git", &option).unwrap();
        assert_eq!(query.url.as_str(), "ssh://github.com/gifnksm/souko.git");

        let query = Query::parse("ssh://github.com:22/gifnksm/souko.git", &option).unwrap();
        assert_eq!(query.url.as_str(), "ssh://github.com/gifnksm/souko.git");
        assert_eq!(
            query.clone_source(),
            "ssh://github.com:22/gifnksm/souko.git"
        );

        let query = Query::parse("https://github.com/gifnksm/souko.git", &option).unwrap();
        assert_eq!(query.url.as_str(), "https://github.com/gifnksm/souko.git");

        let query = Query::parse("https://github.com:443/gifnksm/souko.git", &option).unwrap();
        assert_eq!(query.url.as_str(), "https://github.com/gifnksm/souko.git");
        assert_eq!(
            query.clone_source(),
            "https://github.com:443/gifnksm/souko.git"
        );

        let query = Query::parse("git@github.com:gifnksm/souko.git", &option).unwrap();
        assert_eq!(query.url.as_str(), "ssh://git@github.com/gifnksm/souko.git");

        let err = Query::parse("gifnksm/souko", &option).unwrap_err();
        assert_eq!(err.to_string(), "no scheme specified `gifnksm/souko`");
    }

    #[test]
    fn test_scp_like_syntax() {
        let option = ParseOption::default();
        let source = "git@example.com:/project.git";
        let query = Query::parse(source, &option).unwrap();
        assert_eq!(query.clone_source(), source);

        for source in [
            "file:///tmp/project.git",
            "transport::project.git",
            "./dir:project.git",
        ] {
            assert!(matches!(
                Query::parse(source, &option),
                Err(ParseError::UnsupportedUrlSyntax { .. })
            ));
        }
    }

    #[test]
    fn test_parse_with_default_config() {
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

        let query = Query::parse("ssh://github.com/gifnksm/souko.git", &option).unwrap();
        assert_eq!(query.url.as_str(), "ssh://github.com/gifnksm/souko.git");
        assert_eq!(query.clone_source, "ssh://github.com/gifnksm/souko.git");

        let query = Query::parse("https://github.com/gifnksm/souko.git", &option).unwrap();
        assert_eq!(query.url.as_str(), "https://github.com/gifnksm/souko.git");
        assert_eq!(query.clone_source, "https://github.com/gifnksm/souko.git");

        let query = Query::parse("git@github.com:gifnksm/souko.git", &option).unwrap();
        assert_eq!(query.url.as_str(), "ssh://git@github.com/gifnksm/souko.git");
        assert_eq!(query.clone_source, "git@github.com:gifnksm/souko.git");

        let query = Query::parse("gh:gifnksm/souko", &option).unwrap();
        assert_eq!(query.url.as_str(), "https://github.com/gifnksm/souko.git");
        assert_eq!(query.clone_source, "https://github.com/gifnksm/souko.git");

        let query = Query::parse("gl:gifnksm/souko", &option).unwrap();
        assert_eq!(query.url.as_str(), "https://gitlab.com/gifnksm/souko.git");
        assert_eq!(query.clone_source, "https://gitlab.com/gifnksm/souko.git");

        let query = Query::parse("gifnksm/souko", &option).unwrap();
        assert_eq!(query.url.as_str(), "https://github.com/gifnksm/souko.git");
        assert_eq!(query.clone_source, "https://github.com/gifnksm/souko.git");
    }

    #[test]
    fn test_parse_with_cyclic_config() {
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

        let err = Query::parse("c1:test", &option).unwrap_err();
        assert_eq!(err.to_string(), "invalid option: circular alias `c1:test`");

        let err = Query::parse("d4:test", &option).unwrap_err();
        assert_eq!(
            err.to_string(),
            "invalid option: circular alias `d4:test` (expanded to `d4:xytest`)"
        );
    }
}
