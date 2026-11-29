use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{Cursor, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

pub const MAX_ARCHIVE: u64 = 512 * 1024 * 1024;
pub const MAX_TEXT: u64 = 1024 * 1024;
pub const MAX_IMAGE: u64 = 20 * 1024 * 1024;
pub const MAX_ENTRIES: usize = 20_000;
pub const MAX_NODES: usize = 9_999;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Folder,
    Markdown,
    Text,
    Image,
    Other,
}
impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Folder => "文件夹",
            Self::Markdown => "Markdown",
            Self::Text => "纯文本",
            Self::Image => "图片",
            Self::Other => "其他文件",
        }
    }
    pub fn supported(self) -> bool {
        self != Self::Other
    }
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub path: String,
    pub kind: Kind,
    pub size: u64,
}
#[derive(Clone, Debug)]
pub struct Inventory {
    pub source: PathBuf,
    pub entries: Vec<Entry>,
    pub expanded: u64,
    pub sha256: String,
    pub warnings: Vec<String>,
    pub skipped: Vec<String>,
    pub documents: usize,
    pub images: usize,
    pub folders: usize,
}
#[derive(Clone, Debug)]
pub struct Source {
    pub entry: Entry,
    pub digest: String,
}
#[derive(Clone, Debug)]
pub struct DirectoryPlan {
    pub root: PathBuf,
    pub files: Vec<Source>,
    pub skipped: Vec<String>,
    pub expanded: u64,
}
#[derive(Clone, Debug)]
pub struct Output {
    pub path: PathBuf,
    pub sha256: String,
    pub files: usize,
}

