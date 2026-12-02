use std::env;

// RustDesk 客户端在未单独配置时，默认到信令端口减 2（即 21114）找接口服务。
const DEFAULT_BIND: &str = "127.0.0.1:21114";
const DEFAULT_DATABASE_URL: &str = "sqlite://data/dabashou-account.sqlite3";

pub struct Config {
    pub bind: String,
    pub database_url: String,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            bind: env::var("DABASHOU_ACCOUNT_BIND").unwrap_or_else(|_| DEFAULT_BIND.to_owned()),
            // 不用 DATABASE_URL：仓库根目录的 .env 已经把它给了信令服务。
            database_url: env::var("DABASHOU_ACCOUNT_DATABASE_URL")
                .unwrap_or_else(|_| DEFAULT_DATABASE_URL.to_owned()),
        }
    }
}
