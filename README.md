# TypinTool

中文 | English

## 中文说明

TypinTool 是一个仅用于学习、研究、演示和本地测试的 human-like typing tool。
它的唯一目标，是帮助开发者观察和测试“类人输入节奏”在本地桌面应用中的实现方式。

### 用途限制

- 仅用于学习和测试。
- 不用于生产自动化、绕过平台规则、冒充真人、批量操作或任何其他用途。
- 如果你的使用场景超出“学习与测试”，那就不属于本项目的设计目标。

### 免责声明

- 本项目按“现状”提供，不附带任何明示或暗示保证。
- 作者不对任何人、任何组织、任何使用场景、任何直接或间接后果负责。
- 使用、修改、分发、运行本项目所产生的一切风险、责任和后果，均由使用者自行承担。

### 项目简介

这是一个基于 `Vue + Vite + Tauri + Rust` 的桌面小工具，提供：

- 自定义输入文本
- 可调节输入速度
- 可调节错误率
- human-like rhythm 节奏模拟
- `Esc` 全局紧急停止
- `Stop Typing` 按钮中断当前输入

### 平台支持状态

- Windows：当前主要开发与验证平台。
- macOS：提供了安装说明和启动脚本，但作者目前未做实机验证。
- 在 macOS 上，输入模拟通常需要授予应用 `Accessibility` 权限，否则键盘事件可能无法生效。

### 快速开始

1. 先阅读 [requirement.txt](./requirement.txt)
2. 从 GitHub clone / pull 本仓库
3. 根据你的平台运行对应脚本

Windows：

```powershell
.\scripts\setup-windows.ps1
```

Windows 打包：

```powershell
.\scripts\setup-windows.ps1 -Mode build
```

macOS：

```bash
chmod +x ./scripts/setup-macos.sh
./scripts/setup-macos.sh
```

macOS 打包：

```bash
chmod +x ./scripts/setup-macos.sh
./scripts/setup-macos.sh build
```

### requirement 安装提示

Windows 常见安装项：

- Git：安装 Git for Windows
- Node.js / npm：安装 Node.js 18+
- Rust / Cargo：运行 `winget install Rustlang.Rustup` 或从 `rustup.rs` 安装
- Visual Studio Build Tools：安装带 C++ workload 的 Build Tools
- WebView2 Runtime：如系统缺失则先安装

macOS 常见安装项：

- Xcode Command Line Tools：运行 `xcode-select --install`
- Homebrew：建议先安装
- Git：通常系统自带，也可通过 Homebrew 安装
- Node.js / npm：建议 `brew install node`
- Rust / Cargo：运行 `curl --proto '=https' --tlsv1.2 https://sh.rustup.rs -sSf | sh`
- 如果输入无效，请到 `System Settings -> Privacy & Security -> Accessibility` 中授予应用权限

### 手动开发命令

```powershell
npm install
npm run tauri:dev
```

打包：

```powershell
npm run tauri:build
```

---

## English

TypinTool is a human-like typing tool intended only for learning, research, demos, and local testing.
Its sole purpose is to help developers study and test how human-like typing cadence can be implemented in a local desktop app.

### Intended Use Only

- For learning and testing only.
- Not for production automation, platform evasion, impersonation, bulk actions, or any other purpose.
- If your use case goes beyond learning and testing, it is outside the scope of this project.

### Disclaimer

- This project is provided "as is", without warranties of any kind, express or implied.
- The author is not responsible or liable for any person, organization, usage scenario, or any direct or indirect consequence.
- Anyone who uses, modifies, distributes, or runs this project does so entirely at their own risk.

### Overview

This is a small desktop tool built with `Vue + Vite + Tauri + Rust`. It includes:

- Custom input text
- Adjustable typing speed
- Adjustable error rate
- Human-like rhythm simulation
- Global emergency stop via `Esc`
- `Stop Typing` button to cancel the current run

### Platform Support Status

- Windows: the primary development and verified platform right now.
- macOS: installation notes and a setup script are provided, but the author does not currently have a Mac workstation and has not verified the app on real hardware.
- On macOS, input simulation usually requires granting `Accessibility` permission, otherwise keyboard events may not work.

### Quick Start

1. Read [requirement.txt](./requirement.txt)
2. Clone or pull this repository from GitHub
3. Run the setup script for your platform

Windows:

```powershell
.\scripts\setup-windows.ps1
```

Windows build:

```powershell
.\scripts\setup-windows.ps1 -Mode build
```

macOS:

```bash
chmod +x ./scripts/setup-macos.sh
./scripts/setup-macos.sh
```

macOS build:

```bash
chmod +x ./scripts/setup-macos.sh
./scripts/setup-macos.sh build
```

### Requirement Installation Notes

Common Windows prerequisites:

- Git: install Git for Windows
- Node.js / npm: install Node.js 18+
- Rust / Cargo: run `winget install Rustlang.Rustup` or install from `rustup.rs`
- Visual Studio Build Tools: install Build Tools with the C++ workload
- WebView2 Runtime: install it first if your system does not already include it

Common macOS prerequisites:

- Xcode Command Line Tools: run `xcode-select --install`
- Homebrew: recommended
- Git: usually preinstalled, or install via Homebrew
- Node.js / npm: recommended `brew install node`
- Rust / Cargo: run `curl --proto '=https' --tlsv1.2 https://sh.rustup.rs -sSf | sh`
- If typing does not work, grant the app access in `System Settings -> Privacy & Security -> Accessibility`

### Manual Development Commands

```powershell
npm install
npm run tauri:dev
```

To build:

```powershell
npm run tauri:build
```
