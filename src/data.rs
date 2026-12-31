//! The GUI owns the settings and history. All saves replace a complete UTF-8 document.
use crate::model::{Catalog, STYLES};
use anyhow::{Context, Result, bail};
use chrono::{Local, NaiveDate};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
};
use winreg::{
    RegKey,
    enums::{HKEY_CURRENT_USER, KEY_READ},
};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Prefs {
    pub outfit: String,
    pub auto_outfit: bool,
    pub override_day: String,
    pub size: u32,
    pub bubble: u32,
    pub auto_hide: bool,
    pub movement: bool,
    pub sound: bool,
    pub notices: bool,
    pub weekly: bool,
    pub sync: bool,
    pub position: Option<[i32; 2]>,
    pub weekly_cache: Option<Value>,
}
impl Default for Prefs {
    fn default() -> Self {
        Self {
            outfit: "white".into(),
            auto_outfit: false,
            override_day: String::new(),
            size: 100,
            bubble: 100,
            auto_hide: true,
            movement: true,
            sound: true,
            notices: true,
            weekly: true,
            sync: true,
            position: None,
            weekly_cache: None,
        }
    }
}
impl Prefs {
    pub fn legacy() -> Self {
        let Ok(reg) = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags(r"Software\BailongPet\DesktopPet", KEY_READ)
        else {
            return Self::default();
        };
        let string = |key: &str| reg.get_value::<String, _>(key).unwrap_or_default();
        let num = |key: &str| {
            reg.get_value::<u32, _>(key)
                .ok()
                .or_else(|| string(key).parse().ok())
        };
        let flag = |key: &str, def: bool| match string(key).to_ascii_lowercase().as_str() {
            "true" | "1" => true,
            "false" | "0" => false,
            _ => num(key).map(|v| v != 0).unwrap_or(def),
        };
        Self {
            outfit: string("outfit"),
            auto_outfit: flag("autoOutfit", false),
            override_day: string("manualOutfitDay"),
            size: num("sizePercent").unwrap_or(100),
            bubble: num("bubblePercent").unwrap_or(100),
            auto_hide: flag("autoHideFullscreen", true),
            movement: !flag("autoMovementDisabled", false),
            sound: !flag("soundDisabled", false),
            notices: !flag("taskBubblesDisabled", false),
            weekly: flag("weeklyQuotaVisible", true),
            sync: flag("syncCodexTasks", true),
            position: None,
            weekly_cache: serde_json::from_str(&string("weeklyQuotaCache")).ok(),
        }
    }
    pub fn load(dir: &Path, isolated: bool) -> Result<Self> {
        let p = dir.join("rust-settings.json");
        let mut prefs = if p.exists() {
            serde_json::from_slice(&fs::read(&p)?).context("设置文件无法读取，已保留原文件")?
        } else if isolated {
            Self::default()
        } else {
            Self::legacy()
        };
        prefs.size = prefs.size.clamp(50, 200);
        prefs.bubble = prefs.bubble.clamp(50, 150);
        if !STYLES.contains(&prefs.outfit.as_str()) {
            prefs.outfit = "white".into()
        }
        Ok(prefs)
    }
    pub fn save(&self, dir: &Path) -> Result<()> {
        write_json(&dir.join("rust-settings.json"), self)
    }
    pub fn active(&self, cat: &Catalog, day: NaiveDate) -> usize {
        if self.auto_outfit
            && self.override_day != day.to_string()
            && let Some(s) = cat.holiday(day)
        {
            return s;
        }
        STYLES.iter().position(|s| *s == self.outfit).unwrap_or(0)
    }
    pub fn wear(&mut self, cat: &Catalog, style: usize, day: NaiveDate) {
        self.outfit = STYLES[style].into();
        self.override_day = if self.auto_outfit && cat.holiday(day).is_some() {
            day.to_string()
        } else {
            String::new()
        };
    }
}
pub fn profile() -> Result<(PathBuf, bool)> {
    if let Some(path) = env::var_os("BAILONG_DATA_DIR") {
        if path.is_empty() {
            bail!("隔离数据目录为空")
        }
        return Ok((path.into(), true));
    }
    Ok((
        PathBuf::from(env::var_os("LOCALAPPDATA").context("未找到本机应用数据目录")?)
            .join("BailongPet/Rust"),
        false,
    ))
}
pub fn write_json<T: Serialize + ?Sized>(path: &Path, value: &T) -> Result<()> {
    fs::rename(stage_json(path, value)?, path)?;
    Ok(())
}
pub fn stage_json<T: Serialize + ?Sized>(path: &Path, value: &T) -> Result<PathBuf> {
    let folder = path.parent().context("保存目录错误")?;
    fs::create_dir_all(folder)?;
    let mut stage = path.as_os_str().to_owned();
    stage.push(".new");
    let mut file = fs::File::create(&stage)?;
    let content = serde_json::to_vec(value)?;
    file.write_all(&content)?;
    file.sync_all()?;
    drop(file);
    Ok(stage.into())
}
pub fn stamp() -> String {
    Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn automatic_and_override() {
        let cat = Catalog::read().unwrap();
        let day = NaiveDate::from_ymd_opt(2028, 10, 3).unwrap();
        let mut s = Prefs {
            auto_outfit: true,
            ..Default::default()
        };
        assert_eq!(s.active(&cat, day), 3);
        s.wear(&cat, 5, day);
        assert_eq!(s.active(&cat, day), 5);
        assert_eq!(s.active(&cat, day.succ_opt().unwrap()), 6);
        assert_eq!(s.active(&cat, day + chrono::Days::new(6)), 5);
    }
    #[test]
    fn roundtrip_preferences() {
        let d = env::temp_dir().join(format!("龙娘-设置-{}", fastrand::u64(..)));
        let mut p = Prefs::load(&d, true).unwrap();
        p.size = 200;
        p.position = Some([-1300, 250]);
        p.save(&d).unwrap();
        p.bubble = 75;
        p.weekly = false;
        p.save(&d).unwrap();
        assert_eq!(Prefs::load(&d, true).unwrap(), p);
    }
}
