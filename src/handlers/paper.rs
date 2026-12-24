//! tk_paper 试卷表的增删改查接口
//! 额外提供试卷详情接口：一次性返回试卷本身 + 关联的试题列表 + 关联的地区列表

use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::Serialize;
use sqlx::MySqlPool;

use crate::error::{AppError, AppResult};
use crate::models::common::{ApiResp, PageQuery, PageResult};
use crate::models::paper::{Paper, PaperPayload};
use crate::models::question::Question;
use crate::models::region::Region;

/// 试卷列表（分页 + 关键字搜索：学段/年级/学期/科目）
///
/// GET /api/papers?page=1&page_size=10&keyword=数学
pub async fn list(
    State(pool): State<MySqlPool>,
    Query(q): Query<PageQuery>,
) -> AppResult<Json<ApiResp<PageResult<Paper>>>> {
    let kw = q
        .keyword
        .as_deref()
        .map(|k| format!("%{}%", k))
        .unwrap_or_else(|| "%".to_string());

    let (total,): (i64,) = sqlx::query_as(
        r#"SELECT COUNT(*) FROM tk_paper
           WHERE COALESCE(school_phase,'') LIKE ? OR COALESCE(grade,'') LIKE ?
              OR COALESCE(school_term,'') LIKE ? OR COALESCE(subject,'') LIKE ?"#,
    )
    .bind(&kw)
    .bind(&kw)
    .bind(&kw)
    .bind(&kw)
    .fetch_one(&pool)
    .await?;

    let list = sqlx::query_as::<_, Paper>(
        r#"SELECT id, region_id, school_phase, grade, school_year_start, school_year_end,
                  school_term, subject
           FROM tk_paper
           WHERE COALESCE(school_phase,'') LIKE ? OR COALESCE(grade,'') LIKE ?
              OR COALESCE(school_term,'') LIKE ? OR COALESCE(subject,'') LIKE ?
           ORDER BY id DESC LIMIT ? OFFSET ?"#,
    )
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

/// 试卷详情（聚合查询）
///
/// GET /api/papers/{id}
///
/// 技术说明 —— JOIN 查询：
///   通过两次 LEFT JOIN（左连接）把关联表展开成"试卷 -> 试题/地区"的聚合结果。
///   左连接特点：即使试卷暂无关联数据，试卷本身仍会返回（关联列表为空数组）。
#[derive(Serialize)]
pub struct PaperDetail {
    #[serde(flatten)] // flatten：把 Paper 的字段平铺到本结构体，JSON 中不存在嵌套的 "paper" 字段
    pub paper: Paper,
    pub questions: Vec<Question>,
    pub regions: Vec<Region>,
}

pub async fn detail(
    State(pool): State<MySqlPool>,
    Path(id): Path<i64>,
) -> AppResult<Json<ApiResp<PaperDetail>>> {
    let paper = sqlx::query_as::<_, Paper>(
        r#"SELECT id, region_id, school_phase, grade, school_year_start, school_year_end,
                  school_term, subject
           FROM tk_paper WHERE id = ?"#,
    )
    .bind(id)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("试卷不存在: id={}", id)))?;

    // 关联的试题：关联表 INNER JOIN 试题表
    let questions = sqlx::query_as::<_, Question>(
        r#"SELECT q.id, q.one_module, q.two_module, q.three_module, q.four_module, q.five_module
           FROM paper_question_relationship r
           JOIN tk_questions q ON q.id = r.question_id
           WHERE r.paper_id = ?
           ORDER BY r.id"#,
    )
    .bind(id)
    .fetch_all(&pool)
    .await?;

    // 关联的地区：关联表 INNER JOIN 地区表
    let regions = sqlx::query_as::<_, Region>(
        r#"SELECT g.id, g.country, g.province, g.city, g.district
           FROM paper_region_relationship r
           JOIN tk_region g ON g.id = r.region_id
           WHERE r.paper_id = ?
           ORDER BY r.id"#,
    )
    .bind(id)
    .fetch_all(&pool)
    .await?;

    Ok(ApiResp::ok(PaperDetail {
        paper,
        questions,
        regions,
    }))
}

/// 新增试卷
///
/// POST /api/papers
pub async fn create(
    State(pool): State<MySqlPool>,
    Json(payload): Json<PaperPayload>,
) -> AppResult<Json<ApiResp<Paper>>> {
    let result = sqlx::query(
        r#"INSERT INTO tk_paper
           (region_id, school_phase, grade, school_year_start, school_year_end, school_term, subject)
           VALUES (?, ?, ?, ?, ?, ?, ?)"#,
    )
    .bind(payload.region_id)
    .bind(&payload.school_phase)
    .bind(&payload.grade)
    .bind(payload.school_year_start)
    .bind(payload.school_year_end)
    .bind(&payload.school_term)
    .bind(&payload.subject)
    .execute(&pool)
    .await?;

    let row = sqlx::query_as::<_, Paper>(
        r#"SELECT id, region_id, school_phase, grade, school_year_start, school_year_end,
                  school_term, subject
           FROM tk_paper WHERE id = ?"#,
    )
    .bind(result.last_insert_id() as i64)
    .fetch_one(&pool)
    .await?;

    Ok(ApiResp::ok(row))
}

/// 更新试卷
///
/// PUT /api/papers/{id}
pub async fn update(
    State(pool): State<MySqlPool>,
    Path(id): Path<i64>,
    Json(payload): Json<PaperPayload>,
) -> AppResult<Json<ApiResp<Paper>>> {
    let result = sqlx::query(
        r#"UPDATE tk_paper
           SET region_id=?, school_phase=?, grade=?, school_year_start=?,
               school_year_end=?, school_term=?, subject=?
           WHERE id=?"#,
    )
    .bind(payload.region_id)
    .bind(&payload.school_phase)
    .bind(&payload.grade)
    .bind(payload.school_year_start)
    .bind(payload.school_year_end)
    .bind(&payload.school_term)
    .bind(&payload.subject)
    .bind(id)
    .execute(&pool)
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("试卷不存在: id={}", id)));
    }

    let row = sqlx::query_as::<_, Paper>(
        r#"SELECT id, region_id, school_phase, grade, school_year_start, school_year_end,
                  school_term, subject
           FROM tk_paper WHERE id = ?"#,
    )
    .bind(id)
    .fetch_one(&pool)
    .await?;

    Ok(ApiResp::ok(row))
}

/// 删除试卷
///
/// DELETE /api/papers/{id}
/// 注意：同时清理该试卷的两类关联记录，避免产生孤儿数据（orphan records）
pub async fn delete(
    State(pool): State<MySqlPool>,
    Path(id): Path<i64>,
) -> AppResult<Json<ApiResp<()>>> {
    // 先删关联（业务上"试卷没了，关联关系也应消失"）
    sqlx::query("DELETE FROM paper_question_relationship WHERE paper_id = ?")
        .bind(id)
        .execute(&pool)
        .await?;
    sqlx::query("DELETE FROM paper_region_relationship WHERE paper_id = ?")
        .bind(id)
        .execute(&pool)
        .await?;

    let result = sqlx::query("DELETE FROM tk_paper WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("试卷不存在: id={}", id)));
    }
    Ok(ApiResp::ok(()))
}
