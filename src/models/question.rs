//! tk_questions 试题（标签体系）表的实体与 DTO
//!
//! 业务说明：该表用"五层模块"对试题打标签：
//!   一级模块(大模块) -> 二级模块 -> 三级模块(知识点) -> 四层(考法) -> 五层(更细做法)
//! 形成一棵树状的试题分类/标签体系。

use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// 试题标签实体 —— 与 tk_questions 表字段一一对应
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Question {
    /// 主键
    pub id: i64,
    /// 一级模块
    pub one_module: Option<String>,
    /// 二级模块
    pub two_module: Option<String>,
    /// 三级模块：知识点
    pub three_module: Option<String>,
    /// 四层：考法
    pub four_module: Option<String>,
    /// 五层：更细做法
    pub five_module: Option<String>,
    /// 模块代码
    pub module_code: Option<String>,
}

/// 新增/更新试题标签的请求体
#[derive(Debug, Deserialize)]
pub struct QuestionPayload {
    pub one_module: Option<String>,
    pub two_module: Option<String>,
    pub three_module: Option<String>,
    pub four_module: Option<String>,
    pub five_module: Option<String>,
    pub module_code: Option<String>,
}
