use crate::abi::eps::router;

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), test)]
fn fn_call() {
    use crate::responses::envelope::ResponseEnvelope;

    let input = String::from("sup");
    let expected_resp_obj = serde_json::to_string(&ResponseEnvelope::<()> {
        success: false,
        msg: String::from("an error occured during data conversion"),
        data: None,
    })
    .expect("the expected envelope must be able to serialize");

    let output = router(input);

    match output {
        Ok(k) => {
            assert_eq!(k, String::from(""))
        }
        Err(e) => {
            assert_eq!(e, expected_resp_obj)
        }
    }
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), test)]
fn db_conn() {
}

// #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
// #[cfg_attr(not(target_arch = "wasm32"), test)]
// fn reqwest() {
//     let mut wrapper = ServiceBuilder::new()
//         .buffer(100)
//         .rate_limit(10, Duration::from_secs(1))
//         .service(Client::new());
//     let asd = wrapper.ready();
// }
