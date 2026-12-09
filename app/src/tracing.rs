use tracing::subscriber;

// winrust-terminal: the opt-in OpenTelemetry export of cloud-agent traces (OTLP, driven by the
// `CLOUD_AGENT_OTLP_ENDPOINT` environment variable) is cut, so native builds behave like wasm:
// no subscriber, nothing exported. `install_no_subscriber` must be called once per process.

pub fn init() -> anyhow::Result<Initialization> {
    install_no_subscriber()?;
    Ok(Initialization::default())
}

#[cfg(not(target_family = "wasm"))]
pub(crate) fn create_child_process_handoff(
    _scope_file: &std::path::Path,
) -> Option<tempfile::TempPath> {
    None
}

#[cfg(not(target_family = "wasm"))]
pub(crate) fn init_child_process(_scope_file: &std::path::Path) -> anyhow::Result<Initialization> {
    init()
}

#[cfg(not(target_family = "wasm"))]
pub fn start_auth_refresh(
    _client: std::sync::Arc<crate::server::server_api::managed_secrets::AppManagedSecretsClient>,
    _ctx: &mut warpui::AppContext,
) {
}

#[cfg(not(target_family = "wasm"))]
pub(crate) fn assign_run_credentials(
    runtime_env: &mut std::collections::HashMap<String, String>,
    _client: std::sync::Arc<crate::server::server_api::managed_secrets::AppManagedSecretsClient>,
    _ctx: &mut warpui::AppContext,
) {
    runtime_env.remove("WARP_CLOUD_AGENT_OTLP_TOKEN");
    runtime_env.remove("WARP_CLOUD_AGENT_OTLP_TOKEN_EXPIRES_AT");
}

fn install_no_subscriber() -> anyhow::Result<()> {
    // Configure the global tracing subscriber to not care about any spans or
    // events.
    //
    // This is done so that we prevent the `tracing` crate from writing out log
    // lines for spans and trace events.
    subscriber::set_global_default(subscriber::NoSubscriber::new())?;
    Ok(())
}

#[derive(Default)]
pub struct Initialization {}

impl Initialization {
    pub fn log_initialization_warning(&mut self) {}

    pub(crate) fn shutdown(&mut self) {}
}
