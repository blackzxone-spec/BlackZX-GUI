use std::{env, path::PathBuf};
pub fn dir() -> PathBuf {
    env::current_exe().unwrap().parent().unwrap().to_owned()
}
pub fn runtime() -> Option<PathBuf> {
    Some(
        PathBuf::from(env::var_os("XDG_RUNTIME_DIR")?)
            .join("hypr")
            .join(env::var_os("HYPRLAND_INSTANCE_SIGNATURE")?),
    )
}
pub fn photo(i: u64) -> PathBuf {
    let p = dir().join(format!("{i}.img"));
    if p.exists() {
        p
    } else {
        dir().join(format!("{i}.png"))
    }
}
pub fn video(i: u64) -> PathBuf {
    dir().join(format!("{i}.video"))
}
pub fn animated(path: &std::path::Path) -> bool {
    matches!(
        path.extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "mp4" | "m4v" | "mov" | "webm" | "mkv" | "avi" | "gif"
    )
}
pub fn player() -> bool {
    env::var_os("PATH")
        .is_some_and(|paths| env::split_paths(&paths).any(|p| p.join("mpvpaper").is_file()))
}
pub fn poster(src: &std::path::Path, dest: &std::path::Path) -> bool {
    std::process::Command::new("ffmpeg")
        .args([
            "-nostdin",
            "-loglevel",
            "error",
            "-y",
            "-protocol_whitelist",
            "file",
            "-format_whitelist",
            "mov,matroska,webm,avi,gif",
            "-i",
        ])
        .arg(src)
        .args([
            "-an",
            "-frames:v",
            "1",
            "-vf",
            "scale=960:540:force_original_aspect_ratio=decrease",
            "-c:v",
            "png",
            "-f",
            "image2",
            "-update",
            "1",
        ])
        .arg(dest)
        .status()
        .is_ok_and(|s| s.success())
        && dest.is_file()
}
#[test]
fn formats() {
    for s in [
        "a.MP4", "a.m4v", "a.MOV", "a.webm", "a.mkv", "a.avi", "a.gif",
    ] {
        assert!(animated(s.as_ref()))
    }
    assert!(!animated("a.png".as_ref()))
}
