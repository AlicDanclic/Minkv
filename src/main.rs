//! 命令行界面入口。
//!
//! 本二进制文件通过调用 [`minkv::cli::run`] 启动 CLI，
//! 处理 `get`、`set`、`remove` 子命令，并将数据持久化到 `store.json`。

fn main() {
    minkv::cli::run();
}