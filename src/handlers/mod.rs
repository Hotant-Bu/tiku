//! 业务处理层（Handler / Controller）
//!
//! 每个文件对应一张表的增删改查接口。
//! axum 提取器(Extractor)约定：
//!   - `State(pool)`：从应用状态中获取共享的 MySQL 连接池
//!   - `Path(id)`：从 URL 路径参数提取，如 /api/regions/{id}
//!   - `Query(q)`：从 URL 查询字符串提取，如 ?page=1&keyword=xx
//!   - `Json(payload)`：从请求体解析 JSON 为结构体

pub mod paper; // 试卷 CRUD + 试卷详情（含关联的试题与地区）
pub mod paper_question_rel; // 试卷-试题关联 CRUD
pub mod paper_region_rel; // 试卷-地区关联 CRUD
pub mod paper_tag; // 试卷标签 CRUD
pub mod question; // 试题标签 CRUD
pub mod question_tag; // 题目标签 CRUD
pub mod region; // 地区 CRUD
mod sql_util; // 内部辅助：部分字段更新的动态 UPDATE 拼装（不对外暴露路由）
