//! 统一错误处理模块
//!
//! 技术原理 —— IntoResponse：
//!   axum 要求 handler 的返回值实现 `IntoResponse` trait（特征/接口）。
//!   我们为自定义错误类型实现该 trait，这样 handler 中可以直接用 `?` 运算符
//!   把底层错误（如 sqlx::Error）自动转换为统一格式的 HTTP 错误响应，
//!   类似 Java 中的 @ControllerAdvice 全局异常处理。

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

/// 应用统一错误类型
pub enum AppError {
    /// 数据库相关错误（连接失败、SQL 执行失败、约束冲突等）
    Db(sqlx::Error),
    /// 资源不存在（对应 HTTP 404）
    NotFound(String),
    /// 请求参数非法（对应 HTTP 400）
    BadRequest(String),
}

/// From trait：定义"自动类型转换"。
/// 当函数返回 `Result<_, AppError>` 且内部使用 `?` 传播 sqlx::Error 时，
/// 编译器自动调用此方法完成 sqlx::Error -> AppError 的转换。
impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        AppError::Db(e)
    }
}

/// 实现 IntoResponse：把错误转为 JSON 格式的 HTTP 响应
/// 统一响应体结构：{ "code": 非0, "message": "错误描述" }
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::Db(e) => {
                // 记录详细错误到服务端日志，但不把内部细节（如 SQL 语句）暴露给前端
                tracing::error!("数据库错误: {:?}", e);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "数据库操作失败".to_string(),
                )
            }
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
        };

        let body = Json(json!({
            "code": status.as_u16(),
            "message": message,
        }));
        (status, body).into_response()
    }
}

/// handler 的通用返回类型别名，简化签名书写
/// 等价于 Result<T, AppError>
pub type AppResult<T> = Result<T, AppError>;
