//! 通用类型：统一响应包装 + 分页
//!
//! 前后端约定的响应协议：
//!   成功: { "code": 0, "message": "ok", "data": ... }
//!   失败: { "code": HTTP状态码, "message": "错误信息" }  （由 error.rs 统一生成）
//! 前端 axios 拦截器只需判断 code === 0 即可统一处理成功/失败。

use axum::Json;
use serde::{Deserialize, Serialize};

/// 统一响应包装（API Response Envelope 模式）
/// `#[derive(Serialize)]`：serde 派生宏，让结构体能序列化为 JSON
#[derive(Debug, Serialize)]
pub struct ApiResp<T: Serialize> {
    /// 业务码：0 表示成功
    pub code: u16,
    pub message: String,
    pub data: T,
}

impl<T: Serialize> ApiResp<T> {
    /// 成功响应的快捷构造，直接返回 axum 可识别的 Json
    pub fn ok(data: T) -> Json<Self> {
        Json(Self {
            code: 0,
            message: "ok".to_string(),
            data,
        })
    }
}

/// 分页查询参数（从 URL query string 解析，如 ?page=1&page_size=10&keyword=北京）
/// serde(default)：字段缺失时使用默认值，保证前端的简写请求也能工作
#[derive(Debug, Deserialize)]
pub struct PageQuery {
    /// 页码，从 1 开始
    #[serde(default = "default_page")]
    pub page: i64,
    /// 每页条数
    #[serde(default = "default_page_size")]
    pub page_size: i64,
    /// 模糊搜索关键字（可选）
    pub keyword: Option<String>,
}

fn default_page() -> i64 {
    1
}
fn default_page_size() -> i64 {
    10
}

impl PageQuery {
    /// 计算 SQL LIMIT 的偏移量：OFFSET = (page - 1) * page_size
    /// 同时对非法入参做兜底（页码最小 1，每页 1~200 条防止恶意拉取）
    pub fn offset(&self) -> i64 {
        let page = self.page.max(1);
        let size = self.page_size.clamp(1, 200);
        (page - 1) * size
    }
    pub fn limit(&self) -> i64 {
        self.page_size.clamp(1, 200)
    }
}

/// 分页结果包装：list 为当前页数据，total 为符合条件的总条数
#[derive(Debug, Serialize)]
pub struct PageResult<T: Serialize> {
    pub list: Vec<T>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
}
