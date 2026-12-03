use std::{collections::HashMap, sync::Arc};

use dashmap::DashMap;
use reqwest::Client;
use tokio::sync::{Mutex, mpsc};
use uuid::Uuid;

use crate::responses::errors::InternalError;

#[derive(Clone)]
pub struct RLClient {
    request_sender: mpsc::Sender<(Uuid, reqwest::Request)>,
    store: Arc<DashMap<Uuid, Result<reqwest::Response, InternalError>>>,
}

impl RLClient {
    pub fn new() -> Self {
        let (request_sender, request_receiver) = mpsc::channel::<(Uuid, reqwest::Request)>(100);

        let store = Arc::new(DashMap::with_capacity(100));
        Self::spawn(Self::request_runner_loop(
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
            .map_err(|_| InternalError::ReqwestSendError)?;

        return Ok(key);
    }

    pub async fn recv(&mut self, key: Uuid) -> Result<reqwest::Response, InternalError> {
        #[cfg(not(target_arch = "wasm32"))]
        use tokio::time::{sleep, timeout};
        #[cfg(target_arch = "wasm32")]
        use wasmtimer::tokio::{sleep, timeout};

        let response = timeout(web_time::Duration::from_secs(2), async {
            loop {
                if let Some(resp) = self.store.remove(&key) {
                    return resp.1;
                }

                sleep(web_time::Duration::from_millis(5)).await;
            }
        })
        .await
        .map_err(|_| InternalError::ReqwestResponseNotFound)?;

        return response;
    }

    pub async fn exec(
        &mut self,
        request: reqwest::Request,
    ) -> Result<reqwest::Response, InternalError> {
        let key = self.send(request).await?;

        let respone = self.recv(key).await?;

        return Ok(respone);
    }

    async fn request_runner_loop(
        mut receiver: mpsc::Receiver<(Uuid, reqwest::Request)>,
        store: Arc<DashMap<Uuid, Result<reqwest::Response, InternalError>>>,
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
            store.insert(request.0, response);

            pin.await;
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn spawn<F>(future: F)
    where
        F: Future + Send + 'static,
        F::Output: Send + 'static,
    {
        use crate::types::TRT;

        TRT.spawn(future);
    }

    #[cfg(target_arch = "wasm32")]
    fn spawn<F>(future: F)
    where
        F: Future<Output = ()> + 'static,
    {
        wasm_bindgen_futures::spawn_local(future);
    }
}
