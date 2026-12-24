//! SQL 通用辅助：基于 JSON 的"部分字段更新"（PATCH 语义）
//!
//! 问题背景：
//!   原实现是"全字段覆盖式 UPDATE"——SQL 固定 SET 所有列，
//!   客户端没传的字段被反序列化为 None -> 绑定为 NULL，把原有数据抹掉。
//!
//! 修复思路：
//!   请求体解析为 serde_json::Map（键值对），只把「JSON 中实际出现的键」
//!   且「在白名单列中」的字段拼进 SET 子句。未出现的字段完全不写入 SQL，
//!   数据库保留原值；显式传 null 则表示用户有意清空该字段，写入 NULL。

use serde_json::{Map, Value};
use sqlx::mysql::MySqlArguments;
use sqlx::query::Query;
use sqlx::{MySql, MySqlPool};

use crate::error::AppResult;

/// 执行部分字段更新
///
/// # 参数
/// - `table`：表名（代码内常量，非用户输入，拼接安全）
/// - `id`：主键
/// - `allowed_columns`：允许更新的列名白名单（防止客户端注入任意列名，
///   例如传 `"id": 999` 或 `"DROP TABLE"` 之类的键会被过滤掉）
/// - `payload`：原始 JSON 对象，仅其中出现的键参与更新
///
/// # 注意
/// 列值类型不一时（字符串/数字/NULL），绑定阶段按 JSON 值类型自动转换。
pub async fn partial_update<'q>(
    pool: &MySqlPool,
    table: &str,
    id: i64,
    allowed_columns: &[&str],
    payload: &'q Map<String, Value>,
) -> AppResult<()> {
    // 1. 收集"出现在请求中且在白名单内"的列
    let mut sets = Vec::new();
    let mut values = Vec::new();
    for col in allowed_columns {
        if let Some(v) = payload.get(*col) {
            sets.push(format!("`{}` = ?", col));
            values.push(v);
        }
    }

    // 2. 没有任何可更新字段时直接返回（不执行 UPDATE，避免生成空 SET 非法 SQL）
    if sets.is_empty() {
        return Ok(());
    }

    // 3. 动态拼接 UPDATE 语句：列名来自白名单常量，值全部参数化绑定
    let sql = format!("UPDATE `{}` SET {} WHERE `id` = ?", table, sets.join(", "));
    let mut q: Query<'_, MySql, MySqlArguments> = sqlx::query(&sql);
    for v in values {
        q = bind_json_value(q, v);
    }
    q.bind(id).execute(pool).await?;

    Ok(())
}

/// 把 serde_json::Value 绑定为 SQL 参数
///
/// sqlx 的 bind 是强类型的，需要把 JSON 动态类型映射到 Rust 类型：
///   Null   -> Option<String>::None（驱动编码为 SQL NULL，适用于任何列类型）
///   Bool   -> bool（MySQL 存为 TINYINT(1)）
///   Number -> i64 / f64（自动判断整数或小数）
///   String -> &str
///   其他   -> JSON 文本（本项目表无复合列，兜底处理）
fn bind_json_value<'q>(
    q: Query<'q, MySql, MySqlArguments>,
    v: &'q Value,
) -> Query<'q, MySql, MySqlArguments> {
    match v {
        Value::Null => q.bind(Option::<String>::None),
        Value::Bool(b) => q.bind(*b),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                q.bind(i)
            } else if let Some(f) = n.as_f64() {
                q.bind(f)
            } else {
                q.bind(Option::<String>::None)
            }
        }
        Value::String(s) => q.bind(s.as_str()),
        other => q.bind(other.to_string()),
    }
}
