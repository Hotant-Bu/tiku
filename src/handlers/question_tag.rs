//! question_tags 题目标签表的增删改查接口

use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde_json::{Map, Value};
use sqlx::MySqlPool;

use super::sql_util;
use crate::error::{AppError, AppResult};
use crate::models::common::{ApiResp, PageQuery, PageResult};
use crate::models::question_tag::{QuestionTag, QuestionTagPayload};

/// 题目标签列表（分页 + 关键字模糊搜索）
///
/// GET /api/question-tags?page=1&page_size=10&keyword=选择题
pub async fn list(
    State(pool): State<MySqlPool>,
    Query(q): Query<PageQuery>,
) -> AppResult<Json<ApiResp<PageResult<QuestionTag>>>> {
    let kw = q
        .keyword
        .as_deref()
        .map(|k| format!("%{}%", k))
        .unwrap_or_else(|| "%".to_string());

    let (total,): (i64,) = sqlx::query_as(
        r#"SELECT COUNT(*) FROM question_tags
           WHERE COALESCE(tag_name,'') LIKE ?"#,
    )
    .bind(&kw)
    .fetch_one(&pool)
    .await?;

    let list = sqlx::query_as::<_, QuestionTag>(
        r#"SELECT id, tag_name, parent_tag_id FROM question_tags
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

/// 全部题目标签（不分页，供下拉选择用）
///
/// GET /api/question-tags/all
pub async fn list_all(State(pool): State<MySqlPool>) -> AppResult<Json<ApiResp<Vec<QuestionTag>>>> {
    let list = sqlx::query_as::<_, QuestionTag>(
        "SELECT id, tag_name, parent_tag_id FROM question_tags ORDER BY id",
    )
        .fetch_all(&pool)
        .await?;
    Ok(ApiResp::ok(list))
}

/// 题目标签详情
///
/// GET /api/question-tags/{id}
pub async fn detail(
    State(pool): State<MySqlPool>,
    Path(id): Path<i64>,
) -> AppResult<Json<ApiResp<QuestionTag>>> {
    let row = sqlx::query_as::<_, QuestionTag>(
        "SELECT id, tag_name, parent_tag_id FROM question_tags WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("题目标签不存在: id={}", id)))?;

    Ok(ApiResp::ok(row))
}

/// 新增题目标签
///
/// POST /api/question-tags   body: { "tag_name": "选择题", "parent_tag_id": 1 }
pub async fn create(
    State(pool): State<MySqlPool>,
    Json(payload): Json<QuestionTagPayload>,
) -> AppResult<Json<ApiResp<QuestionTag>>> {
    let parent_id = payload.parent_tag_id.unwrap_or(0);
    if parent_id != 0 {
        ensure_exists(&pool, parent_id).await?;
    }

    let result = sqlx::query("INSERT INTO question_tags (tag_name, parent_tag_id) VALUES (?, ?)")
        .bind(&payload.tag_name)
        .bind(parent_id)
        .execute(&pool)
        .await?;

    let row = sqlx::query_as::<_, QuestionTag>(
        "SELECT id, tag_name, parent_tag_id FROM question_tags WHERE id = ?",
    )
    .bind(result.last_insert_id() as i64)
    .fetch_one(&pool)
    .await?;

    Ok(ApiResp::ok(row))
}

/// 更新题目标签（部分字段更新：未出现的字段保留原值）
///
/// PUT /api/question-tags/{id}
pub async fn update(
    State(pool): State<MySqlPool>,
    Path(id): Path<i64>,
    Json(payload): Json<Map<String, Value>>,
) -> AppResult<Json<ApiResp<QuestionTag>>> {
    // 若请求中显式修改了 parent_tag_id，做合法性校验：
    // 不能指向自己，也不能指向不存在的标签；0 表示顶级，合法。
    if let Some(pid) = payload.get("parent_tag_id").and_then(|v| v.as_i64()) {
        if pid == id {
            return Err(AppError::BadRequest("父级标签不能是自身".to_string()));
        }
        if pid != 0 {
            ensure_exists(&pool, pid).await?;
        }
    }

    sql_util::partial_update(
        &pool,
        "question_tags",
        id,
        &["tag_name", "parent_tag_id"],
        &payload,
    )
    .await?;

    let row = sqlx::query_as::<_, QuestionTag>(
        "SELECT id, tag_name, parent_tag_id FROM question_tags WHERE id = ?",
    )
        .bind(id)
        .fetch_optional(&pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("题目标签不存在: id={}", id)))?;

    Ok(ApiResp::ok(row))
}

/// 校验父级标签存在（parent_tag_id = 0 表示顶级，无需校验）
async fn ensure_exists(pool: &MySqlPool, parent_id: i64) -> AppResult<()> {
    let (cnt,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM question_tags WHERE id = ?")
        .bind(parent_id)
        .fetch_one(pool)
        .await?;
    if cnt == 0 {
        return Err(AppError::BadRequest(format!(
            "父级标签不存在: id={}",
            parent_id
        )));
    }
    Ok(())
}

/// 删除题目标签
///
/// DELETE /api/question-tags/{id}
pub async fn delete(
    State(pool): State<MySqlPool>,
    Path(id): Path<i64>,
) -> AppResult<Json<ApiResp<()>>> {
    let result = sqlx::query("DELETE FROM question_tags WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("题目标签不存在: id={}", id)));
    }
    Ok(ApiResp::ok(()))
}
