// ============================================================
// STM32F103C8T6 Blinky - Rust 入门示例
// 对 C 程序员的注释标注
// ============================================================

// #![no_std] = 不使用 Rust 标准库（嵌入式没有操作系统，类似 C 的 -nostdlib）
#![no_std]
// #![no_main] = 不用 Rust 默认的 main 入口（嵌入式入口由 #[entry] 指定）
#![no_main]

// use = 类似 C 的 #include，导入模块
use cortex_m_rt::entry; // Cortex-M 运行时，提供 #[entry] 入口宏
use panic_halt as _; // panic 时直接停机（类似 assert 失败后 while(1)）
use rtt_target::{rprintln, rtt_init_print}; // RTT 日志输出（类似 printf，但走调试器）
use stm32f1xx_hal::{pac, prelude::*}; // STM32F1 HAL 库（类似 STM32 HAL 的 C 库）

// #[entry] = 程序入口点（类似 C 的 main()）
// fn = function（函数定义关键字）
// -> ! = 返回类型是 "永不返回"（类似 C 的 void main() 但更严格，嵌入式死循环不返回）
#[entry]
fn main() -> ! {
    // 初始化 RTT 日志通道（必须在第一次 rprintln! 之前调用）
    rtt_init_print!();

    // pac::Peripherals::take() = 获取所有外设的独占访问权
    // 类似 C 中直接操作寄存器地址，但 Rust 保证同一时间只有一个地方能访问外设
    // .unwrap() = 如果获取失败就 panic（类似 assert(ptr != NULL)）
    let dp = pac::Peripherals::take().unwrap();

    // .split() = 将 GPIOC 端口拆分成独立的引脚对象
    // Rust 中每个引脚是独立的类型，编译器会检查你是否误用了引脚
    let mut gpioc = dp.GPIOC.split();

    // PC13 = 小蓝版板载 LED（低电平点亮）
    // .into_push_pull_output() = 配置为推挽输出（类似 C 的 GPIO_Mode_Out_PP）
    // &mut = 可变引用（Rust 的借用机制，确保同一时间只有一个地方在操作 crh 寄存器）
    let mut led = gpioc.pc13.into_push_pull_output(&mut gpioc.crh);

    // rprintln! = 通过 RTT 打印日志（类似 printf，但不需要串口，走调试器的 SWD 线）
    rprintln!("Blinky started!");

    // 配置时钟系统（类似 C 的 SystemInit()）
    let mut flash = dp.FLASH.constrain(); // 获取 Flash 控制器
    let rcc = dp.RCC.constrain(); // 获取时钟控制器
    let clocks = rcc.cfgr.freeze(&mut flash.acr); // 冻结时钟配置（使用默认 8MHz HSI）

    // 创建延时器（使用 TIM1 定时器，类似 C 的 HAL_Delay）
    let mut delay = dp.TIM1.delay_ms(&clocks);

    // loop = 无限循环（类似 C 的 while(1)）
    loop {
        // set_low() = 输出低电平（PC13 低电平点亮 LED）
        led.set_low();
        rprintln!("LED ON");
        // delay_ms(500_u32) = 延时 500 毫秒
        // 500_u32 = 数字字面量，u32 指定类型（类似 C 的 (uint32_t)500）
        delay.delay_ms(500_u32);

        // set_high() = 输出高电平（LED 熄灭）
        led.set_high();
        rprintln!("LED OFF");
        delay.delay_ms(500_u32);
    }
    // 注意：loop 不会退出，所以函数永远不会返回（符合 -> ! 的类型约束）
}
