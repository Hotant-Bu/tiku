//! paper_region_relationship 试卷-地区关联表的实体与 DTO
//!
//! 多对多关系：一张试卷可适用多个地区（如全国卷/多省联考），
//! 一个地区也可有多张试卷，通过中间关联表表达。

use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// 试卷-地区关联实体
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct PaperRegionRel {
    /// 主键 ID
    pub id: i64,
    /// 试卷 ID（对应 tk_paper.id）
    pub paper_id: Option<i64>,
    /// 地区 ID（对应 tk_region.id）
    pub region_id: Option<i64>,
}

/// 新增/更新关联的请求体
#[derive(Debug, Deserialize)]
pub struct PaperRegionRelPayload {
    pub paper_id: Option<i64>,
    pub region_id: Option<i64>,
}

/// 关联列表的分页过滤参数
#[derive(Debug, Deserialize)]
pub struct PaperRegionRelQuery {
    /// 按试卷 ID 过滤（可选）
    pub paper_id: Option<i64>,
    /// 按地区 ID 过滤（可选）
    pub region_id: Option<i64>,
    #[serde(default = "default_page")]
    pub page: i64,
    #[serde(default = "default_page_size")]
    pub page_size: i64,
}

fn default_page() -> i64 {
    1
}
fn default_page_size() -> i64 {
    10
}

impl PaperRegionRelQuery {
    pub fn offset(&self) -> i64 {
        (self.page.max(1) - 1) * self.page_size.clamp(1, 200)
    }
    pub fn limit(&self) -> i64 {
        self.page_size.clamp(1, 200)
    }
}
