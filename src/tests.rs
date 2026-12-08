use std::{str::FromStr, sync::LazyLock};

use crate::{abi::routing::route, https_client::HTTPS_CLIENT, responses::errors::InternalError};
use diesel::{Connection, ExpressionMethods, QueryDsl, RunQueryDsl, SqliteConnection};
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};
use reqwest::{Method, Request, StatusCode, Url};

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), tokio::test)]
async fn fn_call() {
    let output = route(String::from("")).await;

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

const MIGRATIONS: EmbeddedMigrations = embed_migrations!();

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), test)]
fn db_ops() {
    use crate::db::macros::test_table::dsl::*;
    use crate::db::macros::test_table::table;

    let mut conn = SqliteConnection::establish("file:dev.db").expect("db connection must succeed");
    conn.revert_all_migrations(MIGRATIONS)
        .expect("revert migrations is expected to succeed");
    conn.run_pending_migrations(MIGRATIONS)
        .expect("migrations are expected to succeed");

    diesel::insert_into(test_table)
        .values(body.eq("asd"))
        .execute(&mut conn)
        .expect("basic insert must succeed");

    let new_body = String::from("ligma");

    diesel::update(test_table)
        .set(body.eq(&new_body))
        .execute(&mut conn)
        .expect("updates must succeed");

    let row_body = table
        .select(body)
        .load::<String>(&mut conn)
        .expect("selection must succeed")
        .into_iter()
        .next()
        .expect("a single result is expected");

    assert_eq!(row_body, new_body);

    diesel::delete(test_table.filter(body.eq("ligma")))
        .execute(&mut conn)
        .expect("deletion must succeed");
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), tokio::test)]
async fn reqwest() {
    LazyLock::force(&HTTPS_CLIENT);

    let mut client_instance = HTTPS_CLIENT.clone();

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
