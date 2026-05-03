import { defineConfig } from "@eziapp-org/bridge";

export default defineConfig({
  application: {
    name: "京东商品搜索爬虫",
    package: "com.spider.jdsearch",
    version: "1.0.0",
    description: "京东商品搜索爬虫桌面应用",
    author: "Spider App",
    icon: "image/icon.png",
    singleInstance: true,
  },
  window: {
    title: "京东商品搜索爬虫",
    size: { width: 1280, height: 800 },
    minSize: { width: 900, height: 600 },
    position: "center",
    backgroundMode: "mica",
    theme: "system",
    accentColor: "#E4393C",
    resizable: true,
    minimizable: true,
    maximizable: true,
    alwaysOnTop: false,
  },
  tray: [
    { type: "normal", label: "显示窗口" },
    { type: "separator", label: "" },
    { type: "normal", label: "退出" },
  ],
});
