use std::num::{NonZeroU32, NonZeroUsize};

use actix_web::web;
use clap::Parser;
use tracing::{info, level_filters::LevelFilter};

use crate::{
    make_connections::connect_db,
    merchant_client_lib::run,
    utils::{app_state::AppState, config::Config, error::MerchantClientErr},
};

pub mod make_connections;
pub mod merchant_client_lib;
pub mod routes;
pub mod utils;
pub mod view_factory;

#[derive(Parser, Debug)]
struct ServerCli {
    #[arg(short, long)]
    addr: String,

    #[arg(short, long)]
    port: u16,

    #[arg(short, long, default_value = "4")]
    server_workers: NonZeroUsize,

    #[arg(short, long, default_value = "4")]
    db_conn_workers: NonZeroU32,

    #[arg(short, long, default_value = "4")]
    db_conn_retry: NonZeroU32,
}

#[actix_web::main]
async fn main() -> Result<(), MerchantClientErr> {
    // 1. Parse args
    let scli = ServerCli::parse();
    let server_addr = scli.addr;
    let server_port = scli.port;
    let server_workers = scli.server_workers.get();
    let db_conn_workers = scli.db_conn_workers.get();
    let db_conn_retry = scli.db_conn_retry.get();

    // 2. Enable tracing
    tracing_subscriber::fmt()
        .with_max_level(LevelFilter::DEBUG)
        .init();

    info!("Hi. I am merchant client.");
    info!("My job is to process the order request from the users.");
    info!("Store the processed order request in the DB.");
    info!("Finallly proceed further to the payments.");

    // 3. Read .env file
    dotenv::dotenv().ok();
    let orders_db_url = std::env::var("ORDERS_DB_URL")?;

    // 4. Initiate config
    let config = Config::new(server_port);

    // 5. Create db pool connection
    let db_pool = connect_db(&orders_db_url, db_conn_workers, db_conn_retry).await;

    // 6. Create app state
    let app_state = AppState::new(config, db_pool);

    // 7. Run web server
    run(
        &server_addr,
        server_port,
        server_workers,
        web::Data::new(app_state),
    )
    .await?;

    Ok(())
}
