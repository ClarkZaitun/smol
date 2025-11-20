//! # smol: 一个小巧高效的异步运行时
//! 
//! smol是一个轻量级、高性能的异步运行时，专注于简洁性和速度。
//! 该库的设计理念是组合多个更小的专用异步库，而不是重新实现所有功能，
//! 这样既保证了代码质量，又实现了高性能。
//! 
//! ## 核心特性
//! - **轻量级**：相比其他运行时，smol 更加轻量，启动更快
//! - **高性能**：针对常见场景进行了优化
//! - **模块化**：基于多个专注于单一功能的小型库构建
//! - **易用性**：提供简洁的API和全面的文档
//! 
//! ## 兼容性
//! 要在smol中使用基于tokio的库，可以使用[`async-compat`]适配器将futures和I/O类型
//! 转换为兼容的形式。
//! 
//! 如果需要开箱即用的异步main函数和多线程Executor设置，可以使用[`smol-macros`]库，
//! 它提供了无需proc-macro、编译快速、易于使用的解决方案。
//! 
//! # 示例
//! 
//! 连接到HTTP网站，发送GET请求，并将响应输出到标准输出：
//! 
//! ```
//! use smol::{io, net, prelude::*, Unblock};
//! 
//! fn main() -> io::Result<()> {
//!     // 使用block_on在同步环境中运行异步代码
//!     smol::block_on(async {
//!         // 异步建立TCP连接
//!         let mut stream = net::TcpStream::connect("example.com:80").await?;
//!         // 准备HTTP请求
//!         let req = b"GET / HTTP/1.1\r\nHost: example.com\r\nConnection: close\r\n\r\n";
//!         // 异步写入请求
//!         stream.write_all(req).await?;
//! 
//!         // 将标准输出包装成异步I/O对象
//!         let mut stdout = Unblock::new(std::io::stdout());
//!         // 异步将响应内容复制到标准输出
//!         io::copy(stream, &mut stdout).await?;
//!         Ok(())
//!     })
//! }
//! ```
//! 
//! 在[examples]目录中有更多示例代码。
//! 
//! [`async-compat`]: https://docs.rs/async-compat/latest/async_compat/
//! [`smol-macros`]: https://docs.rs/smol-macros/latest/smol_macros/
//! [examples]: https://github.com/smol-rs/smol/tree/master/examples

// 设置文档的图标和logo
#![doc(
    html_favicon_url = "https://raw.githubusercontent.com/smol-rs/smol/master/assets/images/logo_fullsize_transparent.png"
)]
#![doc(
    html_logo_url = "https://raw.githubusercontent.com/smol-rs/smol/master/assets/images/logo_fullsize_transparent.png"
)]
// 禁止使用不安全代码，确保整个库的安全性
#![forbid(unsafe_code)]
// 警告缺失文档、缺少Debug实现以及Rust 2018习惯用法
#![warn(missing_docs, missing_debug_implementations, rust_2018_idioms)]

// 在doctest配置下，运行README.md中的示例代码作为文档测试
#[cfg(doctest)]
doc_comment::doctest!("../README.md");

// 重新导出核心异步功能
#[doc(inline)]
pub use {
    // 任务执行相关的类型和函数
    async_executor::{Executor, LocalExecutor, Task},
    // 异步I/O操作的核心函数和类型
    async_io::{block_on, Async, Timer},
    // 用于处理阻塞操作的工具
    blocking::{unblock, Unblock},
    // 基础异步原语和扩展
    futures_lite::{future, io, pin, ready, stream},
};

// 重新导出常用的异步库，以简化导入路径
#[doc(inline)]
pub use {
    // 异步通道，用于任务间通信
    async_channel as channel,
    // 异步文件系统操作
    async_fs as fs,
    // 异步锁原语
    async_lock as lock,
    // 异步网络操作
    async_net as net,
};

// 非ESP-IDF平台上导出异步进程操作
#[cfg(not(target_os = "espidf"))]
#[doc(inline)]
pub use async_process as process;

// 公共的prelude模块，导出常用的异步特性
pub mod prelude;

// 内部的spawn模块，实现了全局执行器的任务生成
mod spawn;
// 公开spawn函数，用于在全局执行器上生成任务
pub use spawn::spawn;
