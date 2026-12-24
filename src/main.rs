//! 试卷/试题标签管理系统 —— 后端入口
//!
//! 技术栈说明：
//! - axum：Web 框架，负责 HTTP 路由与请求处理（类似 Java 的 SpringMVC、Node 的 Express）
//! - tokio：异步运行时，`#[tokio::main]` 宏将 main 函数包装为异步任务并启动多线程调度器
//! - sqlx：MySQL 异步驱动 + 连接池（连接池：预先创建一批数据库连接复用，避免每次请求都新建 TCP 连接）
//! - tower_http：CORS 中间件（浏览器同源策略限制跨域请求，需服务端显式放行）

// ===== 模块声明：Rust 的模块系统，每个 mod 对应一个文件或目录 =====
mod config; // 配置模块：读取环境变量
mod db; // 数据库模块：创建连接池
mod error; // 统一错误类型：把各类错误转成 HTTP 响应
mod handlers; // 业务处理层：每个表一个 handler 文件
mod models; // 数据模型层：与数据库表一一对应的结构体
mod routes; // 路由注册：把 URL 路径映射到 handler 函数

use tokio::net::TcpListener;
use tower_http::cors::{Any, CorsLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

/// 程序入口。`#[tokio::main]` 是过程宏，展开后等价于：
/// ```rust
/// fn main() {
///     tokio::runtime::Runtime::new().unwrap().block_on(async { ... })
/// }
/// ```
/// 即：创建异步运行时 -> 在运行时中阻塞执行 async 代码块
#[tokio::main]
async fn main() {
    // 1. 加载 .env 文件中的环境变量（若文件不存在则忽略，不报错）
    //    dotenvy 会把文件里的 KEY=VALUE 注入到 std::env 环境变量中
    let _ = dotenvy::dotenv();

    // 2. 初始化结构化日志系统
    //    EnvFilter：从环境变量 RUST_LOG 读取日志级别，例如 RUST_LOG=debug
    //    默认级别：本 crate 用 debug，其余依赖用 info
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "tiku=debug,tower_http=debug,sqlx=warn".into()),
        )
        .with(tracing_subscriber::fmt::layer()) // fmt layer：把日志格式化输出到控制台
        .init();

    // 3. 读取配置（数据库连接串、监听端口等）
    let cfg = config::Config::from_env();

    // 4. 创建 MySQL 连接池
    //    MySqlPool 内部维护多条连接，查询时自动借出、用完归还
    let pool = db::create_pool(&cfg.database_url).await;

    // 5. 构建路由 + 挂载 CORS 中间件
    //    中间件(Middleware)：在请求到达 handler 前后做统一处理（这里是加跨域响应头）
    let app = routes::create_router(pool).layer(
        CorsLayer::new()
            .allow_origin(Any) // 允许任意来源（开发环境；生产应指定前端域名）
            .allow_methods(Any) // 允许任意 HTTP 方法（GET/POST/PUT/DELETE/OPTIONS）
            .allow_headers(Any), // 允许任意请求头（Content-Type 等）
    );

    // 6. 绑定端口并启动 HTTP 服务
    //    axum::serve 内部基于 hyper（Rust 底层 HTTP 库）
    let addr = format!("0.0.0.0:{}", cfg.port);
    let listener = TcpListener::bind(&addr)
        .await
        .expect("端口绑定失败，请检查端口是否被占用");

    tracing::info!("服务已启动: http://{}", addr);

    axum::serve(listener, app).await.expect("HTTP 服务异常退出");
}
