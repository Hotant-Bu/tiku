//! 路由注册模块：集中定义所有 REST API 端点
//!
//! 设计采用 RESTful 风格：
//!   GET    /api/xxx        列表（分页）
//!   GET    /api/xxx/all    全量（下拉选项用）
//!   GET    /api/xxx/{id}   详情
//!   POST   /api/xxx        新增
//!   PUT    /api/xxx/{id}   更新
//!   DELETE /api/xxx/{id}   删除
//!
//! 注意：axum 0.8 的路径参数语法是 `{id}`（早期版本是 `:id`，已废弃）。
//! `with_state(pool)`：把连接池作为"应用状态"注入路由器，
//! handler 中通过 `State(pool): State<MySqlPool>` 提取。

use axum::{
    routing::{get, put},
    Router,
};
use sqlx::MySqlPool;

use crate::handlers::{paper, paper_question_rel, paper_region_rel, question, region};

/// 创建完整的路由器（参数为共享的 MySQL 连接池）
pub fn create_router(pool: MySqlPool) -> Router {
    Router::new()
        // ===== 地区 tk_region =====
        .route("/api/regions", get(region::list).post(region::create))
        .route("/api/regions/all", get(region::list_all))
        .route(
            "/api/regions/{id}",
            get(region::detail)
                .put(region::update)
                .delete(region::delete),
        )
        // ===== 试题标签 tk_questions =====
        .route(
            "/api/questions",
            get(question::list).post(question::create),
        )
        .route("/api/questions/all", get(question::list_all))
        .route(
            "/api/questions/{id}",
            get(question::detail)
                .put(question::update)
                .delete(question::delete),
        )
        // ===== 试卷 tk_paper =====
        .route("/api/papers", get(paper::list).post(paper::create))
        .route(
            "/api/papers/{id}",
            get(paper::detail)
                .put(paper::update)
                .delete(paper::delete),
        )
        // ===== 试卷-试题关联 =====
        .route(
            "/api/paper-questions",
            get(paper_question_rel::list).post(paper_question_rel::create),
        )
        .route(
            "/api/paper-questions/{id}",
            put(paper_question_rel::update).delete(paper_question_rel::delete),
        )
        // ===== 试卷-地区关联 =====
        .route(
            "/api/paper-regions",
            get(paper_region_rel::list).post(paper_region_rel::create),
        )
        .route(
            "/api/paper-regions/{id}",
            put(paper_region_rel::update).delete(paper_region_rel::delete),
        )
        .with_state(pool)
}
