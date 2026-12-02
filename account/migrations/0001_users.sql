-- 用户表初稿。邮箱和手机号至少有一个；手机号用 E.164 格式（如 +8613800000000）。
-- 时间一律存 Unix 秒。SQL 写法保持在 SQLite 与 PostgreSQL 都能执行的范围内。
CREATE TABLE users (
    id           TEXT    NOT NULL PRIMARY KEY,
    email        TEXT    UNIQUE,
    phone        TEXT    UNIQUE,
    display_name TEXT    NOT NULL,
    created_at   BIGINT  NOT NULL,
    updated_at   BIGINT  NOT NULL,
    CHECK (email IS NOT NULL OR phone IS NOT NULL)
);
