// ============================================================
// 01_rtic_blinky - RTIC 框架的 LED 闪烁例程
// RTIC = Real-Time Interrupt-driven Concurrency（实时中断驱动并发）
// 与 blinky 的区别：用 RTIC 的任务调度替代裸机 loop {}
// ============================================================

#![deny(unsafe_code)]   // 禁止 unsafe 代码（RTIC 框架帮你处理了底层）
#![deny(warnings)]      // 警告当错误
#![no_main]
#![no_std]

use panic_rtt_target as _;           // panic 时通过 RTT 输出错误信息
use rtic::app;                        // RTIC 应用宏
use rtic_monotonics::systick::prelude::*;  // SysTick 定时器（用于延时调度）
use rtt_target::{rprintln, rtt_init_print};
use stm32f1xx_hal::gpio::{Output, PinState, PushPull, PC13};
use stm32f1xx_hal::prelude::*;

// 定义 SysTick 单调定时器，1000Hz = 1ms 精度
// Mono 是定时器实例名，1000 是频率
systick_monotonic!(Mono, 1000);

// #[app] = RTIC 应用入口
// device = 指定芯片的 PAC（外设访问层）
// peripherals = true 表示把所有外设传进来
// dispatchers = 定义软件中断用于任务调度（这里借用 SPI1 的中断向量）
#[app(device = stm32f1xx_hal::pac, peripherals = true, dispatchers = [SPI1])]
mod app {
    use super::*;

    // 共享资源（多个任务可以访问，RTIC 自动处理互斥）
    #[shared]
    struct Shared {}

    // 本地资源（绑定到特定任务，不需要互斥）
    #[local]
    struct Local {
        led: PC13<Output<PushPull>>,  // LED 引脚
        state: bool,                   // LED 当前状态
    }

    // #[init] = 系统初始化函数，上电后只运行一次
    // 类似 C 的 SystemInit() + main() 开头的初始化部分
    #[init]
    fn init(cx: init::Context) -> (Shared, Local) {
        // 配置时钟
        let mut flash = cx.device.FLASH.constrain();
        let rcc = cx.device.RCC.constrain();

        // 启动 SysTick 定时器，36MHz 时钟频率
        // 这是 RTIC 延时调度的基础
        Mono::start(cx.core.SYST, 36_000_000);

        rtt_init_print!();
        rprintln!("init");

        let _clocks = rcc
            .cfgr
            .use_hse(8.MHz())     // 使用 8MHz 外部晶振
            .sysclk(36.MHz())     // 系统时钟 36MHz
            .pclk1(36.MHz())      // APB1 总线 36MHz
            .freeze(&mut flash.acr);

        // 配置 PC13 LED，初始状态为低电平（点亮）
        let mut gpioc = cx.device.GPIOC.split();
        let led = gpioc
            .pc13
            .into_push_pull_output_with_state(&mut gpioc.crh, PinState::Low);

        // 调度 blink 任务立即执行
        // 类似 RTOS 中 xTaskCreate + vTaskStartScheduler
        blink::spawn().ok();

        // 返回共享资源和本地资源
        (Shared {}, Local { led, state: false })
    }

    // #[task] = 定义一个 RTIC 任务
    // local = 绑定本地资源到这个任务
    // async = 异步任务（可以 .await 延时，不阻塞其他任务）
    #[task(local = [led, state])]
    async fn blink(cx: blink::Context) {
        loop {
            rprintln!("blink");
            if *cx.local.state {
                cx.local.led.set_high();   // LED 熄灭
                *cx.local.state = false;
            } else {
                cx.local.led.set_low();    // LED 点亮
                *cx.local.state = true;
            }
            // 延时 1000ms，.await 表示不阻塞，RTIC 可以去执行其他任务
            Mono::delay(1000.millis()).await;
        }
    }
}
