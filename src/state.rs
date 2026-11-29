use anyhow::{Context, Result, ensure};
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Theme {
    #[default]
    System,
    Paper,
    Cream,
    Mist,
    Sage,
    Ink,
}
impl Theme {
    pub const ALL: [Self; 6] = [
        Self::System,
        Self::Paper,
        Self::Cream,
        Self::Mist,
        Self::Sage,
        Self::Ink,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::System => "跟随系统",
            Self::Paper => "纸白",
            Self::Cream => "米杏",
            Self::Mist => "雾蓝",
            Self::Sage => "鼠尾草",
            Self::Ink => "夜墨",
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Record {
    pub action: String,
    pub path: PathBuf,
    pub time: u64,
    pub sha256: String,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: Theme,
    pub work: Option<PathBuf>,
    pub recent: Vec<PathBuf>,
    pub history: Vec<Record>,
}
pub struct Store {
    pub root: PathBuf,
    _lock: File,
}
impl Store {
    pub fn open() -> Result<(Self, Settings, Option<String>)> {
        Self::at(config_directory()?)
    }
    pub fn at(root: PathBuf) -> Result<(Self, Settings, Option<String>)> {
        fs::create_dir_all(&root).context("无法创建用户配置目录")?;
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(root.join("instance.lock"))?;
        lock.try_lock_exclusive()
            .context("Makudon Shuttle 已在运行，请使用现有窗口")?;
        let file = root.join("settings.json");
        let (settings, warning) = if file.exists() {
            ensure!(
                fs::metadata(&file)?.len() <= 1024 * 1024,
                "配置文件超过 1 MiB，请检查 settings.json 后重试；原文件未改动"
            );
            match fs::metadata(&file)
                .ok()
                .filter(|m| m.len() <= 1024 * 1024)
                .and_then(|_| fs::read(&file).ok())
                .and_then(|b| serde_json::from_slice::<Settings>(&b).ok())
            {
                Some(mut s) => {
                    s.recent.truncate(12);
                    s.history.truncate(50);
                    (s, None)
                }
                None => {
                    let mut backup_file = tempfile::Builder::new()
                        .prefix("settings-unreadable-")
                        .suffix(".json")
                        .tempfile_in(&root)?;
                    std::io::copy(&mut File::open(&file)?, backup_file.as_file_mut())
                        .context("配置损坏且无法保留原文件，已停止写入")?;
                    backup_file.as_file().sync_all()?;
                    let (_, backup) = backup_file.keep()?;
                    (
                        Settings::default(),
                        Some(format!("配置无法读取，原文件已保留：{}", backup.display())),
                    )
                }
            }
        } else {
            (Settings::default(), None)
        };
        Ok((Self { root, _lock: lock }, settings, warning))
    }
    pub fn save(&self, settings: &Settings) -> Result<()> {
        let mut temp = tempfile::Builder::new()
            .prefix("settings-")
            .tempfile_in(&self.root)?;
        temp.write_all(&serde_json::to_vec_pretty(settings)?)?;
        temp.as_file().sync_all()?;
        temp.persist(self.root.join("settings.json"))
            .map_err(|e| anyhow::anyhow!("无法保存配置：{}", e.error))?;
        Ok(())
    }
    pub fn work(&self, settings: &Settings) -> Result<PathBuf> {
        let path = settings.work.as_ref().context("请先选择工作目录")?;
        validate_work(path, &self.root)
    }
}
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
pub fn remember(settings: &mut Settings, path: &Path) {
    settings.recent.retain(|p| p != path);
    settings.recent.insert(0, path.to_owned());
    settings.recent.truncate(12);
}
pub fn record(settings: &mut Settings, action: &str, path: &Path, sha256: &str) {
    settings.history.insert(
        0,
        Record {
            action: action.into(),
            path: path.into(),
            time: now(),
            sha256: sha256.into(),
        },
    );
    settings.history.truncate(50);
}
pub fn validate_work(path: &Path, config: &Path) -> Result<PathBuf> {
    let path = path
        .canonicalize()
        .context("工作目录不可访问，请重新选择")?;
    let config = config.canonicalize()?;
    // Canonicalization resolves junctions; compare component boundaries and Windows case aliases.
    let p = path.to_string_lossy().to_lowercase();
    let c = config.to_string_lossy().to_lowercase();
    ensure!(
        p != c && !p.starts_with(&(c + std::path::MAIN_SEPARATOR_STR)),
        "请在应用配置目录之外选择工作目录"
    );
    ensure!(path.is_dir(), "请选择文件夹");
    Ok(path)
}
pub fn config_directory() -> Result<PathBuf> {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::System::Com::CoTaskMemFree;
        use windows_sys::Win32::UI::Shell::{FOLDERID_LocalAppData, SHGetKnownFolderPath};
        let mut ptr = std::ptr::null_mut();
        ensure!(
            SHGetKnownFolderPath(&FOLDERID_LocalAppData, 0, std::ptr::null_mut(), &mut ptr) >= 0,
            "无法获取 LocalAppData"
        );
        let mut n = 0;
        while *ptr.add(n) != 0 {
            n += 1;
        }
        let value = String::from_utf16_lossy(std::slice::from_raw_parts(ptr, n));
        CoTaskMemFree(ptr.cast());
        Ok(PathBuf::from(value).join("MakudonShuttle"))
    }
    #[cfg(not(windows))]
    {
        Ok(std::env::temp_dir().join("MakudonShuttle"))
    }
}
