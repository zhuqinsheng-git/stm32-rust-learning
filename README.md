# stm32-rust-learning

STM32F103C8T6 (小蓝版) 嵌入式 Rust 学习例程。

## 环境

- Rust nightly + thumbv7m-none-eabi
- probe-rs (CMSIS-DAP / SWD)
- stm32f1xx-hal

## 例程

| 目录 | 框架 | 说明 |
|------|------|------|
| `STM32F103C8T6/blinky/` | 裸机 | LED 闪烁 + RTT 日志 |
| `STM32F103C8T6/01_rtic_blinky/` | RTIC | 中断驱动异步任务调度 |
| `STM32F103C8T6/02_embassy_blinky/` | Embassy | async/await 异步框架 |

## 运行

```bash
cd STM32F103C8T6/blinky
cargo run
```
