//! paper_tags 试卷标签表的实体与 DTO

use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// 试卷标签实体 —— 与 paper_tags 表字段一一对应
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct PaperTag {
    /// 主键 ID（MySQL AUTO_INCREMENT）
    pub id: i64,
    /// 标签名称
    pub tag_name: Option<String>,
}

/// 新增/更新试卷标签的请求体
#[derive(Debug, Deserialize)]
pub struct PaperTagPayload {
    pub tag_name: Option<String>,
}
