use std::{str::FromStr, sync::Arc};

use crate::{
    abi::routing::route,
    https_client::RLClient,
    mls::provider::MlsProvider,
    responses::errors::InternalError,
    types::{MIGRATIONS, SQLITE_CONNECTION, StateData},
};
use diesel::{Connection, ExpressionMethods, QueryDsl, RunQueryDsl, SqliteConnection};
use diesel_migrations::MigrationHarness;
use reqwest::{Method, Request, StatusCode, Url};

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), tokio::test)]
async fn fn_call() {
    let conn = SqliteConnection::establish("file:dev.db").expect("db connection must succeed");
    let output = route(
        String::from(""),
        Arc::new(StateData {
            https_client: RLClient::new(),
            mls_provider: MlsProvider::new(&SQLITE_CONNECTION),
            as_url: String::new(),
            ds_url: String::new(),
        }),
    )
    .await;

    match output {
        Ok(k) => {
            assert_eq!(k, String::from(""))
        }
        Err(e) => {
            let res: String = InternalError::ConversionError.into();
            assert_eq!(e, res)
        }
    }
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), test)]
fn db_ops() {
    use crate::db::macros::users::dsl::*;
    use crate::db::macros::users::table;

    let mut conn = SqliteConnection::establish("file:dev.db").expect("db connection must succeed");
    conn.revert_all_migrations(MIGRATIONS)
        .expect("revert migrations is expected to succeed");
    conn.run_pending_migrations(MIGRATIONS)
        .expect("migrations are expected to succeed");

    diesel::insert_into(users)
        .values((id.eq("asd"), nickname.eq("asd")))
        .execute(&mut conn)
        .expect("basic insert must succeed");

    let new_body = String::from("ligma");

    diesel::update(users)
        .set(nickname.eq(&new_body))
        .execute(&mut conn)
        .expect("updates must succeed");

    let row_body = table
        .select(nickname)
        .load::<String>(&mut conn)
        .expect("selection must succeed")
        .into_iter()
        .next()
        .expect("a single result is expected");

    assert_eq!(row_body, new_body);

    diesel::delete(users.filter(nickname.eq("ligma")))
        .execute(&mut conn)
        .expect("deletion must succeed");

    conn.revert_all_migrations(MIGRATIONS)
        .expect("migrating down must succeed");
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), tokio::test)]
async fn reqwest() {
    let mut client_instance = RLClient::new();

    let get_req = Request::new(
        Method::GET,
        Url::from_str("https://www.google.com/").unwrap(),
    );

    let resp = client_instance
        .exec(get_req)
        .await
        .expect("request must succeed");

    assert_eq!(resp.status, StatusCode::OK);
}
