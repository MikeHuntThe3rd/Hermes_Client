#[cfg(not(target_arch = "wasm32"))]
use std::sync::LazyLock;
use std::sync::OnceLock;

#[cfg(not(target_arch = "wasm32"))]
use tokio::runtime::{Builder, Runtime};
use tokio::sync::mpsc;

#[cfg(not(target_arch = "wasm32"))]
pub static TRT: LazyLock<Runtime> = LazyLock::new(|| {
    Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
        .expect("the tokio runtime must run on native")
});

pub static CALL_SENDER: OnceLock<mpsc::Sender<(u64, String)>> = OnceLock::new();

#[cfg(not(target_arch = "wasm32"))]
pub fn spawn<F>(future: F)
where
    F: Future<Output = ()> + Send + 'static,
{
    TRT.spawn(future);
}

#[cfg(target_arch = "wasm32")]
pub fn spawn<F>(future: F)
where
    F: Future<Output = ()> + 'static,
{
    wasm_bindgen_futures::spawn_local(future);
}
