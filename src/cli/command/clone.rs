use color_eyre::eyre::{Result, WrapErr as _, eyre};

use crate::{
    application::usecase::clone::CloneUsecaseResult,
    cli::{
        context::{clone::CloneContext, global::GlobalContext},
        message,
    },
    domain::model::path_like::PathLike as _,
};

pub(super) fn dispatch(global_ctx: &GlobalContext, clone_ctx: &CloneContext) -> Result<()> {
    let root_context = clone_ctx.root_context();
    let query = clone_ctx.query();

    message::info!(
        "cloning {} into {}",
        query.original_query(),
        root_context.value().path().display()
    );

    let res = global_ctx
        .usecases()
        .clone()
        .clone_repo(root_context.value().root(), query, clone_ctx.bare())
        .map_err(|e| eyre!(e))
        .wrap_err("failed to clone repository")?;

    match res {
        CloneUsecaseResult::ClonePerformed => {
            message::info!("cloned {}", query.original_query());
        }
        CloneUsecaseResult::AlreadyCloned => {
            message::info!("repository {} already cloned", query.original_query());
        }
    }

    Ok(())
}
