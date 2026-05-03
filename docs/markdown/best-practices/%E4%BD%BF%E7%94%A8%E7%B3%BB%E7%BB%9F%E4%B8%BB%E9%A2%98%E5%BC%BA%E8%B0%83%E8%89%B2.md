---
title: 使用系统主题强调色 | EziApp 文档
url: https://eziapp.dev/best-practices/%E4%BD%BF%E7%94%A8%E7%B3%BB%E7%BB%9F%E4%B8%BB%E9%A2%98%E5%BC%BA%E8%B0%83%E8%89%B2.html
date: 2026-05-02 20:29:09
---

# 使用系统主题强调色 ## 使用 强调色变量作为 css 变量 `--ezi-accent-color` 提供给前端使用。
css
css
```
/* 使用系统强调色作为按钮背景色 */
.btn {
    background: var(--ezi-accent-color);
}
```
## 配置 在 [窗口选项](https://eziapp.dev/api-reference/window.html) 中有个参数 `accentColor` 可以控制 `--ezi-accent-color` 的值。  
默认为 `system`，即自动同步系统的强调色。