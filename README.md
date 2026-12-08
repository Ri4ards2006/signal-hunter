English | [简体中文](README.zh-CN.md)

# signal-hunter

[![Rust CI](https://github.com/Ri4ards2006/signal-hunter/actions/workflows/ci.yml/badge.svg)](https://github.com/Ri4ards2006/signal-hunter/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](Cargo.toml)

A lightweight CLI RF resonance hunting game built on `RF-Vector-Sweeper` S11 RLC physics with zero external crate dependencies. Narrow down a hidden antenna resonance inside `[400.0..920.0 MHz]` using a 10-sweep VNA budget.

## How It Works

- **Hidden Target**: Seeded from the system clock (`HiddenTarget::from_seed`), placing the antenna center frequency in `[410.0..900.0 MHz]` with default `Q = 32.0` and notch `depth = 0.94`.
- **S11 Return-Loss Model**: `HiddenTarget::return_loss_db` computes the detuned RLC reflection magnitude and returns `-20 * log10(|S11|)` in dB.
- **VNA Sweep**: Each `sweep <start_mhz> <stop_mhz>` samples 25 linearly spaced points across `[start, stop]` within `[400.0..920.0 MHz]` and reports the peak frequency and Return Loss (dB).
- **Lock Condition**: Submit your estimate with `lock <freq_mhz>`. A lock succeeds when `|guess - center_mhz| <= 2.0 MHz`.

## Requirements

- Rust toolchain `>= 1.80` (`edition = "2021"`, `rust-version = "1.80"` in [Cargo.toml](Cargo.toml))
- Zero third-party crate dependencies (fully offline-buildable)

## Build, Run & Test

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo run --release
```

## Interactive Commands

| Command | Description |
| :--- | :--- |
| `sweep <start_mhz> <stop_mhz>` | Consume 1 sweep to find the peak Return Loss within `400 <= start < stop <= 920`. |
| `lock <freq_mhz>` | Submit your final resonance frequency estimate (tolerance `±2.0 MHz`). |
| `quit` / `q` | Exit the session and reveal the hidden resonance frequency. |

### Example Session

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

## Project Layout

- [src/main.rs](src/main.rs) — S11 RLC physics model (`HiddenTarget`), interactive CLI session (`run_session`), and unit tests.
- [Cargo.toml](Cargo.toml) — Package manifest and size-optimized release profile (`opt-level = "z"`, `lto = true`, `strip = true`).
- [CLAIMS.md](CLAIMS.md) — Hardening verification ledger.
