---
title: 应用 | EziApp 文档
url: https://eziapp.dev/api-reference/application.html
date: 2026-05-02 20:29:14
---

# 应用 ## 导入 只能在 [配置](https://eziapp.dev/api-reference/config.html) 中填写，不提供导入。
## 定义 ```
type EziApplication = {
    /**
     * 应用的名称
     * @default "EziApplication"
     * @platform Windows
     */
    name: string;
    /**
     * 应用的包名
     * @default "com.ezi.app"
     * @platform Windows
     */
    package: string;
    /**
     * 应用的版本号
     * @default "0.0.0"
     * @platform Windows
     */
    version?: string;
    /**
     * 应用的描述
     * @default "A Ezi Application"
     * @platform Windows
     */
    description?: string;
    /**
     * 应用的作者
     * @default "Ezi"
     * @platform Windows
     */
    author?: string;
    /**
     * 应用的图标
     * 仅支持png
     * @default "icon.png"
     * @platform Windows
     */
    icon?: string;
    /**
     * 应用是否为单实例
     * @default false
     * @platform Windows
     */
    singleInstance?: boolean;
    /**
     * 开发环境下的入口路径  
     * 留空从vite配置中获取
     * @default "http://localhost:5173/"
     * @platform Windows
     */
    devEntry?: string;
    /**
     * 生产环境下的入口路径  
     * 留空从vite配置中获取
     * @default "dist"
     * @platform Windows
     */
    buildEntry?: string;
};
```