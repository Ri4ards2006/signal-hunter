# signal-hunter

[![Rust CI](https://github.com/Ri4ards2006/signal-hunter/actions/workflows/ci.yml/badge.svg)](https://github.com/Ri4ards2006/signal-hunter/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

RF resonance hunting game built on `RF-Vector-Sweeper` S11 RLC physics. Narrow down a hidden antenna resonance in `[400..920 MHz]` using a limited VNA sweep budget.

## Build, Run & Test

```bash
cargo test
cargo run --release
```
