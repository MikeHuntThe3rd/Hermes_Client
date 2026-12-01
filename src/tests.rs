use crate::abi::eps::router;
use diesel::{Connection, ExpressionMethods, QueryDsl, RunQueryDsl, SqliteConnection};
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};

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

// #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
// #[cfg_attr(not(target_arch = "wasm32"), test)]
// fn reqwest() {
//     let wrapper = ServiceBuilder::new()
//         .buffer(100)
//         .rate_limit(10, Duration::from_secs(1))
//         .service(Client::new());
// }
