-- ============================================================
-- 一梦音乐播放器后端（Rust / actix-web）· 数据库示例
-- 表结构与 README「数据库表结构」一致，可直接用于初始化：
--   psql -U 用户名 -d 数据库名 -f clx_music_example.sql
-- ============================================================

-- 音乐信息表
CREATE TABLE IF NOT EXISTS music (
    id SERIAL PRIMARY KEY,
    name VARCHAR(50) NOT NULL,
    author VARCHAR(50) NOT NULL
);

-- 乐谱表（notes 为谱面 JSON：字符串 = 按键，数字 = 延时毫秒）
CREATE TABLE IF NOT EXISTS notation (
    id SERIAL PRIMARY KEY,
    notes JSONB NOT NULL
);

-- 软件信息表
CREATE TABLE IF NOT EXISTS app (
    id SERIAL PRIMARY KEY,
    announcement TEXT NOT NULL,
    app_version VARCHAR(50) NOT NULL,
    app_download_link TEXT NOT NULL,
    app_version_description TEXT NOT NULL
);

-- 示例数据
INSERT INTO music (name, author) VALUES ('示例歌曲', '示例作者');
INSERT INTO notation (notes) VALUES ('["a",500,"b",500,"c",500]'::jsonb);
INSERT INTO app (announcement, app_version, app_download_link, app_version_description)
VALUES ('示例公告：欢迎使用一梦音乐播放器', '0.0.1', '', '');
