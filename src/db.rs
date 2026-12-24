//! 数据库模块：负责创建并返回 MySQL 连接池
//!
//! 技术原理 —— 连接池（Connection Pool）：
//!   数据库连接的建立需要 TCP 三次握手 + MySQL 认证，开销较大。
//!   连接池在启动时预先建立 N 条连接并复用；业务代码执行查询时从池中"借用"一条连接，
//!   查询完成后自动"归还"。sqlx 的 Pool 是 Clone 的，克隆出的副本共享同一个池。

use sqlx::mysql::MySqlPoolOptions;
use sqlx::MySqlPool;
use std::time::Duration;

/// 创建 MySQL 连接池
///
/// # 参数
/// - `database_url`：形如 `mysql://root:root@localhost:3306/tiku` 的连接串
///
/// # 实现细节
/// - `max_connections(10)`：池中最多同时保持 10 条连接，超过的请求排队等待
/// - `acquire_timeout`：从池中获取连接的最长等待时间，超时则报错（防止线程无限阻塞）
pub async fn create_pool(database_url: &str) -> MySqlPool {
    MySqlPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(5))
        .connect(database_url)
        .await
        .expect("数据库连接失败，请检查 MySQL 是否启动、tiku 库是否存在、账号密码是否正确")
}
