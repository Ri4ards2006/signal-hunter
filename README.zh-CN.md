[English](README.md) | 简体中文

# signal-hunter

[![Rust CI](https://github.com/Ri4ards2006/signal-hunter/actions/workflows/ci.yml/badge.svg)](https://github.com/Ri4ards2006/signal-hunter/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](Cargo.toml)

基于 `RF-Vector-Sweeper` 的 S11 RLC 谐振物理模型实现的轻量级 CLI 射频谐振搜索游戏，零第三方 Crate 依赖。你需要在 10 次 VNA 扫频预算内，在 `[400.0..920.0 MHz]` 频段中定位隐藏的天线谐振频率。

## 物理模型与机制

- **隐藏目标**：通过系统时钟种子（`HiddenTarget::from_seed`）在 `[410.0..900.0 MHz]` 范围内生成中心频率，默认品质因数 `Q = 32.0`、谐振深度 `depth = 0.94`。
- **S11 回波损耗模型**：`HiddenTarget::return_loss_db` 基于失谐 RLC 网络的反射系数幅值计算回波损耗 `-20 * log10(|S11|)`（单位 dB）。
- **VNA 扫频**：每次执行 `sweep <start_mhz> <stop_mhz>` 会在指定区间内均匀采样 25 个频点，并返回该区间内回波损耗（RL）峰值对应的频率与损耗值。
- **锁定判定**：使用 `lock <freq_mhz>` 提交最终估计值；当误差 `|guess - center_mhz| <= 2.0 MHz` 时判定锁定成功。

## 依赖环境

- Rust 工具链 `>= 1.80`（详见 [Cargo.toml](Cargo.toml) 中的 `rust-version = "1.80"`）
- 零外部依赖：无需访问 crates.io，安装好 `rustc` / `cargo` 后即可完全离线构建（国内环境如需安装工具链，可通过 `RUSTUP_DIST_SERVER` / `RUSTUP_UPDATE_ROOT` 配置镜像源）。

## 快速开始

```bash
# 运行单元测试
cargo test

# 运行 Clippy 静态检查
cargo clippy --all-targets -- -D warnings

# 编译并启动 Release 版本
cargo run --release
```

## 交互命令

| 命令 | 说明 |
| :--- | :--- |
| `sweep <start_mhz> <stop_mhz>` | 消耗 1 次扫频预算，在 `400 <= start < stop <= 920` 区间内采样并返回回波损耗峰值。 |
| `lock <freq_mhz>` | 提交最终谐振频率估计值（允许误差 `±2.0 MHz`），结束本局游戏。 |
| `quit` / `q` | 提前退出当前会话，并揭晓隐藏谐振频率。 |

> 提示：即便 10 次扫频预算全部用完，你仍可执行一次 `lock <freq_mhz>` 完成最终锁定。推荐采用二分/逐级缩窄扫频窗口的策略，通常 4–6 次扫频即可将误差收敛到 `1 MHz` 以内。

### 会话示例

```text
=== SIGNAL-HUNTER (RF VNA Resonance Game) ===
Find the hidden antenna resonance in [400.0 .. 920.0 MHz] within 10 sweeps!
Commands: `sweep <start_mhz> <stop_mhz>` | `lock <freq_mhz>` | `quit`

[budget=10] > sweep 400 920
  Peak in [400.0..920.0 MHz]: f=616.67 MHz  RL=14.23 dB
[budget=9] > sweep 580 650
  Peak in [580.0..650.0 MHz]: f=612.08 MHz  RL=25.41 dB
[budget=8] > lock 612.1
  LOCKED! Target was 612.40 MHz (err=0.30 MHz, remaining budget=8).
```

## 目录结构

- [src/main.rs](src/main.rs) — S11 RLC 物理模型（`HiddenTarget`）、交互式会话循环（`run_session`）及单元测试。
- [Cargo.toml](Cargo.toml) — 包元数据及体积优化的 Release 配置（`opt-level = "z"`、`lto = true`、`strip = true`）。
- [CLAIMS.md](CLAIMS.md) — 加固验证记录。
