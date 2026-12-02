# 账号服务

搭把手（Dabashou）的账号服务。目前只有工程骨架：能启动、能连数据库并执行迁移、有一个健康检查接口。注册、登录、验证码、令牌签发都还没有实现。

它是一个独立的 Rust 工程，不属于仓库根目录的 Cargo 工作区，有自己的 `Cargo.lock` 和工具链版本。命令都在本目录下执行。

## 技术

- Rust（工具链版本见 `rust-toolchain.toml`）
- axum：HTTP 服务
- sqlx：数据库访问与迁移，目前只接了 SQLite

上线计划使用 PostgreSQL，接入时间待定。迁移文件里的 SQL 保持在两种数据库都能执行的范围内。

## 目录

```
migrations/          数据库迁移，按文件名顺序执行
src/main.rs          启动：读配置、连数据库、挂路由、监听
src/config.rs        环境变量配置
src/db.rs            连接池与迁移
src/routes/          HTTP 路由，每组接口一个文件
```

## 运行

```sh
cargo run
curl http://127.0.0.1:21114/healthz
```

启动时会自动创建数据库文件并执行迁移。

## 配置

| 环境变量 | 默认值 | 说明 |
|---|---|---|
| `DABASHOU_ACCOUNT_BIND` | `127.0.0.1:21114` | 监听地址。21114 是客户端默认查找接口服务的端口（信令端口减 2） |
| `DABASHOU_ACCOUNT_DATABASE_URL` | `sqlite://data/dabashou-account.sqlite3` | 数据库地址 |

## 测试

```sh
cargo test
```

## 待实现

第一个阶段需要：

- 客户端已有的接口：`/api/login-options`、`/api/login`、`/api/logout`、`/api/currentUser`、`/api/heartbeat`、`/api/sysinfo`
- 自有接口：注册、发送邮箱验证码、发送短信验证码
- 令牌用 Ed25519 签名，信令服务端用公钥离线验签
