#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod app;
mod chat;
mod data;
mod desktop;
mod history;
mod idle;
mod messages;
mod model;
mod motion;
mod paint;
mod panel;
mod preview;
mod quota;
mod render;
mod rpc;
mod startup;
mod surface;
mod talk_ui;
mod win;

use anyhow::{Context, Result};
use std::env;
fn main() {
    if let Err(e) = start() {
        win::message("白龙娘 · 无法启动", &format!("{e:#}"), true);
        std::process::exit(1);
    }
}
fn start() -> Result<()> {
    let args = env::args_os()
        .skip(1)
        .map(|s| s.to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    let root = env::current_exe()?
        .parent()
        .context("程序目录不存在")?
        .to_path_buf();
    let has = |flag: &str| args.iter().any(|s| s == flag);
    if has("--enable-autostart") || has("--disable-autostart") {
        return startup::configure(has("--enable-autostart"));
    }
    if has("--autostart") {
        return startup::watch(has("--registered"));
    }
    if has("--preview") {
        let dir = data::profile()?;
        let cat = model::Catalog::read()?;
        let prefs = data::Prefs::load(&dir.0, dir.1)?;
        let mut renderer = render::Renderer::new(model::assets(&root)?)?;
        let style = prefs.active(&cat, chrono::Local::now().date_naive());
        std::fs::create_dir_all(&dir.0)?;
        renderer
            .frame(&cat, cat.id("idle"), 0, style)?
            .save_png(dir.0.join("桌宠窗口预览.png"))?;
        return Ok(());
    }
    if has("--self-test") {
        let cat = model::Catalog::read()?;
        let mut r = render::Renderer::new(model::assets(&root)?)?;
        let mut count = 0;
        for (id, c) in cat.clips.iter().enumerate() {
            for j in 0..model::STYLES.len() {
                r.frame(&cat, id, c.frames / 2, j)?;
                count += 1;
            }
        }
        let test = serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"runtime":"Rust","clips":cat.clips.len(),"outfits":model::STYLES.len(),"rendered":count});
        data::write_json(&data::profile()?.0.join("rust-check.json"), &test)?;
        if has("--show-result") {
            win::message(
                "白龙娘 · 本机检查",
                "检查通过。35 段动作和 7 套装扮共 245 个组合都能读取并绘制抽样帧。",
                false,
            );
        }
        return Ok(());
    }
    app::App::run(root, &args)
}
