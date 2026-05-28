# STM32F103C8T6 (小蓝版) Rust 开发环境搭建记录

## 选型

| 项目 | 选择 | 备注 |
|------|------|------|
| 芯片 | STM32F103C8T6 | Cortex-M3, 64KB Flash, 20KB RAM |
| 调试器 | CMSIS-DAP (SWD) | 杜邦线连接 SWDIO/SWCLK/GND |
| 工具链 | Rust nightly | 嵌入式需要 nightly 特性 |
| 编译目标 | thumbv7m-none-eabi | Cortex-M3 专用 |
| HAL | stm32f1xx-hal 0.10 | features: rt, stm32f103, medium |
| 调试工具 | probe-rs 0.31 | 原生支持 CMSIS-DAP + SWD |
| 日志方案 | rtt-target 0.4 | 通过 RTT 输出日志，不占串口 |
| 调试协议 | DAP (probe-rs VSCode 扩展) | 打断点、看变量 |

## 从零搭建步骤

### 1. 安装 Rust

```bash
winget install Rustlang.Rustup
rustup default nightly
rustup target add thumbv7m-none-eabi
```

### 2. 安装 probe-rs

```bash
cargo install probe-rs-tools
probe-rs list          # 验证调试器被识别
```

### 3. 安装 VSCode 扩展

- `rust-analyzer` — 代码补全
- `probe-rs` — DAP 调试 + RTT 日志

### 4. 创建项目

```bash
cargo new blinky
```

### 5. Cargo.toml

```toml
[package]
name = "blinky"
version = "0.1.0"
edition = "2021"

[dependencies]
cortex-m = { version = "0.7", features = ["critical-section-single-core"] }
cortex-m-rt = "0.7"
stm32f1xx-hal = { version = "0.10", features = ["rt", "stm32f103", "medium"] }
rtt-target = "0.4"
panic-halt = "0.2"
```

### 6. .cargo/config.toml

```toml
[build]
target = "thumbv7m-none-eabi"

[target.thumbv7m-none-eabi]
runner = "probe-rs run --chip STM32F103C8"
rustflags = [
  "-C", "link-arg=-Tlink.x",
  "-C", "link-arg=--nmagic",
]
```

### 7. memory.x (STM32F103C8T6 内存布局)

```
MEMORY
{
    FLASH : ORIGIN = 0x08000000, LENGTH = 64K
    RAM   : ORIGIN = 0x20000000, LENGTH = 20K
}
```

### 8. build.rs (将 memory.x 复制到链接器搜索路径)

```rust
use std::env;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;

fn main() {
    let out = &PathBuf::from(env::var_os("OUT_DIR").unwrap());
    File::create(out.join("memory.x"))
        .unwrap()
        .write_all(include_bytes!("memory.x"))
        .unwrap();
    println!("cargo:rerun-if-changed=memory.x");
    println!("cargo:rustc-link-search={}", out.display());
}
```

### 9. src/main.rs (Blinky 示例)

```rust
#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _;
use rtt_target::{rprintln, rtt_init_print};
use stm32f1xx_hal::{pac, prelude::*};

#[entry]
fn main() -> ! {
    rtt_init_print!();

    let dp = pac::Peripherals::take().unwrap();
    let mut gpioc = dp.GPIOC.split();
    let mut led = gpioc.pc13.into_push_pull_output(&mut gpioc.crh);

    rprintln!("Blinky started!");

    let mut flash = dp.FLASH.constrain();
    let rcc = dp.RCC.constrain();
    let clocks = rcc.cfgr.freeze(&mut flash.acr);
    let mut delay = dp.TIM1.delay_ms(&clocks);

    loop {
        led.set_low();
        rprintln!("LED ON");
        delay.delay_ms(500_u32);

        led.set_high();
        rprintln!("LED OFF");
        delay.delay_ms(500_u32);
    }
}
```

### 10. 编译与烧录

```bash
# 只编译，不烧录（检查代码是否有错误）
cargo build

# 编译优化版本（体积更小，适合最终发布）
cargo build --release

# 编译 + 烧录 + 运行（开发时最常用，一行搞定）
cargo run

# 格式化代码（自动调整缩进、空格、换行）
cargo fmt

# 静态检查（给出代码改进建议，类似 clang-tidy）
cargo clippy

# 清除编译产物，重新编译
cargo clean && cargo build
```

编译成功后终端会显示 RTT 日志输出：
```
Blinky started!
18:55:57.899: LED ON
18:55:58.381: LED OFF
...
```

按 `Ctrl+C` 停止运行。

## 踩坑记录

### 问题 1: linker 报错 `cannot find entry symbol _start`

**原因**: `cortex-m-rt` 需要 `-Tlink.x` 链接脚本，但默认不会自动传递给链接器。

**解决**: 在 `.cargo/config.toml` 的 rustflags 中添加 `"-C", "link-arg=-Tlink.x"`。

### 问题 2: `memory.x` 找不到

**原因**: `cortex-m-rt` 的 `link.x` 用 `INCLUDE memory.x`，但链接器搜索路径只包含 crate 自己的 OUT_DIR，不含项目根目录。

**解决**: 创建 `build.rs`，将 `memory.x` 复制到 OUT_DIR 并设置 `cargo:rustc-link-search`。

### 问题 3: `.defmt` section 与 `.vector_table` 地址冲突

**原因**: 在 `memory.x` 中手动添加 `.defmt` section 时，没有指定插入位置，导致与 `.vector_table` 重叠在 FLASH 起始地址。

**解决**: 不在 `memory.x` 中手动定义 `.defmt`，改用 `-C link-arg=-Tdefmt.x` 让 defmt 自己的链接脚本处理。

### 问题 4: `critical-section` 未定义符号

**原因**: `defmt-rtt` 依赖 `critical-section`，但 bare-metal 环境没有提供实现。

**解决**: 在 `cortex-m` 启用 `critical-section-single-core` feature（注意不是 `critical-section`）。

### 问题 5: defmt 0.3 日志无输出

**现象**: LED 闪烁正常，probe-rs RTT 连接成功，但 defmt 日志完全无输出。

**排查**:
- `arm-none-eabi-readelf -S` 确认 `.defmt` section 存在
- `arm-none-eabi-nm` 确认 `_SEGGER_RTT` 符号存在
- `probe-rs --log-file` 日志显示 RTT 连接成功，channel 名称为 "defmt"

**结论**: defmt 0.3.100 + defmt-rtt 0.4 与 probe-rs 0.31 存在兼容性问题。

**解决**: 改用 `rtt-target 0.4`，日志输出正常。

### 问题 6: CMSIS-DAP 传输错误

**现象**: 偶尔出现 `Only 1/2 transfers were executed` 警告。

**解决**: 降低 SWD 速度，runner 改为 `probe-rs run --chip STM32F103C8 --speed 1000`。

## 项目结构

```
blinky/
├── .cargo/config.toml    # 编译目标、runner、rustflags
├── .vscode/launch.json   # DAP 调试配置
├── Cargo.toml            # 依赖
├── build.rs              # 复制 memory.x 到 OUT_DIR
├── memory.x              # 芯片内存布局
└── src/main.rs           # 应用代码
```
