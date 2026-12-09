use std::sync::Arc;

use async_channel::Sender;
use async_trait::async_trait;
use ipc::{Client, ConnectionAddress};
use url::Url;
use warp_errors::report_error;
use warpui::r#async::executor::Background;

use super::single_instance_manager::uri_named_pipe_name;

/// IPC Service to respond to URIs sent to the active Warp instance.
pub(super) struct UriService {}

impl ipc::Service for UriService {
    type Request = Vec<Url>;
    type Response = ();
}

#[derive(Clone)]
pub(super) struct UriServiceImpl {
    tx: Sender<Vec<Url>>,
}

impl UriServiceImpl {
    pub(super) fn new(tx: Sender<Vec<Url>>) -> Self {
        Self { tx }
    }
}

#[async_trait]
impl ipc::ServiceImpl for UriServiceImpl {
    type Service = UriService;

    async fn handle_request(&self, request: Vec<Url>) -> () {
        if let Err(send_error) = self.tx.send(request).await {
            report_error!(
                anyhow::Error::new(send_error).context("Error sending urls to local stream")
            );
        }
    }
}

/// Forwards the given URLs to the main running instance of Warp.
pub(super) async fn forward_uri_to_sole_running_instance(
    urls: Vec<Url>,
) -> Result<(), ipc::ClientError> {
    // We need to construct a new background executor because this function is
    // run before we have a `AppContext`.  We explicitly create it with
    // a single backing thread, as we don't need an entire pool of threads.
    let background_executor = Arc::new(Background::new(1, |_| "forward-uris".to_owned()));
    // winrust-terminal: the running instance takes the single-instance mutex a second or more
    // before it opens this pipe. A second launch in that window (WinRust opening a folder right
    // after starting the terminal) used to fail to connect and start a whole second instance;
    // it now waits for the pipe for up to ten seconds.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let client = loop {
        match Client::connect(
            ConnectionAddress::from(uri_named_pipe_name()),
            background_executor.clone(),
        )
        .await
        {
            Ok(client) => break client,
            Err(err) if std::time::Instant::now() >= deadline => return Err(err),
            Err(_) => warpui::r#async::Timer::after(std::time::Duration::from_millis(100)).await,
        };
    };
    let uri_service_caller = ipc::service_caller::<UriService>(Arc::new(client));
    let _ = uri_service_caller.call(urls).await?;
    Ok(())
}
