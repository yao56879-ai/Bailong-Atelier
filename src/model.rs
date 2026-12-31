//! Immutable catalog exported from the original local costume artwork and animation metadata.
use anyhow::{Result, bail, ensure};
use chrono::{Datelike, Days, NaiveDate};
use serde::Deserialize;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

pub const STYLES: [&str; 7] = [
    "white",
    "christmas",
    "spring",
    "moon",
    "halloween",
    "labor",
    "national",
];
pub const GROUPS: [&str; 4] = ["互动", "工作", "待机", "移动"];
pub const CLICK: &[u8] = include_bytes!("../assets/click.wav");

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Clip {
    pub id: String,
    pub name: String,
    pub group: usize,
    pub frames: usize,
    pub duration_ms: u64,
    #[serde(default)]
    pub line: String,
    pub render_scale: f32,
    pub render_offset: [f32; 2],
    #[serde(default)]
    pub source_facing: String,
    #[serde(default)]
    pub move_start_ms: u64,
    #[serde(default)]
    pub move_stop_ms: u64,
    #[serde(default)]
    pub movement_speed: f32,
    pub movement_angle_range: Option<[f32; 2]>,
}
impl Clip {
    pub fn index(&self, ms: u64) -> usize {
        ((ms % self.duration_ms) * self.frames as u64 / self.duration_ms) as usize
    }
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
    pub clips: Vec<Clip>,
    pub rects: HashMap<String, [f32; 4]>,
    pub outfits: HashMap<String, [String; 3]>,
    pub weaves: HashMap<String, [String; 8]>,
    pub heart_tip: [[f32; 3]; 16],
    lunar: Vec<String>,
}
impl Catalog {
    pub fn read() -> Result<Self> {
        let data: Self = serde_json::from_str(include_str!("../assets/character.json"))?;
        ensure!(
            data.clips.len() == 35 && data.clips.iter().all(|c| c.duration_ms > 0 && c.frames > 0),
            "动作清单不完整"
        );
        Ok(data)
    }
    pub fn find(&self, id: &str) -> Option<usize> {
        self.clips.iter().position(|c| c.id == id)
    }
    pub fn id(&self, key: &str) -> usize {
        self.find(key).expect("内置动作")
    }
    pub fn group(&self, g: usize) -> impl Iterator<Item = usize> + '_ {
        self.clips
            .iter()
            .enumerate()
            .filter(move |(_, c)| c.group == g)
            .map(|(i, _)| i)
    }
    pub fn holiday(&self, d: NaiveDate) -> Option<usize> {
        let md = (d.month(), d.day());
        match md {
            (12, 24 | 25) => return Some(1),
            (10, 31) => return Some(4),
            (5, 1) => return Some(5),
            _ => {}
        }
        if let Some(e) = self.lunar.get((d.year() - 2000) as usize) {
            let part = |i| e[i..i + 2].parse::<u32>().unwrap();
            let spring = NaiveDate::from_ymd_opt(d.year(), part(0), part(2)).unwrap();
            if (-1..=6).contains(&(d - spring).num_days()) {
                return Some(2);
            }
            if md == (part(4), part(6)) {
                return Some(3);
            }
        }
        (md.0 == 10 && md.1 <= 7).then_some(6)
    }
    pub fn next_change(&self, day: NaiveDate) -> Option<(NaiveDate, Option<usize>)> {
        let now = self.holiday(day);
        (1..=366).find_map(|n| {
            let d = day.checked_add_days(Days::new(n))?;
            let style = self.holiday(d);
            (style != now).then_some((d, style))
        })
    }
}
pub fn assets(root: &Path) -> Result<PathBuf> {
    let dir = std::env::var_os("BAILONG_ASSETS")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("app"));
    if dir.join("silk/idle.zip").is_file()
        && dir.join("costume.motion").is_file()
        && dir.join("atelier/idle.loom").is_file()
    {
        Ok(dir)
    } else {
        bail!("请将 BailongPet.exe 放回包含 app 文件夹的桌宠目录。缺少原画、服装或动作数据。")
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn check_catalog() -> Result<()> {
        let c = Catalog::read()?;
        assert_eq!(
            (0..4).map(|i| c.group(i).count()).collect::<Vec<_>>(),
            [15, 5, 6, 6]
        );
        assert_eq!(c.clips.iter().map(|i| i.frames).sum::<usize>(), 4426);
        assert_eq!(c.clips[c.id("idle")].index(4000), 0);
        for item in &c.clips {
            assert!(item.index(item.duration_ms - 1) < item.frames);
        }
        Ok(())
    }
    #[test]
    fn festivals_and_overlap() {
        let c = Catalog::read().unwrap();
        let f = |a, b, d| c.holiday(NaiveDate::from_ymd_opt(a, b, d).unwrap());
        assert_eq!(f(2026, 12, 25), Some(1));
        assert_eq!(f(2026, 12, 26), None);
        assert_eq!(f(2027, 2, 5), Some(2));
        assert_eq!(f(2027, 2, 12), Some(2));
        assert_eq!(f(2027, 2, 13), None);
        assert_eq!(f(2028, 10, 3), Some(3));
        assert_eq!(f(2028, 10, 4), Some(6));
        assert_eq!(f(2026, 10, 31), Some(4));
        assert_eq!(f(2027, 5, 1), Some(5));
    }
}
