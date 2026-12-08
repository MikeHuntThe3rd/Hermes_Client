use serde::Serialize;

#[derive(Serialize)]
pub struct ResponseEnvelope<T>
where
    T: Serialize,
{
    pub success: bool,
    pub msg: String,
    pub data: Option<T>,
}

impl<T> From<ResponseEnvelope<T>> for String
where
    T: Serialize,
{
    fn from(value: ResponseEnvelope<T>) -> Self {
        let serialized_value = serde_json::to_string(&value);
        match serialized_value {
            Ok(k) => {
                return k;
            }
            Err(_) => {
                return String::from(
                    r#"{
                      "success": false,
                      "msg": "envelope failed to serialize",
                      "data": null,
                      
                    }"#,
                );
            }
        }
    }
}
