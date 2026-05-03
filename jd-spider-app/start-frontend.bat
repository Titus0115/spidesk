@echo off
echo ========================================
echo   启动京东爬虫前端应用
echo ========================================
echo.

cd /d "%~dp0frontend"

echo 检查 Node.js 环境...
node --version >nul 2>&1
if errorlevel 1 (
    echo [错误] 未找到 Node.js 环境，请先安装 Node.js 22.12+
    echo 下载地址: https://nodejs.org/
    pause
    exit /b 1
)

echo.
echo 安装依赖 (首次运行需要)...
if not exist "node_modules" (
    call npm install
)

echo.
echo 启动 EziApp 开发模式...
echo.

call npm run dev

if errorlevel 1 (
    echo.
    echo [错误] 启动失败，请检查错误信息
    pause
)
