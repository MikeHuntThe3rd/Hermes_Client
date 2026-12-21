use dashmap::DashMap;
use reqwest::Client;
use std::sync::{Arc, LazyLock};
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::{responses::errors::InternalError, types::RawResponse};

// pub static HTTPS_CLIENT: LazyLock<RLClient> = LazyLock::new(|| RLClient::new());

#[derive(Clone)]
pub struct RLClient {
    request_sender: mpsc::Sender<(Uuid, reqwest::Request)>,
    store: Arc<DashMap<Uuid, Result<RawResponse, InternalError>>>,
}

impl RLClient {
    pub fn new() -> Self {
        use crate::async_runtime::spawn;
        let (request_sender, request_receiver) = mpsc::channel::<(Uuid, reqwest::Request)>(100);

        let store = Arc::new(DashMap::with_capacity(100));
        spawn(Self::request_runner_loop(
            request_receiver,
            Arc::clone(&store),
        ));

        return Self {
            request_sender,
            store,
        };
    }

    pub async fn send(&self, request: reqwest::Request) -> Result<Uuid, InternalError> {
        let key = Uuid::new_v4();
        self.request_sender
            .send((key.clone(), request))
            .await
            .map_err(|_| InternalError::ReqwestInputBufferFull)?;

        return Ok(key);
    }

    pub async fn recv(&mut self, key: Uuid) -> Result<RawResponse, InternalError> {
        #[cfg(not(target_arch = "wasm32"))]
        use tokio::time::sleep;
        #[cfg(target_arch = "wasm32")]
        use wasmtimer::tokio::sleep;

        for _ in 0..5 {
            if let Some(resp) = self.store.remove(&key) {
                return resp.1;
            }

            sleep(web_time::Duration::from_millis(200)).await;
        }

        return Err(InternalError::ReqwestPollingTimeout);
    }

    pub async fn exec(&mut self, request: reqwest::Request) -> Result<RawResponse, InternalError> {
        let key = self.send(request).await?;

        return self.recv(key).await;
    }

    async fn request_runner_loop(
        mut receiver: mpsc::Receiver<(Uuid, reqwest::Request)>,
        store: Arc<DashMap<Uuid, Result<RawResponse, InternalError>>>,
    ) {
        #[cfg(not(target_arch = "wasm32"))]
        use tokio::time::sleep;
        #[cfg(target_arch = "wasm32")]
        use wasmtimer::tokio::sleep;

        let client = Client::new();

        while let Some(request) = receiver.recv().await {
            let pin = sleep(web_time::Duration::from_millis(100));

            let response = client
                .execute(request.1)
                .await
                .map_err(|_| InternalError::ReqwestSendError);

            match response {
                Ok(resp) => {
                    let status = resp.status();
                    let headers = resp.headers().clone();
                    store.insert(
                        request.0,
                        Ok(RawResponse {
                            status,
                            headers,
                            body: resp.bytes().await.ok(),
                        }),
                    );
                }

                Err(e) => {
                    store.insert(request.0, Err(e));
                }
            }

            pin.await;
        }
    }
}
