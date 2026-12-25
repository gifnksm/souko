use crate::domain::model::path_buf_pair::PathBufPair;

/// Source of an application input parameter.
#[derive(Debug, Clone)]
pub(in crate::cli) enum AppParamSource {
    /// Value provided through a clap argument source.
    ///
    /// This includes values supplied either by the command-line option itself or by the
    /// environment variable bound to that option via clap `env`.
    CommandLineArgument,
    /// Value loaded from a configuration file.
    ConfigurationFile { path: PathBufPair },
    /// Value synthesized by the application when the user did not provide one.
    ImplicitDefault,
}

impl AppParamSource {
    #[cfg(test)]
    pub(in crate::cli) fn is_configuration_file(&self) -> bool {
        matches!(self, AppParamSource::ConfigurationFile { .. })
    }

    pub(in crate::cli) fn is_implicit_default(&self) -> bool {
        matches!(self, AppParamSource::ImplicitDefault)
    }
}

#[derive(Debug, Clone)]
pub(in crate::cli) struct AppParam<T> {
    source: AppParamSource,
    value: T,
}

impl<T> AppParam<T> {
    pub(in crate::cli) fn new(source: AppParamSource, value: T) -> Self {
        AppParam { source, value }
    }

    pub(in crate::cli) fn source(&self) -> &AppParamSource {
        &self.source
    }

    pub(in crate::cli) fn value(&self) -> &T {
        &self.value
    }

    pub(in crate::cli) fn map<F, U>(self, f: F) -> AppParam<U>
    where
        F: FnOnce(T) -> U,
    {
        AppParam {
            source: self.source,
            value: f(self.value),
        }
    }

    pub(in crate::cli) fn as_ref(&self) -> AppParam<&T> {
        AppParam {
            source: self.source.clone(),
            value: &self.value,
        }
    }
}
