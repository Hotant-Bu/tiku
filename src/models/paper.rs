//! tk_paper 试卷表的实体与 DTO

use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// 试卷实体 —— 与 tk_paper 表字段一一对应
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Paper {
    /// 主键
    pub id: i64,
    /// 地区 ID（冗余字段；正式的试卷-地区关联在 paper_region_relationship 表）
    pub region_id: Option<i64>,
    /// 学段：小学 / 初中 / 高中
    pub school_phase: Option<String>,
    /// 年级
    pub grade: Option<String>,
    /// 学年开始年份，如 2024
    pub school_year_start: Option<i32>,
    /// 学年结束年份，如 2025
    pub school_year_end: Option<i32>,
    /// 学期：第一学期 / 第二学期
    pub school_term: Option<String>,
    /// 科目：语文 / 数学 / 英语 ...
    pub subject: Option<String>,
}

/// 新增/更新试卷的请求体
#[derive(Debug, Deserialize)]
pub struct PaperPayload {
    pub region_id: Option<i64>,
    pub school_phase: Option<String>,
    pub grade: Option<String>,
    pub school_year_start: Option<i32>,
    pub school_year_end: Option<i32>,
    pub school_term: Option<String>,
    pub subject: Option<String>,
}