fn checkpoint(cancel: &AtomicBool) -> Result<()> {
    ensure!(!cancel.load(Ordering::Relaxed), "操作已取消");
    Ok(())
}
fn open_source(path: &Path) -> Result<File> {
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(1);
    }
    options
        .open(path)
        .context("无法读取文件，文件可能正在被其他程序写入")
}
pub fn digest_file(path: &Path, cancel: &AtomicBool) -> Result<String> {
    let mut file = open_source(path)?;
    let mut digest = Sha256::new();
    let mut buffer = [0; 65_536];
    loop {
        checkpoint(cancel)?;
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        digest.update(&buffer[..n]);
    }
    Ok(format!("{:x}", digest.finalize()))
}
fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub fn checked_path(name: &str, directory: bool) -> Result<String> {
    let path = if directory {
        name.strip_suffix('/').unwrap_or(name)
    } else {
        name
    };
    ensure!(
        !path.is_empty() && !path.starts_with('/') && !path.contains('\\'),
        "归档路径不安全：{name}"
    );
    ensure!(!path.chars().any(char::is_control), "文件名包含控制字符");
    ensure!(
        !(path.as_bytes().get(1) == Some(&b':') && path.as_bytes()[0].is_ascii_alphabetic()),
        "不允许绝对路径"
    );
    let parts: Vec<_> = path.split('/').collect();
    ensure!(parts.len() <= 128, "路径层级超过 128");
    ensure!(
        parts
            .iter()
            .all(|p| !p.is_empty() && *p != "." && *p != ".."),
        "归档路径不安全：{name}"
    );
    Ok(path.to_owned())
}
fn check_phone_name(name: &str) -> Result<()> {
    ensure!(
        !name.is_empty()
            && name == name.trim()
            && name.encode_utf16().count() <= 120
            && name != "."
            && name != "..",
        "名称不符合 Makudon 规则：{name}"
    );
    Ok(())
}
pub fn windows_path(path: &str) -> Result<()> {
    for part in path.split('/') {
        ensure!(
            !part.ends_with(['.', ' ']) && !part.chars().any(|c| "<>:\"|?*".contains(c)),
            "Windows 无法安全保存名称：{part}"
        );
        let stem = part.split('.').next().unwrap_or("").to_uppercase();
        let device = matches!(
            stem.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
        ) || ["COM", "LPT"].iter().any(|prefix| {
            stem.strip_prefix(prefix).is_some_and(|s| {
                matches!(
                    s,
                    "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                )
            })
        });
        ensure!(!device, "Windows 保留名称不能解压：{part}");
    }
    Ok(())
}
fn kind(path: &str, folder: bool) -> Kind {
    if folder {
        return Kind::Folder;
    }
    match path
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "md" => Kind::Markdown,
        "txt" => Kind::Text,
        "jpg" | "jpeg" | "png" | "webp" => Kind::Image,
        _ => Kind::Other,
    }
}
pub fn normalized_text(bytes: &[u8]) -> Result<String> {
    ensure!(bytes.len() as u64 <= MAX_TEXT, "正文超过 1 MiB");
    let text = std::str::from_utf8(bytes).context("正文不是有效 UTF-8")?;
    ensure!(
        !text
            .chars()
            .any(|c| c == '\0' || matches!(c as u32,1..=8|14..=31)),
        "正文含二进制或非法控制字符"
    );
    let text = text
        .strip_prefix('\u{feff}')
        .unwrap_or(text)
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    ensure!(
        text.chars().count() <= 100_000,
        "正文超过 10 万 Unicode 码点"
    );
    ensure!(
        !text.starts_with("%PDF-") && !text.starts_with("GIF87a") && !text.starts_with("GIF89a"),
        "文件内容不是受支持的正文"
    );
    Ok(text)
}
fn validate_image(bytes: &[u8], path: &str) -> Result<()> {
    ensure!(bytes.len() as u64 <= MAX_IMAGE, "图片超过 20 MiB");
    let reader = image::ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    let format = reader.format().context("无法识别图片格式")?;
    let expected = match path
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "jpg" | "jpeg" => image::ImageFormat::Jpeg,
        "png" => image::ImageFormat::Png,
        "webp" => image::ImageFormat::WebP,
        _ => bail!("图片扩展名不受支持"),
    };
    ensure!(format == expected, "图片扩展名与内容不一致");
    if format == image::ImageFormat::WebP && bytes.get(12..16) == Some(b"VP8X") {
        ensure!(
            bytes.get(20).is_some_and(|b| b & 2 == 0),
            "暂不支持动画 WebP"
        );
    }
    let (w, h) = reader.into_dimensions().context("图片结构无效")?;
    ensure!(
        w > 0 && h > 0 && u64::from(w) * u64::from(h) <= 100_000_000,
        "图片像素超过限制"
    );
    Ok(())
}
fn preflight(file: &mut File) -> Result<usize> {
    let len = file.metadata()?.len();
    ensure!(len <= MAX_ARCHIVE, "ZIP 超过 512 MiB");
    let tail_len = len.min(65_557) as usize;
    ensure!(tail_len >= 22, "ZIP 不完整");
    file.seek(SeekFrom::End(-(tail_len as i64)))?;
    let mut tail = vec![0; tail_len];
    file.read_exact(&mut tail)?;
    let u16at = |i| u16::from_le_bytes([tail[i], tail[i + 1]]);
    let u32at = |i| u32::from_le_bytes([tail[i], tail[i + 1], tail[i + 2], tail[i + 3]]);
    let end = (0..=tail_len - 22)
        .rev()
        .find(|&i| {
            tail[i..i + 4] == [0x50, 0x4b, 5, 6] && i + 22 + u16at(i + 20) as usize == tail_len
        })
        .context("ZIP 结束记录无效")?;
    ensure!(
        u16at(end + 4) == 0 && u16at(end + 6) == 0 && u16at(end + 8) == u16at(end + 10),
        "不支持分卷 ZIP"
    );
    ensure!(
        usize::from(u16at(end + 10)) <= MAX_ENTRIES && u32at(end + 12) <= 16 * 1024 * 1024,
        "ZIP 中央目录超过限制"
    );
    ensure!(
        u32at(end + 16) != u32::MAX && u32at(end + 12) != u32::MAX,
        "不支持 ZIP64"
    );
    ensure!(
        u64::from(u32at(end + 16)) + u64::from(u32at(end + 12))
            <= len - tail_len as u64 + end as u64,
        "ZIP 中央目录损坏"
    );
    file.rewind()?;
    Ok(usize::from(u16at(end + 10)))
}
fn read_bounded(reader: &mut impl Read, limit: u64, cancel: &AtomicBool) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut buffer = [0; 32_768];
    loop {
        checkpoint(cancel)?;
        let n = reader
            .read(&mut buffer)
            .context("文件读取或 CRC 校验失败")?;
        if n == 0 {
            break;
        }
        ensure!(out.len() as u64 + n as u64 <= limit, "文件展开超过限制");
        out.extend_from_slice(&buffer[..n]);
    }
    Ok(out)
}
pub fn inspect(
    path: &Path,
    cancel: &AtomicBool,
    progress: &dyn Fn(usize, usize),
) -> Result<Inventory> {
    let mut file = open_source(path)?;
    let declared_entries = preflight(&mut file)?;
    let original = file.metadata()?;
    let mut zip = ZipArchive::new(file).context("ZIP 中央目录无效")?;
    ensure!(
        zip.len() == declared_entries,
        "ZIP 存在重复或丢失的中央目录条目"
    );
    ensure!(zip.len() <= MAX_ENTRIES, "ZIP 条目超过限制");
    let mut entries = Vec::new();
    let mut seen = HashMap::new();
    let mut expanded = 0u64;
    let mut warnings = Vec::new();
    let mut skipped = Vec::new();
    let mut folders = HashSet::new();
    let mut windows_seen = HashSet::new();
    for i in 0..zip.len() {
        checkpoint(cancel)?;
        progress(i, zip.len());
        let mut f = zip
            .by_index(i)
            .context("ZIP 条目不可读，可能使用不支持的压缩或加密")?;
        ensure!(!f.encrypted(), "不支持加密 ZIP");
        ensure!(
            matches!(
                f.compression(),
                CompressionMethod::Stored | CompressionMethod::Deflated
            ),
            "仅支持 Stored / Deflate"
        );
        let raw = std::str::from_utf8(f.name_raw()).context("ZIP 文件名不是 UTF-8")?;
        let p = checked_path(raw, f.is_dir())?;
        ensure!(
            seen.insert(p.clone(), f.is_dir()).is_none(),
            "ZIP 有重复路径：{p}"
        );
        if let Some(mode) = f.unix_mode() {
            ensure!(
                matches!(mode & 0o170000, 0 | 0o100000 | 0o040000),
                "不支持链接或特殊文件：{p}"
            );
        }
        let k = kind(&p, f.is_dir());
        if k.supported() {
            let name = p.rsplit('/').next().unwrap();
            check_phone_name(if k == Kind::Folder {
                name
            } else {
                name.rsplit_once('.').map_or(name, |(stem, _)| stem)
            })?;
        }
        let parts: Vec<_> = p.split('/').collect();
        for end in 1..parts.len() {
            let folder = parts[..end].join("/");
            check_phone_name(parts[end - 1])?;
            folders.insert(folder);
        }
        if k == Kind::Folder {
            folders.insert(p.clone());
        }
        if windows_path(&p).is_err() {
            warnings.push(format!("Windows 解压名称受限：{p}"));
        }
        if !windows_seen.insert(p.to_lowercase()) {
            warnings.push(format!("Windows 大小写路径冲突：{p}"));
        }
        let expected = f.size();
        ensure!(expected <= MAX_ARCHIVE - expanded, "累计展开超过 512 MiB");
        let limit = match k {
            Kind::Text | Kind::Markdown => MAX_TEXT,
            Kind::Image => MAX_IMAGE,
            Kind::Folder => 0,
            Kind::Other => MAX_ARCHIVE - expanded,
        };
        if k == Kind::Other {
            let mut count = 0u64;
            let mut buffer = [0; 32_768];
            loop {
                checkpoint(cancel)?;
                let n = f.read(&mut buffer).context("ZIP CRC 或内容损坏")?;
                if n == 0 {
                    break;
                }
                count += n as u64;
                ensure!(count <= limit, "累计展开超过 512 MiB");
            }
            ensure!(count == expected, "ZIP 条目大小不一致");
            expanded += count;
            skipped.push(p.clone());
        } else {
            let bytes =
                read_bounded(&mut f, limit, cancel).with_context(|| format!("无法验证：{p}"))?;
            ensure!(bytes.len() as u64 == expected, "ZIP 条目大小不一致：{p}");
            expanded += expected;
            if matches!(k, Kind::Text | Kind::Markdown) {
                let text = normalized_text(&bytes).with_context(|| p.clone())?;
                if k == Kind::Markdown && text.contains("makudon-image:") {
                    warnings.push(format!("存在私有图片引用：{p}"));
                }
            }
            if k == Kind::Image {
                validate_image(&bytes, &p).with_context(|| p.clone())?;
            }
        }
        entries.push(Entry {
            path: p,
            kind: k,
            size: expected,
        });
    }
    for folder in &folders {
        ensure!(
            seen.get(folder) != Some(&false),
            "文件占用了文件夹路径：{folder}"
        );
    }
    let supported_files = entries
        .iter()
        .filter(|e| e.kind != Kind::Folder && e.kind.supported())
        .count();
    ensure!(
        folders.len() + supported_files <= MAX_NODES,
        "恢复节点超过 10,000（含根）"
    );
    if supported_files == 0 {
        warnings.push("包内没有可恢复的文稿或图片；Makudon 不恢复只有空目录的 ZIP。".into());
    }
    if entries.iter().any(|e| e.kind == Kind::Image) {
        warnings.push("图片已检查格式和尺寸；手机导入仍会执行最终图片验证。".into());
    }
    let now = fs::metadata(path)?;
    ensure!(
        now.len() == original.len() && now.modified().ok() == original.modified().ok(),
        "检查期间 ZIP 已变化，请重新打开"
    );
    let sha256 = digest_file(path, cancel)?;
    let documents = entries
        .iter()
        .filter(|e| matches!(e.kind, Kind::Text | Kind::Markdown))
        .count();
    let images = entries.iter().filter(|e| e.kind == Kind::Image).count();
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    warnings.sort();
    warnings.dedup();
    Ok(Inventory {
        source: path.to_owned(),
        entries,
        expanded,
        sha256,
        warnings,
        skipped,
        documents,
        images,
        folders: folders.len(),
    })
}
pub fn preview_text(inv: &Inventory, path: &str) -> Result<String> {
    preview_text_cancellable(inv, path, &AtomicBool::new(false))
}
pub fn preview_text_cancellable(
    inv: &Inventory,
    path: &str,
    cancel: &AtomicBool,
) -> Result<String> {
    let source = open_source(&inv.source)?;
    ensure!(
        digest_file(&inv.source, cancel)? == inv.sha256,
        "ZIP 已变化，请重新检查"
    );
    let mut zip = ZipArchive::new(source)?;
    let mut f = zip.by_name(path)?;
    let data = read_bounded(&mut f, MAX_TEXT, cancel)?;
    let text = normalized_text(&data)?;
    let mut out: String = text.chars().take(12_000).collect();
    if text.chars().count() > 12_000 {
        out.push_str("\n\n… 预览已截取，原文件保持完整。");
    }
    Ok(out)
}
fn is_reparse(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        meta.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        meta.file_type().is_symlink()
    }
}
pub fn scan_directory(
    root: &Path,
    cancel: &AtomicBool,
    progress: &dyn Fn(usize, usize),
) -> Result<DirectoryPlan> {
    ensure!(
        !is_reparse(&fs::symlink_metadata(root)?),
        "不打包链接或 junction 目录"
    );
    let root = root.canonicalize()?;
    let mut pending = vec![(root.clone(), String::new())];
    let mut files = Vec::new();
    let mut skipped = Vec::new();
    let mut expanded = 0u64;
    let mut all = 0;
    while let Some((dir, prefix)) = pending.pop() {
        checkpoint(cancel)?;
        let mut children = fs::read_dir(&dir)?.collect::<std::io::Result<Vec<_>>>()?;
        children.sort_by_key(|e| e.file_name());
        for child in children {
            checkpoint(cancel)?;
            all += 1;
            ensure!(all <= MAX_ENTRIES, "目录条目超过 20,000");
            progress(all, 0);
            let name = child
                .file_name()
                .into_string()
                .map_err(|_| anyhow::anyhow!("文件名不是有效 Unicode"))?;
            let p = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{prefix}/{name}")
            };
            let meta = fs::symlink_metadata(child.path())?;
            if is_reparse(&meta) || (!meta.is_file() && !meta.is_dir()) {
                skipped.push(format!("{p}（链接或特殊文件）"));
                continue;
            }
            let k = kind(&p, meta.is_dir());
            if k == Kind::Other {
                skipped.push(p);
                continue;
            }
            checked_path(&p, false)?;
            check_phone_name(if k == Kind::Folder {
                &name
            } else {
                name.rsplit_once('.').unwrap().0
            })?;
            let digest = if k == Kind::Folder {
                pending.push((child.path(), p.clone()));
                String::new()
            } else {
                let limit = if k == Kind::Image {
                    MAX_IMAGE
                } else {
                    MAX_TEXT
                };
                ensure!(meta.len() <= limit, "文件超限：{p}");
                let bytes = read_bounded(&mut open_source(&child.path())?, limit, cancel)?;
                ensure!(bytes.len() as u64 == meta.len(), "扫描期间文件已变化：{p}");
                if k == Kind::Image {
                    validate_image(&bytes, &p)?;
                } else {
                    normalized_text(&bytes).with_context(|| p.clone())?;
                }
                expanded += bytes.len() as u64;
                ensure!(expanded <= MAX_ARCHIVE, "累计文件大小超过 512 MiB");
                sha(&bytes)
            };
            files.push(Source {
                entry: Entry {
                    path: p,
                    kind: k,
                    size: if k == Kind::Folder { 0 } else { meta.len() },
                },
                digest,
            });
            ensure!(files.len() <= MAX_NODES, "目录节点超过 10,000（含根）");
        }
    }
    ensure!(
        files.iter().any(|f| f.entry.kind != Kind::Folder),
        "目录中没有受支持的文稿或图片"
    );
    files.sort_by(|a, b| a.entry.path.cmp(&b.entry.path));
    Ok(DirectoryPlan {
        root,
        files,
        skipped,
        expanded,
    })
}
pub fn unique_path(parent: &Path, name: &str) -> PathBuf {
    let path = Path::new(name);
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let ext = path.extension().map(|s| s.to_string_lossy());
    for n in 0u64.. {
        let name = if n == 0 {
            name.to_owned()
        } else {
            format!(
                "{stem} ({}){}",
                n + 1,
                ext.as_ref().map_or(String::new(), |e| format!(".{e}"))
            )
        };
        let candidate = parent.join(name);
        if !candidate.exists() {
            return candidate;
        }
    }
    unreachable!()
}
pub fn pack(
    plan: &DirectoryPlan,
    work: &Path,
    cancel: &AtomicBool,
    progress: &dyn Fn(usize, usize),
) -> Result<Output> {
    let mut temp = tempfile::Builder::new()
        .prefix(".makudon-pack-")
        .suffix(".partial")
        .tempfile_in(work)
        .context("工作目录不可写")?;
    {
        let mut zip = ZipWriter::new(temp.as_file_mut());
        let options = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .unix_permissions(0o644);
        for (i, source) in plan.files.iter().enumerate() {
            checkpoint(cancel)?;
            progress(i, plan.files.len());
            let e = &source.entry;
            if e.kind == Kind::Folder {
                let modified = fs::metadata(plan.root.join(&e.path))?.modified().ok();
                zip.add_directory(
                    format!("{}/", e.path),
                    options.last_modified_time(zip_time(modified)),
                )?;
                continue;
            }
            let path = plan.root.join(&e.path);
            let meta = fs::symlink_metadata(&path)?;
            ensure!(!is_reparse(&meta), "源文件已变为链接：{}", e.path);
            ensure!(
                path.canonicalize()?.starts_with(&plan.root),
                "源文件越出所选目录"
            );
            let source_file = open_source(&path)?;
            let options =
                options.last_modified_time(zip_time(source_file.metadata()?.modified().ok()));
            let bytes = read_bounded(
                &mut { source_file },
                if e.kind == Kind::Image {
                    MAX_IMAGE
                } else {
                    MAX_TEXT
                },
                cancel,
            )?;
            ensure!(
                sha(&bytes) == source.digest,
                "预览后源文件已变化，请重新选择目录：{}",
                e.path
            );
            zip.start_file(&e.path, options)?;
            zip.write_all(&bytes)?;
        }
        zip.finish()?;
    }
    temp.as_file().sync_all()?;
    // Close the writer before the Windows read-only validation lock is acquired.
    let temp = temp.into_temp_path();
    checkpoint(cancel)?;
    let verified = inspect(&temp, cancel, progress)?;
    ensure!(
        verified.entries.len() == plan.files.len(),
        "生成 ZIP 的回读条目不一致"
    );
    let name = plan.root.file_name().unwrap_or_default().to_string_lossy();
    let dest = unique_path(work, &format!("{name}.zip"));
    temp.persist_noclobber(&dest)
        .map_err(|e| anyhow::anyhow!("无法发布 ZIP：{}", e.error))?;
    Ok(Output {
        path: dest,
        sha256: verified.sha256,
        files: plan.files.len(),
    })
}
pub fn extract(
    inv: &Inventory,
    work: &Path,
    cancel: &AtomicBool,
    progress: &dyn Fn(usize, usize),
) -> Result<Output> {
    let source = open_source(&inv.source)?;
    ensure!(
        digest_file(&inv.source, cancel)? == inv.sha256,
        "检查后 ZIP 已变化，请重新检查"
    );
    let mut aliases = HashMap::new();
    for e in &inv.entries {
        windows_path(&e.path)?;
        let parts: Vec<_> = e.path.split('/').collect();
        for end in 1..=parts.len() {
            let original = parts[..end].join("/");
            let key = original.to_lowercase();
            if let Some(previous) = aliases.insert(key, original.clone()) {
                ensure!(previous == original, "Windows 路径大小写冲突：{original}");
            }
        }
    }
    let staging = tempfile::Builder::new()
        .prefix(".makudon-extract-")
        .tempdir_in(work)?;
    let mut zip = ZipArchive::new(source)?;
    let mut directory_times = Vec::new();
    for (i, e) in inv.entries.iter().enumerate() {
        checkpoint(cancel)?;
        progress(i, inv.entries.len());
        let out = staging.path().join(&e.path);
        let archive_name = if e.kind == Kind::Folder {
            format!("{}/", e.path)
        } else {
            e.path.clone()
        };
        let mut input = zip.by_name(&archive_name)?;
        if e.kind == Kind::Folder {
            fs::create_dir_all(&out)?;
            directory_times.push((out, input.last_modified()));
            continue;
        }
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut output = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&out)?;
        let mut count = 0u64;
        let mut buffer = [0; 65_536];
        loop {
            checkpoint(cancel)?;
            let n = input.read(&mut buffer).context("ZIP CRC 或内容损坏")?;
            if n == 0 {
                break;
            }
            count += n as u64;
            ensure!(count <= e.size, "展开大小与检查结果不同");
            output.write_all(&buffer[..n])?;
        }
        ensure!(count == e.size, "展开大小与检查结果不同");
        output.sync_all()?;
        if let Some(time) = input.last_modified().and_then(unzip_time) {
            output.set_times(fs::FileTimes::new().set_modified(time))?;
        }
    }
    for (path, time) in directory_times.into_iter().rev() {
        if let Some(time) = time.and_then(unzip_time) {
            let mut options = fs::OpenOptions::new();
            options.read(true);
            #[cfg(windows)]
            {
                use std::os::windows::fs::OpenOptionsExt;
                options.access_mode(0x100).custom_flags(0x02000000);
            }
            options
                .open(path)?
                .set_times(fs::FileTimes::new().set_modified(time))?;
        }
    }
    checkpoint(cancel)?;
    ensure!(
        digest_file(&inv.source, cancel)? == inv.sha256,
        "解压期间 ZIP 已变化"
    );
    let stem = inv.source.file_stem().unwrap_or_default().to_string_lossy();
    let name = if windows_path(&stem).is_ok() && !stem.is_empty() {
        stem.as_ref()
    } else {
        "文稿库"
    };
    let destination = unique_directory(work, name);
    // rename does not replace an existing directory on Windows; staging is on the same volume.
    publish_directory(staging.path(), &destination)?;
    Ok(Output {
        path: destination,
        sha256: inv.sha256.clone(),
        files: inv.entries.len(),
    })
}
fn zip_time(time: Option<std::time::SystemTime>) -> zip::DateTime {
    let seconds = time
        .unwrap_or_else(std::time::SystemTime::now)
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let value = (seconds + 11_644_473_600).saturating_mul(10_000_000);
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::Foundation::{FILETIME, SYSTEMTIME};
        use windows_sys::Win32::System::Time::{
            FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime,
        };
        let utc = FILETIME {
            dwLowDateTime: value as u32,
            dwHighDateTime: (value >> 32) as u32,
        };
        let mut universal = std::mem::zeroed();
        let mut calendar: SYSTEMTIME = std::mem::zeroed();
        if FileTimeToSystemTime(&utc, &mut universal) != 0
            && SystemTimeToTzSpecificLocalTime(std::ptr::null(), &universal, &mut calendar) != 0
        {
            return zip::DateTime::from_date_and_time(
                calendar.wYear.clamp(1980, 2107),
                calendar.wMonth as u8,
                calendar.wDay as u8,
                calendar.wHour as u8,
                calendar.wMinute as u8,
                calendar.wSecond as u8,
            )
            .unwrap_or_default();
        }
    }
    zip::DateTime::default()
}
fn unzip_time(time: zip::DateTime) -> Option<std::time::SystemTime> {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::Foundation::{FILETIME, SYSTEMTIME};
        use windows_sys::Win32::System::Time::{
            SystemTimeToFileTime, TzSpecificLocalTimeToSystemTime,
        };
        let local = SYSTEMTIME {
            wYear: time.year(),
            wMonth: u16::from(time.month()),
            wDay: u16::from(time.day()),
            wDayOfWeek: 0,
            wHour: u16::from(time.hour()),
            wMinute: u16::from(time.minute()),
            wSecond: u16::from(time.second()),
            wMilliseconds: 0,
        };
        let mut utc: SYSTEMTIME = std::mem::zeroed();
        let mut file: FILETIME = std::mem::zeroed();
        if TzSpecificLocalTimeToSystemTime(std::ptr::null(), &local, &mut utc) != 0
            && SystemTimeToFileTime(&utc, &mut file) != 0
        {
            let ticks = (u64::from(file.dwHighDateTime) << 32) | u64::from(file.dwLowDateTime);
            return ticks
                .checked_sub(116_444_736_000_000_000)
                .map(|n| std::time::UNIX_EPOCH + std::time::Duration::from_nanos(n * 100));
        }
    }
    None
}
fn publish_directory(from: &Path, to: &Path) -> Result<()> {
    #[cfg(windows)]
    unsafe {
        use std::os::windows::ffi::OsStrExt;
        let from: Vec<u16> = from.as_os_str().encode_wide().chain(Some(0)).collect();
        let to: Vec<u16> = to.as_os_str().encode_wide().chain(Some(0)).collect();
        ensure!(
            windows_sys::Win32::Storage::FileSystem::MoveFileExW(from.as_ptr(), to.as_ptr(), 8)
                != 0,
            "无法发布解压目录：{}",
            std::io::Error::last_os_error()
        );
        Ok(())
    }
    #[cfg(not(windows))]
    {
        ensure!(!to.exists(), "目标已存在");
        fs::rename(from, to)?;
        Ok(())
    }
}
fn unique_directory(work: &Path, name: &str) -> PathBuf {
    for n in 0u64.. {
        let p = work.join(if n == 0 {
            name.into()
        } else {
            format!("{name} ({})", n + 1)
        });
        if !p.exists() {
            return p;
        }
    }
    unreachable!()
}
