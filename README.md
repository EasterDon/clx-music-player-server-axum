## 注意事项

运行该项目前，请确保在项目根目录下创建 `.env` 文件。

配置示例：

```bash
# 服务器端口（可自定义）
PORT=3000

# 数据库连接字符串
DATABASE_URL=postgres://username:password@localhost:5432/database_name

# 对外 origin，用于拼绝对 mp3_url / cover_url
PUBLIC_BASE_URL=https://example.com

# 媒体与歌词目录（相对 cwd 或绝对路径）
ASSETS_PATH=./assets/music
```

**配置说明：**

- `PORT`: 服务器端口号，可改为您喜欢的端口
- `DATABASE_URL`: 格式为 `postgres://用户名:密码@主机:端口/数据库名`
- `PUBLIC_BASE_URL`: 对外站点 origin（无尾斜杠亦可），列表接口据此生成绝对媒体 URL
- `ASSETS_PATH`: 媒体与歌词根目录，对外挂载为 `/clx/media`

对外契约前缀为 `/clx`（如 `/clx/music?page&page_size&q`、`/clx/media/{id}/music.mp3`）。

## 开发建议

**重要：** 开发模式下，每次修改 SQL 查询语句后，请执行以下命令：

```bash
cargo sqlx prepare
```

## 数据库

本项目使用 PostgreSQL 数据库，您可以根据需要迁移到其他数据库。

### 数据库表结构

```sql
-- 音乐信息表
CREATE TABLE music (
    id SERIAL PRIMARY KEY,
    name VARCHAR(50) NOT NULL,
    author VARCHAR(50) NOT NULL
);

-- 乐谱表
CREATE TABLE notation (
    id SERIAL PRIMARY KEY,
    notes JSONB NOT NULL
);

-- 软件信息表
CREATE TABLE app (
    id SERIAL PRIMARY KEY,
    announcement TEXT NOT NULL,
    app_version VARCHAR(50) NOT NULL,
    app_download_link TEXT NOT NULL,
    app_version_description TEXT NOT NULL,
);
```

> 💡 完整的建库脚本示例见根目录 [`clx_music_example.sql`](./clx_music_example.sql)。

## 环境设置

1. [安装 Rust](https://www.rust-lang.org/zh-CN/tools/install/)
2. [配置 PostgreSQL](https://www.postgresql.org/download/)
3. [安装 sqlx-cli](https://github.com/launchbadge/sqlx/tree/main/sqlx-cli)

## 快速开始

```bash
# 克隆项目
git clone <your-repo-url>
cd clx-music-player-server-axum

# 配置环境变量
nano .env
# 编辑 .env 文件，填入您的数据库配置

# 安装依赖和工具
cargo install sqlx-cli

# 准备离线查询数据
cargo sqlx prepare

# 运行项目
cargo run
```

## 开发资源

- 📚 [Rust 语言圣经](https://course.rs/)
- 🗃️ [SQLx 文档](https://docs.rs/sqlx)
- 🌐 [Axum 指南](https://docs.rs/axum)

## 联系开发者

- bilibili：<https://www.bilibili.com/opus/986328699695529987>
