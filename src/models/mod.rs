//! 数据模型层（Model）
//!
//! 职责：定义与数据库表一一对应的 Rust 结构体，以及请求/响应 DTO。
//! sqlx 通过 `FromRow` derive 宏自动把查询结果集的行映射为结构体实例
//! （要求字段名与列名一致，类型可互转）。

pub mod common; // 通用类型：分页参数、统一响应包装
pub mod paper; // tk_paper 试卷表
pub mod paper_question_rel; // paper_question_relationship 试卷-试题关联表
pub mod paper_region_rel; // paper_region_relationship 试卷-地区关联表
pub mod paper_tag; // paper_tags 试卷标签表
pub mod question; // tk_questions 试题（标签体系：模块/知识点/考法）
pub mod question_tag; // question_tags 题目标签表
pub mod region; // tk_region 地区表
