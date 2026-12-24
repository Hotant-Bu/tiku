//! 配置模块：集中管理运行时配置
//!
//! 设计说明：配置来源优先级为「环境变量 > .env 文件 > 代码默认值」。
//! 数据库密码等敏感信息通过环境变量注入，避免硬编码泄露。

/// 应用全局配置
pub struct Config {
    /// MySQL 连接串，格式：mysql://用户名:密码@主机:端口/数据库名
    /// 例如：mysql://root:123456@localhost:3306/tiku
    pub database_url: String,
    /// HTTP 服务监听端口
    pub port: u16,
}

impl Config {
    /// 从环境变量读取配置，缺省时使用本地开发的默认值
    pub fn from_env() -> Self {
        let database_url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "mysql://root:root@localhost:3306/tiku".to_string());

        let port = std::env::var("PORT")
            .ok()
            .and_then(|p| p.parse::<u16>().ok())
            .unwrap_or(3000);

        Self {
            database_url,
            port,
        }
    }
}
