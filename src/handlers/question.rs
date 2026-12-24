//! tk_questions 试题标签表的增删改查接口

use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde_json::{Map, Value};
use sqlx::MySqlPool;

use super::sql_util;
use crate::error::{AppError, AppResult};
use crate::models::common::{ApiResp, PageQuery, PageResult};
use crate::models::question::{Question, QuestionPayload};

/// 试题标签列表（分页 + 关键字搜索，对五层模块字段做模糊匹配）
///
/// GET /api/questions?page=1&page_size=10&keyword=函数
pub async fn list(
    State(pool): State<MySqlPool>,
    Query(q): Query<PageQuery>,
) -> AppResult<Json<ApiResp<PageResult<Question>>>> {
    let kw = q
        .keyword
        .as_deref()
        .map(|k| format!("%{}%", k))
        .unwrap_or_else(|| "%".to_string());

    let (total,): (i64,) = sqlx::query_as(
        r#"SELECT COUNT(*) FROM tk_questions
           WHERE COALESCE(one_module,'') LIKE ? OR COALESCE(two_module,'') LIKE ?
              OR COALESCE(three_module,'') LIKE ? OR COALESCE(four_module,'') LIKE ?
              OR COALESCE(five_module,'') LIKE ? OR COALESCE(module_code,'') LIKE ?"#,
    )
    .bind(&kw)
    .bind(&kw)
    .bind(&kw)
    .bind(&kw)
    .bind(&kw)
    .bind(&kw)
    .fetch_one(&pool)
    .await?;

    let list = sqlx::query_as::<_, Question>(
        r#"SELECT id, one_module, two_module, three_module, four_module, five_module, module_code
           FROM tk_questions
           WHERE COALESCE(one_module,'') LIKE ? OR COALESCE(two_module,'') LIKE ?
              OR COALESCE(three_module,'') LIKE ? OR COALESCE(four_module,'') LIKE ?
              OR COALESCE(five_module,'') LIKE ? OR COALESCE(module_code,'') LIKE ?
           ORDER BY id DESC LIMIT ? OFFSET ?"#,
    )
    .bind(&kw)
    .bind(&kw)
    .bind(&kw)
    .bind(&kw)
    .bind(&kw)
    .bind(&kw)
    .bind(q.limit())
    .bind(q.offset())
    .fetch_all(&pool)
    .await?;

    Ok(ApiResp::ok(PageResult {
        list,
        total,
        page: q.page,
        page_size: q.page_size,
    }))
}

/// 全部试题标签（不分页，供下拉选择用）
///
/// GET /api/questions/all
pub async fn list_all(State(pool): State<MySqlPool>) -> AppResult<Json<ApiResp<Vec<Question>>>> {
    let list = sqlx::query_as::<_, Question>(
        r#"SELECT id, one_module, two_module, three_module, four_module, five_module, module_code
           FROM tk_questions ORDER BY id"#,
    )
    .fetch_all(&pool)
    .await?;
    Ok(ApiResp::ok(list))
}

/// 试题标签详情
///
/// GET /api/questions/{id}
pub async fn detail(
    State(pool): State<MySqlPool>,
    Path(id): Path<i64>,
) -> AppResult<Json<ApiResp<Question>>> {
    let row = sqlx::query_as::<_, Question>(
        r#"SELECT id, one_module, two_module, three_module, four_module, five_module, module_code
           FROM tk_questions WHERE id = ?"#,
    )
    .bind(id)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("试题标签不存在: id={}", id)))?;

    Ok(ApiResp::ok(row))
}

/// 新增试题标签
///
/// POST /api/questions
pub async fn create(
    State(pool): State<MySqlPool>,
    Json(payload): Json<QuestionPayload>,
) -> AppResult<Json<ApiResp<Question>>> {
    let result = sqlx::query(
        r#"INSERT INTO tk_questions (one_module, two_module, three_module, four_module, five_module, module_code)
           VALUES (?, ?, ?, ?, ?, ?)"#,
    )
    .bind(&payload.one_module)
    .bind(&payload.two_module)
    .bind(&payload.three_module)
    .bind(&payload.four_module)
    .bind(&payload.five_module)
    .bind(&payload.module_code)
    .execute(&pool)
    .await?;

    let row = sqlx::query_as::<_, Question>(
        r#"SELECT id, one_module, two_module, three_module, four_module, five_module, module_code
           FROM tk_questions WHERE id = ?"#,
    )
    .bind(result.last_insert_id() as i64)
    .fetch_one(&pool)
    .await?;

    Ok(ApiResp::ok(row))
}

/// 更新试题标签（部分字段更新：未出现的字段保留原值）
///
/// PUT /api/questions/{id}
pub async fn update(
    State(pool): State<MySqlPool>,
    Path(id): Path<i64>,
    Json(payload): Json<Map<String, Value>>,
) -> AppResult<Json<ApiResp<Question>>> {
    sql_util::partial_update(
        &pool,
        "tk_questions",
        id,
        &[
            "one_module",
            "two_module",
            "three_module",
            "four_module",
            "five_module",
            "module_code",
        ],
        &payload,
    )
    .await?;

    let row = sqlx::query_as::<_, Question>(
        r#"SELECT id, one_module, two_module, three_module, four_module, five_module, module_code
           FROM tk_questions WHERE id = ?"#,
    )
    .bind(id)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("试题标签不存在: id={}", id)))?;

    Ok(ApiResp::ok(row))
}

/// 删除试题标签
///
/// DELETE /api/questions/{id}
pub async fn delete(
    State(pool): State<MySqlPool>,
    Path(id): Path<i64>,
) -> AppResult<Json<ApiResp<()>>> {
    let result = sqlx::query("DELETE FROM tk_questions WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!(
            "试题标签不存在: id={}",
            id
        )));
    }
    Ok(ApiResp::ok(()))
}
