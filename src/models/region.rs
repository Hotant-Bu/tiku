//! tk_region 地区表的实体与 DTO

use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// 地区实体 —— 与 tk_region 表字段一一对应
///
/// `Option<String>`：数据库列允许 NULL，Rust 用 Option 表达"可能没有值"，
/// 序列化为 JSON 时 None -> null。
/// `#[derive(FromRow)]`：sqlx 派生宏，自动按列名把查询行映射到字段。
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Region {
    /// 主键 ID（MySQL AUTO_INCREMENT）
    pub id: i64,
    /// 国家
    pub country: Option<String>,
    /// 省
    pub province: Option<String>,
    /// 市
    pub city: Option<String>,
    /// 区/县
    pub district: Option<String>,
}

/// 新增/更新地区的请求体（DTO: Data Transfer Object，数据传输对象）
/// 与实体分离：id 由数据库生成，客户端只提交业务字段
#[derive(Debug, Deserialize)]
pub struct RegionPayload {
    pub country: Option<String>,
    pub province: Option<String>,
    pub city: Option<String>,
    pub district: Option<String>,
}
