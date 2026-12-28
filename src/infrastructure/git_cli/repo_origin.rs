use std::{
    io,
    process::{Command, ExitStatus},
    string::FromUtf8Error,
};

use crate::domain::{model::path_like::PathLike, port::repo_origin::RepoOrigin};

#[derive(Debug)]
pub(in crate::infrastructure) struct GitCliRepoOrigin {}

impl GitCliRepoOrigin {
    pub(in crate::infrastructure) fn new() -> Self {
        Self {}
    }
}

#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("failed to execute git command")]
    ExecuteGitCommand {
        #[source]
        source: io::Error,
    },
    #[error("git command failed with status {status}: {stderr}")]
    GitCommandFailed { status: ExitStatus, stderr: String },
    #[error("invalid git command output")]
    InvalidGitOutput {
        #[source]
        source: FromUtf8Error,
    },
}

impl RepoOrigin for GitCliRepoOrigin {
    fn origin(
        &self,
        path: &dyn PathLike,
    ) -> Result<Option<String>, Box<dyn std::error::Error + Send + Sync + 'static>> {
        let local_env_vars = git_local_env_vars(path)?;

        let mut cmd = Command::new("git");
        cmd.arg("-C").arg(path.as_real_path()).args([
            "config",
            "--local",
            "--null",
            "--get-all",
            "remote.origin.url",
        ]);
        // Inherited variables such as GIT_DIR or GIT_CONFIG can change
        // which repository or config file Git reads. Clear Git's
        // repository-local variables so the lookup follows the given path.
        for env in local_env_vars {
            cmd.env_remove(env);
        }
        let output = cmd
            .output()
            .map_err(|source| Error::ExecuteGitCommand { source })?;

        if !output.status.success() {
            if output.status.code() == Some(1) {
                // Git returns exit code 1 when the config key is not found.
                return Ok(None);
            }
            let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
            return Err(Error::GitCommandFailed {
                status: output.status,
                stderr,
            }
            .into());
        }

        // Git terminates each value with a NUL, including the last value.
        let urls = output.stdout.trim_suffix(b"\0");
        // An empty value clears earlier URLs. Fetch uses the first URL after the last reset.
        let mut fetch_url = None;
        for url in urls.split(|b| *b == 0) {
            if url.is_empty() {
                fetch_url = None;
            } else if fetch_url.is_none() {
                fetch_url = Some(url);
            }
        }

        let fetch_url = fetch_url
            .map(|url| String::from_utf8(url.to_vec()))
            .transpose()
            .map_err(|source| Error::InvalidGitOutput { source })?;
        Ok(fetch_url)
    }
}

fn git_local_env_vars(path: &dyn PathLike) -> Result<Vec<String>, Error> {
    let cmd = Command::new("git")
        .arg("-C")
        .arg(path.as_real_path())
        .args(["rev-parse", "--local-env-vars"])
        .output()
        .map_err(|source| Error::ExecuteGitCommand { source })?;
    if !cmd.status.success() {
        let stderr = String::from_utf8_lossy(&cmd.stderr).into_owned();
        return Err(Error::GitCommandFailed {
            status: cmd.status,
            stderr,
        });
    }

    let stdout =
        String::from_utf8(cmd.stdout).map_err(|source| Error::InvalidGitOutput { source })?;
    let names = stdout
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.to_owned())
        .collect::<Vec<String>>();
    Ok(names)
}
