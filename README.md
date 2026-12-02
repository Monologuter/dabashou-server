# 搭把手（Dabashou）服务端

[搭把手](https://github.com/Monologuter/dabashou)的服务端程序，基于 [rustdesk-server](https://github.com/rustdesk/rustdesk-server) 1.1.16 开发。

## 状态

项目处于早期阶段。信令和中继部分目前与 rustdesk-server 1.1.16 相同，还没有自己的改动；账号服务只有工程骨架。

## 内容

| 目录 | 内容 |
|---|---|
| 仓库根目录 | 信令服务 `hbbs` 和中继服务 `hbbr` |
| [`account/`](account/) | 账号服务，一个独立的 Rust 工程 |

## 构建

```sh
git clone --recurse-submodules https://github.com/Monologuter/dabashou-server.git
cd dabashou-server
cargo build --release
```

产出 `target/release/hbbs`、`target/release/hbbr` 和命令行工具 `target/release/rustdesk-utils`。

工具版本、本地联调的步骤，以及分支和提交的规范，见客户端仓库里的文档：

- [开发环境搭建](https://github.com/Monologuter/dabashou/blob/main/docs/dabashou/开发环境搭建.md)
- [架构说明](https://github.com/Monologuter/dabashou/blob/main/docs/dabashou/架构说明.md)
- [Git 规范](https://github.com/Monologuter/dabashou/blob/main/docs/dabashou/Git规范.md)

## 与 rustdesk-server 的关系

本仓库是 rustdesk-server 的分支，信令与中继的能力来自它，在此致谢。它不是 RustDesk 的官方产品，与 RustDesk 的开发者没有关联。

## 许可证

[AGPL-3.0](LICENSE)，与 rustdesk-server 相同。
