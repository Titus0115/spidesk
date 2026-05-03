---
title: 配置 | EziApp 文档
url: https://eziapp.dev/api-reference/config.html
date: 2026-05-02 20:29:03
---

# 配置 ## 导入 TypeScript
```
import { defineConfig } from "@eziapp-org/bridge";
```
## 定义 * [EziApplication](https://eziapp.dev/api-reference/application.html)：Ezi 应用
  * [WindowOptions](https://eziapp.dev/api-reference/window.html)：Ezi 窗口选项
  * [TrayMenuItem](https://eziapp.dev/api-reference/tray.html)：Ezi 托盘项目
```
export type EziConfig = {
    application: EziApplication;
    window?: WindowOptions;
    tray?: TrayMenuItem[];
};
export declare function defineConfig(config: EziConfig): EziConfig;
```