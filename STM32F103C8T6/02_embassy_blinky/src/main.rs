// ============================================================
// 02_embassy_blinky - Embassy 框架的 LED 闪烁例程
// Embassy = 异步嵌入式框架，用 async/await 替代传统 RTOS
// 与 RTIC 的区别：更底层的异步运行时，不需要中断优先级调度
// ============================================================

#![no_std]
#![no_main]

use embassy_executor::Spawner;       // Embassy 任务调度器
use embassy_stm32::gpio::{Level, Output, Speed};  // GPIO 输出
use embassy_time::Timer;             // 异步延时器
use panic_halt as _;                 // panic 时停机
use rtt_target::{rprintln, rtt_init_print};  // RTT 日志

// #[embassy_executor::main] = Embassy 程序入口
// async fn = 异步函数（Embassy 的 main 本身就是异步的）
// Spawner = 任务生成器，用于启动其他异步任务
#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    rtt_init_print!();

    // 初始化 Embassy 外设（自动配置时钟、Flash 等）
    // Default::default() = 使用默认配置
    // 比裸机的手动配置简单很多，Embassy 帮你处理了时钟树
    let p = embassy_stm32::init(Default::default());

    rprintln!("Hello from Embassy!");

    // 配置 PC13 为推挽输出，初始高电平（LED 熄灭）
    // Level::High = 初始电平，Speed::Low = 输出速度
    let mut led = Output::new(p.PC13, Level::High, Speed::Low);

    // 异步主循环
    // 与裸机 loop{} 的区别：Timer::after_millis().await 不会阻塞 CPU
    // Embassy 的执行器可以在等待期间去做其他任务
    loop {
        rprintln!("high");
        led.set_high();
        Timer::after_millis(500).await;  // 异步等待 500ms

        rprintln!("low");
        led.set_low();
        Timer::after_millis(500).await;  // 异步等待 500ms
    }
}
