use crate::cli::{
    CliAction,
    panel::proxy::{format_ipc_error, shell_ipc_proxy},
};

pub async fn execute() -> CliAction {
    let (_connection, proxy) = shell_ipc_proxy().await?;

    proxy
        .window_cycle_step()
        .await
        .map_err(|err| format_ipc_error("advance window switcher", err))?;

    Ok(())
}
