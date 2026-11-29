//! Developer-only bridge for scripts/makudon-interop.ps1. No device access.
use makudon_shuttle::archive;
use std::{fs, path::PathBuf, sync::atomic::AtomicBool};
fn main() -> anyhow::Result<()> {
    let args: Vec<_> = std::env::args_os().collect();
    let root = PathBuf::from(&args[2]);
    let cancel = AtomicBool::new(false);
    if args[1] == "prepare" {
        let source = root.join("桌面文稿");
        let work = root.join("输出");
        fs::create_dir_all(source.join("空文件夹"))?;
        fs::create_dir_all(source.join("章节"))?;
        fs::create_dir_all(&work)?;
        fs::write(
            source.join("章节/正文.md"),
            "\u{feff}# 往返测试 🐱\r\n![图片](../图.png)\r\n中文内容\r",
        )?;
        fs::write(source.join("备注.txt"), "纯文本\n第二行")?;
        fs::copy(
            "assets/platform/windows/png/makudon-shuttle-256.png",
            source.join("图.png"),
        )?;
        let plan = archive::scan_directory(&source, &cancel, &|_, _| {})?;
        let out = archive::pack(&plan, &work, &cancel, &|_, _| {})?;
        fs::write(
            root.join("pc-zip-path.txt"),
            out.path.to_string_lossy().as_bytes(),
        )?;
        println!("PC ZIP: {}", out.path.display());
    } else {
        let inv = archive::inspect(&root.join("makudon.zip"), &cancel, &|_, _| {})?;
        anyhow::ensure!(
            inv.documents == 2 && inv.images == 1 && inv.folders == 2,
            "跨实现库存不同"
        );
        let out = archive::extract(&inv, &root.join("输出"), &cancel, &|_, _| {})?;
        anyhow::ensure!(
            fs::read_to_string(out.path.join("章节/正文.md"))?
                == "# 往返测试 🐱\n![图片](../图.png)\n中文内容\n",
            "Makudon 正文规范化不一致"
        );
        anyhow::ensure!(
            fs::read(out.path.join("图.png"))? == fs::read(root.join("桌面文稿/图.png"))?,
            "图片内容不同"
        );
        anyhow::ensure!(out.path.join("空文件夹").is_dir(), "空文件夹丢失");
        println!("PASS: Makudon ZIP -> Shuttle, 2 texts, 1 image, 2 folders");
    }
    Ok(())
}
