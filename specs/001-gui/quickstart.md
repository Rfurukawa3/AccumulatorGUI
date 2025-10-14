# Quickstart Guide: 数値加算器GUIアプリケーション

**Feature**: 001-gui
**Date**: 2025-10-14
**Purpose**: Quick setup and build instructions for developers

## Prerequisites

### Required Tools

1. **Rust Toolchain** (stable channel, version 1.75 or later recommended)
   - Install via rustup: https://rustup.rs/
   - Verify installation:
     ```bash
     rustc --version
     cargo --version
     ```

2. **Platform-Specific Dependencies**

   **Windows** (Primary Target):
   - Visual Studio Build Tools or Visual Studio with C++ support
   - Typically pre-installed on development machines
   - Download: https://visualstudio.microsoft.com/downloads/

   **Linux** (Optional):
   ```bash
   # Ubuntu/Debian
   sudo apt-get update
   sudo apt-get install libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
                        libspeechd-dev libxkbcommon-dev libssl-dev

   # Fedora/RHEL
   sudo dnf install libxcb-devel libxkbcommon-devel openssl-devel
   ```

   **macOS** (Optional):
   - Xcode Command Line Tools:
     ```bash
     xcode-select --install
     ```

## Quick Start (5 Minutes)

### 1. Clone/Navigate to Repository

```bash
cd C:\Users\furukawa\repos\AccumulatorGUI
```

### 2. Initialize Project (If Not Done)

If `Cargo.toml` doesn't exist yet:

```bash
cargo init --name accumulator_gui
```

### 3. Add Dependencies

Edit `Cargo.toml`:

```toml
[package]
name = "accumulator_gui"
version = "0.1.0"
edition = "2021"

[dependencies]
egui = "0.27"
eframe = { version = "0.27", default-features = true, features = ["default_fonts"] }
chrono = "0.4"
```

### 4. Build and Run

```bash
# Build and run in debug mode (fast compilation, slower runtime)
cargo run

# Build and run in release mode (slower compilation, fast runtime)
cargo run --release
```

**Expected Output:**
- A window opens with the title "数値加算器"
- The window contains input field, buttons, and log display area
- Application is ready to use

## Development Workflow

### Running Tests

```bash
# Run all tests (unit + integration)
cargo test

# Run tests with output visible
cargo test -- --nocapture

# Run specific test
cargo test test_add_entry

# Run tests in release mode (faster for heavy tests)
cargo test --release
```

### Code Quality Checks

```bash
# Run clippy (linter)
cargo clippy

# Fix clippy warnings automatically (if possible)
cargo clippy --fix

# Format code
cargo fmt

# Check formatting without modifying files
cargo fmt -- --check
```

### Building for Distribution

```bash
# Windows
cargo build --release
# Output: target\release\accumulator_gui.exe

# Linux
cargo build --release
# Output: target/release/accumulator_gui

# macOS
cargo build --release
# Output: target/release/accumulator_gui
```

**Optimized Build (Smaller Binary):**

Add to `Cargo.toml`:

```toml
[profile.release]
opt-level = "z"      # Optimize for size
lto = true           # Enable Link Time Optimization
codegen-units = 1    # Better optimization
strip = true         # Strip symbols
```

Then build:
```bash
cargo build --release
```

## Project Structure

```
AccumulatorGUI/
├── src/
│   ├── main.rs              # Entry point
│   ├── app.rs               # Main app struct and UI rendering
│   ├── domain/              # Business logic (pure Rust, no UI)
│   │   ├── mod.rs
│   │   ├── accumulator.rs   # Core accumulator operations
│   │   ├── entry.rs         # AdditionEntry type
│   │   └── error.rs         # ValidationError type
│   └── state/               # Application state management
│       ├── mod.rs
│       └── app_state.rs     # AppState struct
├── tests/
│   ├── integration/
│   │   └── accumulator_tests.rs
│   └── common/
│       └── mod.rs
├── Cargo.toml               # Dependencies and metadata
├── Cargo.lock               # Locked dependency versions
└── README.md                # Project documentation
```

## Common Tasks

### Task: Create New Module

```bash
# Create domain module files
mkdir -p src/domain
touch src/domain/mod.rs
touch src/domain/accumulator.rs
touch src/domain/entry.rs
touch src/domain/error.rs
```

### Task: Add Integration Test

```bash
# Create test directory structure
mkdir -p tests/integration
touch tests/integration/accumulator_tests.rs
```

### Task: Run Application with Logging

