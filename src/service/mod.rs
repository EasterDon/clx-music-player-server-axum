mod app;
mod v1_songs;
mod v2_songs;

use sqlx::mysql::MySqlPool;
// 数据库服务
pub struct DbService {
    pool: MySqlPool, // 私有字段，外部不能直接访问
}

impl DbService {
    // 初始化方法
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}
