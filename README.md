# RustListen

基于 **Rust (Axum + SQLite)** 与 **Vue 3 (TypeScript + Tailwind CSS)** 重塑的跨端音乐播放器，以自建 [MediaGo](https://github.com/Samuel-0-0/media-go) 服务的 REST API 与 MCP 接口作为音乐解析与资源底座。

> 原 Electron 版 Listen 1 源码已完整归档在 `listen1` 分支。

## 核心特性

- **零硬编码、首次使用强制配置**：不内置任何服务地址或密码，首次打开自动进入配置引导页，由用户填写自己的 MediaGo 服务地址（支持局域网 IP 或公网域名）、用户名/密码以及可选 MCP Token，并支持在线测试连接。
- **双引擎对接 MediaGo**：
  - **REST Client**：自动维护 `POST /api/access/login` Session Cookie 登录保活，对接 `/api/music/{charts,playlists/*,search,lyric,url,stream,sources}`。
  - **MCP Client**：JSON-RPC 2.0 对接 `/api/mcp`，支持音乐源健康状态检查 (`mediago_music_sources`) 与全网盘资源检索 (`mediago_clouddrive_search`)。
- **智能换源与永久绑定**：播放时自动解析 MediaGo 音源，若原源不可播则自动聚合搜索打分匹配并持久化绑定到 SQLite；也支持在界面上随时点击「换源」手动绑定。
- **本地 SQLite 持久化**：支持歌单/榜单元数据快照离线缓存、自建歌单与收藏、播放历史记录。
- **多端交付就绪**：桌面端侧栏 + 移动端底部导航自适应布局，集成浏览器 Media Session API，支持 Web 自托管、Docker 部署及后续 Capacitor / Tauri v2 打包 Android APK。

## 本地开发

### 1. 启动 Rust 后端
```bash
cargo run --bin rustlisten-server
# 默认监听 http://0.0.0.0:3000，数据库存于 ./data/rustlisten.db
```

### 2. 启动 Vue 3 前端
```bash
cd web
npm install
npm run dev
# 访问 http://localhost:5173（自动代理 /api 到 127.0.0.1:3000）
```

## 生产构建与 Docker 部署

```bash
# 方式 1：本地编译
cd web && npm run build && cd ..
cargo build --release --bin rustlisten-server
./target/release/rustlisten-server

# 方式 2：Docker 一键运行
docker build -t rustlisten .
docker run -d --name rustlisten -p 3000:3000 -v $(pwd)/data:/app/data rustlisten
```

## 环境变量

| 变量 | 默认值 | 说明 |
| :--- | :--- | :--- |
| `RUSTLISTEN_HOST` | `0.0.0.0` | 监听地址 |
| `RUSTLISTEN_PORT` | `3000` | 监听端口 |
| `RUSTLISTEN_DB` | `./data/rustlisten.db` | SQLite 数据文件路径 |
| `RUSTLISTEN_WEB_DIST` | `./web/dist` | 前端构建产物目录 |
