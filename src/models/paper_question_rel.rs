//! paper_question_relationship 试卷-试题关联表的实体与 DTO
//!
//! 多对多关系：一张试卷包含多道试题，一道试题可出现在多张试卷中，
//! 通过中间关联表表达（典型的 junction table / 关联表设计）。

use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// 试卷-试题关联实体
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct PaperQuestionRel {
    /// 主键 ID
    pub id: i64,
    /// 试卷 ID（对应 tk_paper.id）
    pub paper_id: Option<i64>,
    /// 试题 ID（对应 tk_questions.id）
    pub question_id: Option<i64>,
}

/// 新增/更新关联的请求体
#[derive(Debug, Deserialize)]
pub struct PaperQuestionRelPayload {
    pub paper_id: Option<i64>,
    pub question_id: Option<i64>,
}

/// 关联列表的分页过滤参数
#[derive(Debug, Deserialize)]
pub struct PaperQuestionRelQuery {
    /// 按试卷 ID 过滤（可选）
    pub paper_id: Option<i64>,
    /// 按试题 ID 过滤（可选）
    pub question_id: Option<i64>,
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

impl PaperQuestionRelQuery {
    pub fn offset(&self) -> i64 {
        (self.page.max(1) - 1) * self.page_size.clamp(1, 200)
    }
    pub fn limit(&self) -> i64 {
        self.page_size.clamp(1, 200)
    }
}
