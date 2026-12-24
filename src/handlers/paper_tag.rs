//! paper_tags 试卷标签表的增删改查接口

use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde_json::{Map, Value};
use sqlx::MySqlPool;

use super::sql_util;
use crate::error::{AppError, AppResult};
use crate::models::common::{ApiResp, PageQuery, PageResult};
use crate::models::paper_tag::{PaperTag, PaperTagPayload};

/// 试卷标签列表（分页 + 关键字模糊搜索）
///
/// GET /api/paper-tags?page=1&page_size=10&keyword=期中
pub async fn list(
    State(pool): State<MySqlPool>,
    Query(q): Query<PageQuery>,
) -> AppResult<Json<ApiResp<PageResult<PaperTag>>>> {
    let kw = q
        .keyword
        .as_deref()
        .map(|k| format!("%{}%", k))
        .unwrap_or_else(|| "%".to_string());

    let (total,): (i64,) = sqlx::query_as(
        r#"SELECT COUNT(*) FROM paper_tags
           WHERE COALESCE(tag_name,'') LIKE ?"#,
    )
    .bind(&kw)
    .fetch_one(&pool)
    .await?;

    let list = sqlx::query_as::<_, PaperTag>(
        r#"SELECT id, tag_name FROM paper_tags
           WHERE COALESCE(tag_name,'') LIKE ?
           ORDER BY id DESC LIMIT ? OFFSET ?"#,
    )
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

/// 全部试卷标签（不分页，供下拉选择用）
///
/// GET /api/paper-tags/all
pub async fn list_all(State(pool): State<MySqlPool>) -> AppResult<Json<ApiResp<Vec<PaperTag>>>> {
    let list = sqlx::query_as::<_, PaperTag>("SELECT id, tag_name FROM paper_tags ORDER BY id")
        .fetch_all(&pool)
        .await?;
    Ok(ApiResp::ok(list))
}

/// 试卷标签详情
///
/// GET /api/paper-tags/{id}
pub async fn detail(
    State(pool): State<MySqlPool>,
    Path(id): Path<i64>,
) -> AppResult<Json<ApiResp<PaperTag>>> {
    let row = sqlx::query_as::<_, PaperTag>("SELECT id, tag_name FROM paper_tags WHERE id = ?")
        .bind(id)
        .fetch_optional(&pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("试卷标签不存在: id={}", id)))?;

    Ok(ApiResp::ok(row))
}

/// 新增试卷标签
///
/// POST /api/paper-tags   body: { "tag_name": "期中考试" }
pub async fn create(
    State(pool): State<MySqlPool>,
    Json(payload): Json<PaperTagPayload>,
) -> AppResult<Json<ApiResp<PaperTag>>> {
    let result = sqlx::query("INSERT INTO paper_tags (tag_name) VALUES (?)")
        .bind(&payload.tag_name)
        .execute(&pool)
        .await?;

    let row = sqlx::query_as::<_, PaperTag>("SELECT id, tag_name FROM paper_tags WHERE id = ?")
        .bind(result.last_insert_id() as i64)
        .fetch_one(&pool)
        .await?;

    Ok(ApiResp::ok(row))
}

/// 更新试卷标签（部分字段更新：未出现的字段保留原值）
///
/// PUT /api/paper-tags/{id}
pub async fn update(
    State(pool): State<MySqlPool>,
    Path(id): Path<i64>,
    Json(payload): Json<Map<String, Value>>,
) -> AppResult<Json<ApiResp<PaperTag>>> {
    sql_util::partial_update(&pool, "paper_tags", id, &["tag_name"], &payload).await?;

    let row = sqlx::query_as::<_, PaperTag>("SELECT id, tag_name FROM paper_tags WHERE id = ?")
        .bind(id)
        .fetch_optional(&pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("试卷标签不存在: id={}", id)))?;

    Ok(ApiResp::ok(row))
}

/// 删除试卷标签
///
/// DELETE /api/paper-tags/{id}
pub async fn delete(
    State(pool): State<MySqlPool>,
    Path(id): Path<i64>,
) -> AppResult<Json<ApiResp<()>>> {
    let result = sqlx::query("DELETE FROM paper_tags WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("试卷标签不存在: id={}", id)));
    }
    Ok(ApiResp::ok(()))
}
