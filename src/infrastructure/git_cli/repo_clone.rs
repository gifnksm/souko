use std::process::{Command, ExitStatus};

use crate::domain::{model::path_like::PathLike, port::clone_repo::RepoClone};

#[derive(Debug)]
pub(in crate::infrastructure) struct GitCliRepoClone {}

impl GitCliRepoClone {
    pub(in crate::infrastructure) fn new() -> Self {
        Self {}
    }
}

#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("failed to execute git command")]
    ExecuteGitCommand {
        #[source]
        source: std::io::Error,
    },
    #[error("git clone failed with status: {status}")]
    GitClone { status: ExitStatus },
}

impl RepoClone for GitCliRepoClone {
    fn clone_repo(
        &self,
        source: &str,
        path: &dyn PathLike,
        bare: bool,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync + 'static>> {
        let mut cmd = Command::new("git");
        cmd.arg("clone");
        if bare {
            cmd.arg("--bare");
        }
        cmd.arg("--").arg(source).arg(path.as_real_path());
        let status = cmd
            .status()
            .map_err(|err| Error::ExecuteGitCommand { source: err })?;

        if !status.success() {
            return Err(Box::new(Error::GitClone { status }));
        }

        Ok(())
    }
}
