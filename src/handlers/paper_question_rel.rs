//! paper_question_relationship 试卷-试题关联表的增删改查接口

use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde_json::{Map, Value};
use sqlx::MySqlPool;

use super::sql_util;
use crate::error::{AppError, AppResult};
use crate::models::common::{ApiResp, PageResult};
use crate::models::paper_question_rel::{
    PaperQuestionRel, PaperQuestionRelPayload, PaperQuestionRelQuery,
};

/// 关联列表（分页，可按 paper_id / question_id 过滤）
///
/// GET /api/paper-questions?paper_id=1&question_id=2&page=1&page_size=10
///
/// 技术说明 —— 动态 WHERE 条件：
///   `? IS NULL OR paper_id = ?` 是常用的"可选过滤"写法：
///   参数为 NULL 时条件恒真（相当于不过滤），有值时按值过滤。
///   这样一套 SQL 同时支持"全部"和"按字段过滤"两种情况，避免拼接 SQL。
pub async fn list(
    State(pool): State<MySqlPool>,
    Query(q): Query<PaperQuestionRelQuery>,
) -> AppResult<Json<ApiResp<PageResult<PaperQuestionRel>>>> {
    let (total,): (i64,) = sqlx::query_as(
        r#"SELECT COUNT(*) FROM paper_question_relationship
           WHERE (? IS NULL OR paper_id = ?) AND (? IS NULL OR question_id = ?)"#,
    )
    .bind(q.paper_id)
    .bind(q.paper_id)
    .bind(q.question_id)
    .bind(q.question_id)
    .fetch_one(&pool)
    .await?;

    let list = sqlx::query_as::<_, PaperQuestionRel>(
        r#"SELECT id, paper_id, question_id FROM paper_question_relationship
           WHERE (? IS NULL OR paper_id = ?) AND (? IS NULL OR question_id = ?)
           ORDER BY id DESC LIMIT ? OFFSET ?"#,
    )
    .bind(q.paper_id)
    .bind(q.paper_id)
    .bind(q.question_id)
    .bind(q.question_id)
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

/// 新增关联
///
/// POST /api/paper-questions   body: { "paper_id": 1, "question_id": 2 }
pub async fn create(
    State(pool): State<MySqlPool>,
    Json(payload): Json<PaperQuestionRelPayload>,
) -> AppResult<Json<ApiResp<PaperQuestionRel>>> {
    // 业务校验：试卷与试题必须真实存在，防止产生指向不存在数据的"脏关联"
    if let Some(pid) = payload.paper_id {
        ensure_exists(&pool, "tk_paper", pid, "试卷").await?;
    }
    if let Some(qid) = payload.question_id {
        ensure_exists(&pool, "tk_questions", qid, "试题").await?;
    }

    let result = sqlx::query(
        "INSERT INTO paper_question_relationship (paper_id, question_id) VALUES (?, ?)",
    )
    .bind(payload.paper_id)
    .bind(payload.question_id)
    .execute(&pool)
    .await?;

    let row = sqlx::query_as::<_, PaperQuestionRel>(
        "SELECT id, paper_id, question_id FROM paper_question_relationship WHERE id = ?",
    )
    .bind(result.last_insert_id() as i64)
    .fetch_one(&pool)
    .await?;

    Ok(ApiResp::ok(row))
}

/// 更新关联（部分字段更新：未出现的字段保留原值）
///
/// PUT /api/paper-questions/{id}
pub async fn update(
    State(pool): State<MySqlPool>,
    Path(id): Path<i64>,
    Json(payload): Json<Map<String, Value>>,
) -> AppResult<Json<ApiResp<PaperQuestionRel>>> {
    // 仅当请求中出现了对应键时，才做目标行存在性校验
    if let Some(pid) = payload.get("paper_id").and_then(|v| v.as_i64()) {
        ensure_exists(&pool, "tk_paper", pid, "试卷").await?;
    }
    if let Some(qid) = payload.get("question_id").and_then(|v| v.as_i64()) {
        ensure_exists(&pool, "tk_questions", qid, "试题").await?;
    }

    sql_util::partial_update(
        &pool,
        "paper_question_relationship",
        id,
        &["paper_id", "question_id"],
        &payload,
    )
    .await?;

    let row = sqlx::query_as::<_, PaperQuestionRel>(
        "SELECT id, paper_id, question_id FROM paper_question_relationship WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("关联不存在: id={}", id)))?;

    Ok(ApiResp::ok(row))
}

/// 删除关联
///
/// DELETE /api/paper-questions/{id}
pub async fn delete(
    State(pool): State<MySqlPool>,
    Path(id): Path<i64>,
) -> AppResult<Json<ApiResp<()>>> {
    let result = sqlx::query("DELETE FROM paper_question_relationship WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("关联不存在: id={}", id)));
    }
    Ok(ApiResp::ok(()))
}

/// 内部辅助：校验某表是否存在指定 id 的记录
/// 由于原表未建外键约束，在应用层做存在性校验来保证数据一致性
async fn ensure_exists(
    pool: &MySqlPool,
    table: &str,
    id: i64,
    name: &str,
) -> AppResult<()> {
    // table 名无法参数化绑定，但此处表名来自代码常量而非用户输入，安全可控
    let sql = format!("SELECT COUNT(*) FROM {} WHERE id = ?", table);
    let (count,): (i64,) = sqlx::query_as(&sql).bind(id).fetch_one(pool).await?;
    if count == 0 {
        return Err(AppError::NotFound(format!("{}不存在: id={}", name, id)));
    }
    Ok(())
}
