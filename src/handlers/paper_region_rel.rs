//! paper_region_relationship 试卷-地区关联表的增删改查接口

use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde_json::{Map, Value};
use sqlx::MySqlPool;

use super::sql_util;
use crate::error::{AppError, AppResult};
use crate::models::common::{ApiResp, PageResult};
use crate::models::paper_region_rel::{
    PaperRegionRel, PaperRegionRelPayload, PaperRegionRelQuery,
};

/// 关联列表（分页，可按 paper_id / region_id 过滤）
///
/// GET /api/paper-regions?paper_id=1&region_id=2&page=1&page_size=10
pub async fn list(
    State(pool): State<MySqlPool>,
    Query(q): Query<PaperRegionRelQuery>,
) -> AppResult<Json<ApiResp<PageResult<PaperRegionRel>>>> {
    let (total,): (i64,) = sqlx::query_as(
        r#"SELECT COUNT(*) FROM paper_region_relationship
           WHERE (? IS NULL OR paper_id = ?) AND (? IS NULL OR region_id = ?)"#,
    )
    .bind(q.paper_id)
    .bind(q.paper_id)
    .bind(q.region_id)
    .bind(q.region_id)
    .fetch_one(&pool)
    .await?;

    let list = sqlx::query_as::<_, PaperRegionRel>(
        r#"SELECT id, paper_id, region_id FROM paper_region_relationship
           WHERE (? IS NULL OR paper_id = ?) AND (? IS NULL OR region_id = ?)
           ORDER BY id DESC LIMIT ? OFFSET ?"#,
    )
    .bind(q.paper_id)
    .bind(q.paper_id)
    .bind(q.region_id)
    .bind(q.region_id)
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
/// POST /api/paper-regions   body: { "paper_id": 1, "region_id": 2 }
pub async fn create(
    State(pool): State<MySqlPool>,
    Json(payload): Json<PaperRegionRelPayload>,
) -> AppResult<Json<ApiResp<PaperRegionRel>>> {
    // 应用层存在性校验（原表无外键约束）
    if let Some(pid) = payload.paper_id {
        ensure_exists(&pool, "tk_paper", pid, "试卷").await?;
    }
    if let Some(rid) = payload.region_id {
        ensure_exists(&pool, "tk_region", rid, "地区").await?;
    }

    let result = sqlx::query(
        "INSERT INTO paper_region_relationship (paper_id, region_id) VALUES (?, ?)",
    )
    .bind(payload.paper_id)
    .bind(payload.region_id)
    .execute(&pool)
    .await?;

    let row = sqlx::query_as::<_, PaperRegionRel>(
        "SELECT id, paper_id, region_id FROM paper_region_relationship WHERE id = ?",
    )
    .bind(result.last_insert_id() as i64)
    .fetch_one(&pool)
    .await?;

    Ok(ApiResp::ok(row))
}

/// 更新关联（部分字段更新：未出现的字段保留原值）
///
/// PUT /api/paper-regions/{id}
pub async fn update(
    State(pool): State<MySqlPool>,
    Path(id): Path<i64>,
    Json(payload): Json<Map<String, Value>>,
) -> AppResult<Json<ApiResp<PaperRegionRel>>> {
    if let Some(pid) = payload.get("paper_id").and_then(|v| v.as_i64()) {
        ensure_exists(&pool, "tk_paper", pid, "试卷").await?;
    }
    if let Some(rid) = payload.get("region_id").and_then(|v| v.as_i64()) {
        ensure_exists(&pool, "tk_region", rid, "地区").await?;
    }

    sql_util::partial_update(
        &pool,
        "paper_region_relationship",
        id,
        &["paper_id", "region_id"],
        &payload,
    )
    .await?;

    let row = sqlx::query_as::<_, PaperRegionRel>(
        "SELECT id, paper_id, region_id FROM paper_region_relationship WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("关联不存在: id={}", id)))?;

    Ok(ApiResp::ok(row))
}

/// 删除关联
///
/// DELETE /api/paper-regions/{id}
pub async fn delete(
    State(pool): State<MySqlPool>,
    Path(id): Path<i64>,
) -> AppResult<Json<ApiResp<()>>> {
    let result = sqlx::query("DELETE FROM paper_region_relationship WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("关联不存在: id={}", id)));
    }
    Ok(ApiResp::ok(()))
}

/// 内部辅助：校验某表是否存在指定 id 的记录
async fn ensure_exists(
    pool: &MySqlPool,
    table: &str,
    id: i64,
    name: &str,
) -> AppResult<()> {
    let sql = format!("SELECT COUNT(*) FROM {} WHERE id = ?", table);
    let (count,): (i64,) = sqlx::query_as(&sql).bind(id).fetch_one(pool).await?;
    if count == 0 {
        return Err(AppError::NotFound(format!("{}不存在: id={}", name, id)));
    }
    Ok(())
}
