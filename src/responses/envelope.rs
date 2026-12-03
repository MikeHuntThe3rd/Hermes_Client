use serde::Serialize;

#[derive(Serialize)]
pub struct ResponseEnvelope<T> {
    pub success: bool,
    pub msg: String,
    pub data: Option<T>,
}
