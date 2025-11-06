pub mod v1;
pub mod v2;
pub mod v3;

use sqlx::postgres::PgPool;

#[derive(Clone)]
pub struct PgQuery {
    pub pool: PgPool,
}

impl PgQuery {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}
