use sqlx::{PgPool, postgres::PgPoolOptions};
use tracing::error;

pub async fn connect_db(db_url: &str, db_conn_workers: u32, db_conn_retry: u32) -> PgPool {
    let mut i = 0;
    while i < db_conn_retry {
        match PgPoolOptions::new()
            .max_connections(db_conn_workers)
            .connect(db_url)
            .await
        {
            Ok(db_conn) => {
                return db_conn;
            }
            Err(err) => {
                if i == db_conn_retry - 1 {
                    break;
                }
                error!("Retrying DB connection... Err: {:?}", err);
            }
        }
        i += 1;
    }
    error!("🔥 Failed to connect to DB... Please check if the db connection URL is correct!");
    error!("Exiting Merchant Client Server....");
    std::process::exit(1);
}
