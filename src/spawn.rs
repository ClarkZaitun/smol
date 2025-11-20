// 导入标准库中的Future trait，它是异步编程的基础
use std::future::Future;
// 导入panic捕获机制，用于安全地处理任务中的panic
use std::panic::catch_unwind;
// 导入OnceLock，用于实现线程安全的全局执行器懒加载
use std::sync::OnceLock;
// 导入线程操作相关功能
use std::thread;

// 导入async_executor库中的核心类型
use async_executor::{Executor, Task};
// 导入async_io库中的block_on函数，用于阻塞等待异步任务完成
use async_io::block_on;
// 导入futures_lite库中的future模块
use futures_lite::future;

/// 在全局执行器上生成一个异步任务（默认为单线程）。
///
/// smol提供了一个全局执行器，它会在首次使用时被懒加载初始化。这个全局执行器主要
/// 用于单元测试和小型程序，对于生产环境，更推荐创建自定义的[`Executor`]实例以获得
/// 更好的控制。
///
/// 默认情况下，全局执行器由单个后台线程运行，但你可以通过设置`SMOL_THREADS`环境变量
/// 来配置线程池的线程数量。
///
/// 值得注意的是，由于执行器会一直存在直到程序退出，所以当程序结束时，任务的`drop`方法
/// 可能不会被调用。
///
/// # 实现原理
/// 1. 使用`OnceLock`确保全局执行器只被初始化一次
/// 2. 通过环境变量动态配置线程池大小
/// 3. 为每个工作线程设置异常捕获，确保单个任务的panic不会导致整个执行器崩溃
/// 4. 在主线程上运行进程驱动，避免额外的线程开销
///
/// # 示例
///
/// ```
/// // 生成一个异步任务，计算1+2
/// let task = smol::spawn(async {
///     1 + 2
/// });
///
/// // 阻塞等待任务完成并获取结果
/// smol::block_on(async {
///     assert_eq!(task.await, 3);
/// });
/// ```
pub fn spawn<T: Send + 'static>(future: impl Future<Output = T> + Send + 'static) -> Task<T> {
    // 定义全局执行器的静态实例，使用OnceLock确保线程安全的懒初始化
    static GLOBAL: OnceLock<Executor<'_>> = OnceLock::new();

    /// 获取全局执行器的内部函数
    fn global() -> &'static Executor<'static> {
        // 如果执行器尚未初始化，则创建它
        GLOBAL.get_or_init(|| {
            // 确定要创建的工作线程数量
            let num_threads = {
                // 尝试从环境变量SMOL_THREADS解析线程数，如果失败则默认为1
                std::env::var("SMOL_THREADS")
                    .ok()
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(1)
            };

            // 生成指定数量的工作线程
            for n in 1..=num_threads {
                thread::Builder::new()
                    // 为每个线程设置有意义的名称，便于调试
                    .name(format!("smol-{}", n))
                    .spawn(|| loop {
                        // 使用catch_unwind捕获可能发生的panic，确保即使任务崩溃也不会影响整个线程
                        catch_unwind(|| {
                            // 阻塞运行全局执行器，等待任务执行
                            // 使用future::pending创建一个永远不会完成的future，使线程持续运行
                            block_on(global().run(future::pending::<()>()))
                        }).ok(); // 忽略panic的返回值
                    })
                    .expect("cannot spawn executor thread");
            }

            // 创建新的执行器实例
            let ex = Executor::new();
            
            // 在非ESP-IDF平台上，启动异步进程驱动
            // 这允许在smol运行时中使用异步进程操作
            #[cfg(not(target_os = "espidf"))]
            ex.spawn(async_process::driver()).detach();
            
            // 返回初始化好的执行器
            ex
        })
    }

    // 在全局执行器上生成用户提供的future，并返回对应的Task对象
    global().spawn(future)
}
