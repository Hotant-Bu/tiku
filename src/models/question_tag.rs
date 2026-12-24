//! question_tags 题目标签表的实体与 DTO
//!
//! 该表为树形结构：`parent_tag_id` 指向父级标签主键，0 表示顶级标签（无父级）。

use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// 题目标签实体 —— 与 question_tags 表字段一一对应
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct QuestionTag {
    /// 主键 ID（MySQL AUTO_INCREMENT）
    pub id: i64,
    /// 标签名称
    pub tag_name: Option<String>,
    /// 父级标签 ID：0 表示顶级标签
    pub parent_tag_id: i64,
}

/// 新增/更新题目标签的请求体
#[derive(Debug, Deserialize)]
pub struct QuestionTagPayload {
    pub tag_name: Option<String>,
    /// 父级标签 ID；缺省或 0 表示顶级标签
    pub parent_tag_id: Option<i64>,
}
