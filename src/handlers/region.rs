//! tk_region 地区表的增删改查接口

use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde_json::{Map, Value};
use sqlx::MySqlPool;

use super::sql_util;
use crate::error::{AppError, AppResult};
use crate::models::common::{ApiResp, PageQuery, PageResult};
use crate::models::region::{Region, RegionPayload};

/// 地区列表（分页 + 关键字模糊搜索）
///
/// GET /api/regions?page=1&page_size=10&keyword=北京
///
/// 技术说明 —— 参数化查询：
///   sqlx 的 `.bind()` 使用预编译参数（prepared statement），
///   参数以占位符 `?` 传入而非字符串拼接，从机制上杜绝 SQL 注入。
pub async fn list(
    State(pool): State<MySqlPool>,
    Query(q): Query<PageQuery>,
) -> AppResult<Json<ApiResp<PageResult<Region>>>> {
    // LIKE 通配符 % 在参数值中拼接（而不是在 SQL 中拼接参数），仍然安全
    let kw = q
        .keyword
        .as_deref()
        .map(|k| format!("%{}%", k))
        .unwrap_or_else(|| "%".to_string());

    // 第一步：统计总数（用于前端分页器显示总条数）
    let (total,): (i64,) = sqlx::query_as(
        r#"SELECT COUNT(*) FROM tk_region
           WHERE COALESCE(country,'') LIKE ? OR COALESCE(province,'') LIKE ?
              OR COALESCE(city,'') LIKE ? OR COALESCE(district,'') LIKE ?"#,
    )
    .bind(&kw)
    .bind(&kw)
    .bind(&kw)
    .bind(&kw)
    .fetch_one(&pool)
    .await?;

    // 第二步：查询当前页数据
    let list = sqlx::query_as::<_, Region>(
        r#"SELECT id, country, province, city, district FROM tk_region
           WHERE COALESCE(country,'') LIKE ? OR COALESCE(province,'') LIKE ?
              OR COALESCE(city,'') LIKE ? OR COALESCE(district,'') LIKE ?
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

/// 地区下拉选项：不分页返回全部（供试卷表单等场景选择）
///
/// GET /api/regions/all
pub async fn list_all(State(pool): State<MySqlPool>) -> AppResult<Json<ApiResp<Vec<Region>>>> {
    let list = sqlx::query_as::<_, Region>(
        "SELECT id, country, province, city, district FROM tk_region ORDER BY id",
    )
    .fetch_all(&pool)
    .await?;
    Ok(ApiResp::ok(list))
}

/// 地区详情
///
/// GET /api/regions/{id}
pub async fn detail(
    State(pool): State<MySqlPool>,
    Path(id): Path<i64>,
) -> AppResult<Json<ApiResp<Region>>> {
    let row = sqlx::query_as::<_, Region>(
        "SELECT id, country, province, city, district FROM tk_region WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(&pool) // fetch_optional：查不到返回 None 而非报错
    .await?
    .ok_or_else(|| AppError::NotFound(format!("地区不存在: id={}", id)))?;

    Ok(ApiResp::ok(row))
}

/// 新增地区
///
/// POST /api/regions   body: { "country": "中国", "province": "北京", ... }
///
/// `result.last_insert_id()`：MySQL 特有 API，返回 AUTO_INCREMENT 生成的主键
pub async fn create(
    State(pool): State<MySqlPool>,
    Json(payload): Json<RegionPayload>,
) -> AppResult<Json<ApiResp<Region>>> {
    let result = sqlx::query(
        "INSERT INTO tk_region (country, province, city, district) VALUES (?, ?, ?, ?)",
    )
    .bind(&payload.country)
    .bind(&payload.province)
    .bind(&payload.city)
    .bind(&payload.district)
    .execute(&pool)
    .await?;

    let id = result.last_insert_id() as i64;

    // 回查插入的行，返回完整实体给前端
    let row = sqlx::query_as::<_, Region>(
        "SELECT id, country, province, city, district FROM tk_region WHERE id = ?",
    )
    .bind(id)
    .fetch_one(&pool)
    .await?;

    Ok(ApiResp::ok(row))
}

/// 更新地区（部分字段更新）
///
/// PUT /api/regions/{id}   body 例如：{ "city": "上海" }
/// 只更新 JSON 中出现的字段，未出现的字段保留数据库原值；
/// 显式传 null 才表示将该字段清为 NULL。
pub async fn update(
    State(pool): State<MySqlPool>,
    Path(id): Path<i64>,
    Json(payload): Json<Map<String, Value>>,
) -> AppResult<Json<ApiResp<Region>>> {
    sql_util::partial_update(
        &pool,
        "tk_region",
        id,
        &["country", "province", "city", "district"],
        &payload,
    )
    .await?;

    // 回查行；不存在则 404（也覆盖了"该 id 不存在"的场景）
    let row = sqlx::query_as::<_, Region>(
        "SELECT id, country, province, city, district FROM tk_region WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("地区不存在: id={}", id)))?;

    Ok(ApiResp::ok(row))
}

/// 删除地区
///
/// DELETE /api/regions/{id}
pub async fn delete(
    State(pool): State<MySqlPool>,
    Path(id): Path<i64>,
) -> AppResult<Json<ApiResp<()>>> {
    let result = sqlx::query("DELETE FROM tk_region WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("地区不存在: id={}", id)));
    }
    Ok(ApiResp::ok(()))
}
