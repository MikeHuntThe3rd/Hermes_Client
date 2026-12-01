use reqwest::Client;
use tokio::{runtime::Builder, sync::mpsc};

#[derive(Clone)]
pub struct RLClient {
    client: reqwest::Client,
    interval: web_time::Duration
}

impl RLClient {
    pub fn new() -> Self {
        let (request_sender, request_reciever) = mpsc::channel::<reqwest::Request>(100);
        let (response_sender, response_reciever) = mpsc::channel::<reqwest::Response>(100);

        //TODO: rewrite the runtime to be wasm compatible
        let rt = Builder::new_current_thread().build().unwrap();

        rt.spawn(async move {
            let client = Client::new();

            let mut internal_reciever = request_reciever;
            let internal_sender = response_sender;

            while let Some(request) = internal_reciever.recv().await {
                let pin = wasmtimer::tokio::sleep(web_time::Duration::from_millis(100));

                let response = client.execute(request).await.unwrap();
                internal_sender.send(response).await.ok();

                pin.await;
            }
        });

        return Self {
            client: Client::new(),
            interval: web_time::Duration::from_millis(100)
        };
    }
}