```bash
# Add env_logger dependency (optional)
cargo add env_logger

# Run with debug logging
RUST_LOG=debug cargo run
```

### Task: Check Binary Size

```bash
# Build release binary
cargo build --release

# Check size (Windows PowerShell)
(Get-Item target\release\accumulator_gui.exe).Length / 1MB

# Check size (Linux/macOS)
ls -lh target/release/accumulator_gui
```

### Task: Clean Build Artifacts

```bash
# Remove all build artifacts
cargo clean

# Remove target directory completely
rm -rf target  # Linux/macOS
Remove-Item -Recurse -Force target  # Windows PowerShell
```

## Troubleshooting

### Issue: "error: linker `link.exe` not found"

**Windows Only**

**Solution:** Install Visual Studio Build Tools
1. Download from: https://visualstudio.microsoft.com/downloads/
2. Select "Desktop development with C++"
3. Restart terminal after installation

---

### Issue: "failed to compile egui"

**Solution:** Update Rust toolchain
```bash
rustup update stable
```

---

### Issue: Application window is blank or not rendering

**Solution:** Update graphics drivers or try different backend

Add to `Cargo.toml`:
```toml
[dependencies]
eframe = { version = "0.27", features = ["glow"] }  # OpenGL backend
```

---

### Issue: Tests are slow

**Solution:** Run tests in parallel and in release mode
```bash
cargo test --release -- --test-threads=4
```

---

### Issue: "cannot find type `DateTime` in module `chrono`"

**Solution:** Import chrono types properly
```rust
use chrono::{DateTime, Local};
```

---

## Performance Optimization Tips

### 1. Use Release Mode for Production

Always distribute release builds:
```bash
cargo build --release
```

**Why:** Release mode is 10-100x faster than debug mode.

### 2. Profile Before Optimizing

```bash
# Windows (requires Windows Performance Analyzer)
cargo build --release
# Profile with WPA

# Linux (requires perf)
cargo build --release
perf record -F 99 -g ./target/release/accumulator_gui
perf report
```

### 3. Reduce Binary Size

See "Optimized Build" section above. Typical savings:
- Default: ~15-20 MB
- Optimized: ~5-8 MB

### 4. Monitor Memory Usage

**Windows Task Manager:**
- Run application
- Open Task Manager (Ctrl+Shift+Esc)
- Find "accumulator_gui.exe"
- Monitor memory usage

**Expected:** <50 MB for typical usage (<1000 log entries)

---

## IDE Setup

### Visual Studio Code

**Recommended Extensions:**
- `rust-analyzer` (Rust language support)
- `crates` (Dependency management)
- `CodeLLDB` (Debugging)

**Settings (`settings.json`):**
```json
{
  "rust-analyzer.cargo.allFeatures": true,
  "rust-analyzer.checkOnSave.command": "clippy",
  "editor.formatOnSave": true
}
```

### IntelliJ IDEA / CLion

**Plugin:** Rust (official JetBrains plugin)

**Configuration:**
1. Open project directory
2. CLion will auto-detect Cargo project
3. Set toolchain: Settings → Languages & Frameworks → Rust
4. Enable clippy: Settings → Rust → External Linters

---

## CI/CD Integration (Future)

### GitHub Actions Example

```yaml
name: CI

on: [push, pull_request]

jobs:
  test:
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v3
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
      - run: cargo test --all
      - run: cargo clippy -- -D warnings
      - run: cargo fmt -- --check
```

---

## Next Steps

1. ✅ Set up development environment (this guide)
2. 📖 Read [plan.md](plan.md) for architecture overview
3. 📊 Review [data-model.md](data-model.md) for entity definitions
4. 🔨 Run `/speckit.tasks` to generate implementation tasks
5. 💻 Start coding following the tasks in `tasks.md`

---

## Useful Resources

- **Rust Book**: https://doc.rust-lang.org/book/
- **egui Documentation**: https://docs.rs/egui/
- **eframe Examples**: https://github.com/emilk/egui/tree/master/examples
- **chrono Documentation**: https://docs.rs/chrono/
- **Rust API Guidelines**: https://rust-lang.github.io/api-guidelines/

---

## Support

For questions or issues:
1. Check [data-model.md](data-model.md) for entity definitions
2. Check [contracts/accumulator.md](contracts/accumulator.md) for API contracts
3. Review [research.md](research.md) for technical decisions
4. Consult egui documentation and examples

---

**Last Updated:** 2025-10-14
**Version:** 1.0
