use sqlx::PgPool;

use crate::utils::config::Config;

#[derive(Debug)]
pub struct AppState {
    config: Config,
    db_pool: PgPool,
}

impl AppState {
    pub fn new(config: Config, db_pool: PgPool) -> Self {
        AppState { config, db_pool }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn db_pool(&self) -> &PgPool {
        &self.db_pool
    }
}
