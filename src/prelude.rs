//! # smol prelude（预导入模块）
//! 
//! 该模块导出了smol库中最常用的异步特性，使得用户可以通过简单的`use smol::prelude::*`语句
//! 快速访问所有核心异步功能，无需单独导入每个特性。
//! 
//! 包含的核心特性包括：
//! - [`Future`]：异步计算的基础抽象
//! - [`Stream`]：异步数据流的抽象
//! - [`AsyncRead`]：异步读取能力的抽象
//! - [`AsyncWrite`]：异步写入能力的抽象
//! - [`AsyncBufRead`]：异步缓冲读取能力的抽象
//! - [`AsyncSeek`]：异步定位能力的抽象
//! - 以及所有这些特性对应的扩展方法（通过`*Ext`特性提供）
//! 
//! # 为什么需要prelude？
//! 在异步编程中，这些特性的使用频率极高。prelude模块遵循Rust的惯例，
//! 提供一种方便的方式来导入这些常用的API，同时避免命名冲突。
//! 
//! # 示例
//! 
//! ```
//! // 导入所有常用的异步特性和扩展方法
//! use smol::prelude::*;
//! 
//! // 现在可以使用所有异步扩展方法，例如:
//! // future.await?
//! // stream.for_each(...).await
//! // reader.read_to_end(...).await
//! ```

// 注意：我们定义自己的prelude模块，而不是直接从futures-lite重新导出，
// 这是为了解决rustdoc的一个问题：https://github.com/smol-rs/smol/issues/354

// 导出异步计算核心特性及扩展方法
#[doc(no_inline)]
pub use crate::{
    // Future是异步编程的基础，代表一个可能尚未完成的计算
    future::{Future, FutureExt as _},
    // Stream代表一系列异步生成的值
    stream::{Stream, StreamExt as _},
};

// 导出异步I/O相关特性及扩展方法
#[doc(no_inline)]
pub use crate::{
    // AsyncBufRead提供带缓冲的异步读取功能
    io::{AsyncBufRead, AsyncBufReadExt as _},
    // AsyncRead是异步读取能力的基础抽象
    io::{AsyncRead, AsyncReadExt as _},
    // AsyncSeek提供在I/O对象中定位的能力
    io::{AsyncSeek, AsyncSeekExt as _},
    // AsyncWrite是异步写入能力的基础抽象
    io::{AsyncWrite, AsyncWriteExt as _},
};
