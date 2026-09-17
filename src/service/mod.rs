pub mod v1;
pub mod v2;
pub mod v3;

use sqlx::postgres::PgPool;

/// 应用共享状态。`PgPool` 内部基于 `Arc`，`Clone` 成本很低。
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
}

impl AppState {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// 兼容既有 service 层命名。
pub type PgQuery = AppState;
