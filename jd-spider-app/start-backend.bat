@echo off
echo ========================================
echo   启动京东爬虫后端服务
echo ========================================
echo.

cd /d "%~dp0backend"

echo 检查 Rust 环境...
cargo --version >nul 2>&1
if errorlevel 1 (
    echo [错误] 未找到 Rust 环境，请先安装 Rust
    echo 下载地址: https://www.rust-lang.org/tools/install
    pause
    exit /b 1
)

echo.
echo 编译并启动后端服务 (端口 3000)...
echo.

set RUST_LOG=info
cargo run --release

if errorlevel 1 (
    echo.
    echo [错误] 启动失败，请检查错误信息
    pause
)
