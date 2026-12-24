# 题库管理系统（试卷 / 试题标签管理）

基于 MySQL `tiku` 库的全栈项目：

- **后端**：Rust + axum + sqlx（MySqlPool 连接池）+ tokio
- **前端**：`tk_web/` —— Vite + React 19 + TypeScript + Ant Design 5 + axios

## 数据库表

| 表 | 说明 |
|---|---|
| `tk_region` | 地区（国家/省/市/区县） |
| `tk_questions` | 试题标签（五层模块：模块/知识点/考法） |
| `tk_paper` | 试卷（学段/年级/学年/学期/科目） |
| `paper_question_relationship` | 试卷-试题 多对多关联 |
| `paper_region_relationship` | 试卷-地区 多对多关联 |

导入 SQL：`mysql -uroot -p tiku < sqls/tiku.sql`（需先 `CREATE DATABASE tiku`）

## 后端目录结构

```
src/
  main.rs                  # 入口：日志、连接池、路由、CORS、启动服务
  config.rs                # 配置：环境变量 DATABASE_URL / PORT
  db.rs                    # MySQL 连接池创建
  error.rs                 # 统一错误类型 AppError（IntoResponse）
  routes.rs                # REST 路由注册
  models/                  # 实体 + DTO（FromRow / Serialize / Deserialize）
    common.rs              #   ApiResp 统一响应、PageQuery/PageResult 分页
    region.rs paper.rs question.rs
    paper_question_rel.rs paper_region_rel.rs
  handlers/                # 每张表一个 handler：list/detail/create/update/delete
    region.rs question.rs paper.rs
    paper_question_rel.rs paper_region_rel.rs
```

## 启动

```powershell
# 1. 修改 .env 中的数据库账号密码
# 2. 启动后端（端口 3000）
cargo run

# 3. 启动前端（端口 5173，/api 代理到 3000）
cd tk_web
npm install
npm run dev
```

浏览器访问 http://localhost:5173

## API 一览

| 方法 | 路径 | 说明 |
|---|---|---|
| GET | `/api/regions?page=1&page_size=10&keyword=xx` | 地区分页列表 |
| GET | `/api/regions/all` | 地区全量（下拉用） |
| GET/PUT/DELETE | `/api/regions/{id}` | 详情/更新/删除 |
| POST | `/api/regions` | 新增 |
| ... | `/api/questions`、`/api/papers` 同构 | |
| GET | `/api/papers/{id}` | 试卷聚合详情（含试题、地区） |
| GET/POST | `/api/paper-questions` | 关联列表（可按 paper_id/question_id 过滤）/ 新增 |
| PUT/DELETE | `/api/paper-questions/{id}` | 更新/删除 |
| GET/POST | `/api/paper-regions` | 试卷-地区关联，同上 |
| PUT/DELETE | `/api/paper-regions/{id}` | 更新/删除 |

响应统一为 `{ "code": 0, "message": "ok", "data": ... }`，失败时 `code` 为 HTTP 状态码。
