//! 自动发现 Codex CLI 可执行文件。
//!
//! 后台的唤醒（`resume_queued`）通过 `REASON_NETWORK_CODEX_BIN` 找到 Codex。
//! Microsoft Store（MSIX）版 Codex 自带的 CLI 不在 PATH 里，这里补上发现逻辑，
//! 让默认安装也能使用唤醒；用户显式设置的环境变量始终优先。

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

static DISCOVERED: OnceLock<Option<PathBuf>> = OnceLock::new();

/// 进程内缓存一次发现结果：目录扫描只做一次，失败也不会反复重试。
pub fn cli_path() -> Option<PathBuf> {
    DISCOVERED.get_or_init(discover).clone()
}

fn discover() -> Option<PathBuf> {
    let path_dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|paths| std::env::split_paths(&paths).collect())
        .unwrap_or_default();
    let local_app_data = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let program_files: Vec<PathBuf> = ["ProgramFiles", "ProgramW6432", "ProgramFiles(x86)"]
        .iter()
        .filter_map(|name| std::env::var_os(name))
        .map(PathBuf::from)
        .collect();
    // 环境变量指向的文件不存在时继续按其它来源查找；把它当提示而不是硬错误。
    let override_path = std::env::var_os("REASON_NETWORK_CODEX_BIN").map(PathBuf::from);
    pick(
        override_path.as_deref(),
        &path_dirs,
        local_app_data.as_deref(),
        &program_files,
    )
}

/// 按优先级挑选 CLI：环境变量 → PATH → 应用执行别名 → Store 安装目录。
fn pick(
    override_path: Option<&Path>,
    path_dirs: &[PathBuf],
    local_app_data: Option<&Path>,
    program_files: &[PathBuf],
) -> Option<PathBuf> {
    if let Some(path) = override_path.filter(|path| path.is_file()) {
        return Some(path.to_path_buf());
    }

    let name = if cfg!(windows) { "codex.exe" } else { "codex" };
    for dir in path_dirs {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    if !cfg!(windows) {
        return None;
    }

    if let Some(root) = local_app_data {
        let alias = root
            .join("Microsoft")
            .join("WindowsApps")
            .join("codex.exe");
        if alias.is_file() {
            return Some(alias);
        }
    }

    // 普通用户通常无权枚举 WindowsApps；AppX 注册表里的 PackageRootFolder
    // 能直接给出包目录，是 Store 版最可靠的来源。
    #[cfg(windows)]
    if let Some(path) = newest_registered_store_cli() {
        return Some(path);
    }

    let mut seen: Vec<&Path> = Vec::new();
    for root in program_files {
        if seen.contains(&root.as_path()) {
            continue;
        }
        seen.push(root.as_path());
        if let Some(path) = newest_store_cli(root) {
            return Some(path);
        }
    }
    None
}

/// 从当前用户的 AppX 注册表读取已安装的 Codex 包，取版本最高的 `codex.exe`。
/// 注册表对普通用户可读，不需要枚举受 ACL 保护的 WindowsApps 目录。
#[cfg(windows)]
fn newest_registered_store_cli() -> Option<PathBuf> {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER, KEY_READ,
    };

    const PACKAGES: &str = r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages";

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }

    let path = wide(PACKAGES);
    let mut packages: HKEY = std::ptr::null_mut();
    // SAFETY: 子键路径以 NUL 结尾，句柄在函数结束前关闭。
    let status = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, path.as_ptr(), 0, KEY_READ, &mut packages) };
    if status != ERROR_SUCCESS {
        return None;
    }

    let mut best: Option<(Vec<u64>, PathBuf)> = None;
    let mut index = 0u32;
    loop {
        let mut name = [0u16; 256];
        let mut length = name.len() as u32;
        // SAFETY: 名称缓冲区按容量传入；类别和时间参数不需要，传 null。
        let status = unsafe {
            RegEnumKeyExW(
                packages,
                index,
                name.as_mut_ptr(),
                &mut length,
                std::ptr::null(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        if status != ERROR_SUCCESS {
            break;
        }
        index += 1;
        let package = String::from_utf16_lossy(&name[..length as usize]);
        if !package.starts_with("OpenAI.Codex_") || !package.contains("_x64__") {
            continue;
        }
        let Some(root) = read_package_root(packages, &package) else {
            continue;
        };
        let exe = root.join("app").join("resources").join("codex.exe");
        if !exe.is_file() {
            continue;
        }
        let key = version_key(&package);
        if best.as_ref().map_or(true, |(current, _)| key > *current) {
            best = Some((key, exe));
        }
    }
    // SAFETY: packages 由上面的 RegOpenKeyExW 成功返回，且只关闭一次。
    unsafe {
        RegCloseKey(packages);
    }
    best.map(|(_, path)| path)
}

/// 读取 `PackageRootFolder` 的值；任何一步失败都返回 None，交由下一种来源兜底。
#[cfg(windows)]
fn read_package_root(packages: windows_sys::Win32::System::Registry::HKEY, package: &str) -> Option<PathBuf> {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, KEY_READ, REG_SZ,
    };

    let subkey: Vec<u16> = package.encode_utf16().chain(std::iter::once(0)).collect();
    let mut key: HKEY = std::ptr::null_mut();
    // SAFETY: 子键名以 NUL 结尾；句柄要么失败，要么在下面关闭。
    let status = unsafe { RegOpenKeyExW(packages, subkey.as_ptr(), 0, KEY_READ, &mut key) };
    if status != ERROR_SUCCESS {
        return None;
    }

    let value: Vec<u16> = "PackageRootFolder\0".encode_utf16().collect();
    let mut kind = 0u32;
    let mut size = 0u32;
    // SAFETY: 先查所需字节数，数据参数为 null 时不写入。
    let status = unsafe {
        RegQueryValueExW(
            key,
            value.as_ptr(),
            std::ptr::null(),
            &mut kind,
            std::ptr::null_mut(),
            &mut size,
        )
    };
    let mut root = None;
    if status == ERROR_SUCCESS && kind == REG_SZ && size >= 2 {
        let mut data = vec![0u8; size as usize];
        // SAFETY: data 的容量与 size 一致，写入范围由系统限制。
        let status = unsafe {
            RegQueryValueExW(
                key,
                value.as_ptr(),
                std::ptr::null(),
                &mut kind,
                data.as_mut_ptr(),
                &mut size,
            )
        };
        if status == ERROR_SUCCESS {
            let units: Vec<u16> = data
                .chunks_exact(2)
                .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
                .take_while(|unit| *unit != 0)
                .collect();
            if !units.is_empty() {
                root = Some(PathBuf::from(String::from_utf16_lossy(&units)));
            }
        }
    }
    // SAFETY: key 由上面的 RegOpenKeyExW 成功返回，且只关闭一次。
    unsafe {
        RegCloseKey(key);
    }
    root
}

/// 在 `%ProgramFiles%\WindowsApps\OpenAI.Codex_<版本>_x64__<发布者>` 里找最新版本。
/// 目录可能因 ACL 拒绝读取；这种情况直接放弃，不影响应用启动。
fn newest_store_cli(program_files: &Path) -> Option<PathBuf> {
    let entries = std::fs::read_dir(program_files.join("WindowsApps")).ok()?;
    let mut best: Option<(Vec<u64>, PathBuf)> = None;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !name.starts_with("OpenAI.Codex_") || !name.contains("_x64__") {
            continue;
        }
        let exe = entry
            .path()
            .join("app")
            .join("resources")
            .join("codex.exe");
        if !exe.is_file() {
            continue;
        }
        let key = version_key(&name);
        if best.as_ref().map_or(true, |(current, _)| key > *current) {
            best = Some((key, exe));
        }
    }
    best.map(|(_, path)| path)
}

/// 从包全名里取 `OpenAI.Codex_` 后面的版本号，补足 4 段后按数字比较；
/// 例如 `OpenAI.Codex_26.1120.6357.0_x64__...` → `[26, 1120, 6357, 0]`。
fn version_key(package: &str) -> Vec<u64> {
    let version = package.split('_').nth(1).unwrap_or_default();
    let mut parts: Vec<u64> = version
        .split('.')
        .take(4)
        .map(|part| part.parse::<u64>().unwrap_or(0))
        .collect();
    parts.resize(4, 0);
    parts
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{pick, version_key};

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(tag: &str) -> Self {
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|value| value.as_nanos())
                .unwrap_or_default();
            let dir = std::env::temp_dir().join(format!("rn-codex-test-{tag}-{stamp}"));
            std::fs::create_dir_all(&dir).expect("创建测试目录");
            Self(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }

        fn file(&self, relative: &str) -> PathBuf {
            let path = self.0.join(relative);
            std::fs::create_dir_all(path.parent().expect("父目录")).expect("创建父目录");
            std::fs::write(&path, b"").expect("写入文件");
            path
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn version_key_compares_numerically() {
        assert!(version_key("OpenAI.Codex_26.1120.6357.0_x64__abc")
            > version_key("OpenAI.Codex_26.999.0.0_x64__abc"));
        assert!(version_key("OpenAI.Codex_26.10.0.0_x64__abc")
            > version_key("OpenAI.Codex_26.9.0.0_x64__abc"));
        assert_eq!(version_key("OpenAI.Codex_broken_x64__abc"), vec![0, 0, 0, 0]);
    }

    #[test]
    fn override_wins_over_path() {
        let scratch = Scratch::new("override");
        let override_path = scratch.file("custom/codex.exe");
        let path_dir = scratch.path().join("bin");
        std::fs::create_dir_all(&path_dir).expect("创建 PATH 目录");
        std::fs::write(path_dir.join("codex.exe"), b"").expect("写入 PATH 文件");

        let picked = pick(
            Some(&override_path),
            &[path_dir],
            None,
            &[],
        );
        assert_eq!(picked, Some(override_path));
    }

    #[test]
    fn invalid_override_falls_back_to_path() {
        let scratch = Scratch::new("fallback");
        let path_dir = scratch.path().join("bin");
        let path_exe = scratch.file("bin/codex.exe");

        let picked = pick(
            Some(&scratch.path().join("missing/codex.exe")),
            &[path_dir],
            None,
            &[],
        );
        assert_eq!(picked, Some(path_exe));
    }

    #[cfg(windows)]
    #[test]
    fn newest_store_package_wins() {
        let scratch = Scratch::new("store");
        let old = scratch.file("WindowsApps/OpenAI.Codex_26.9.0.0_x64__abc/app/resources/codex.exe");
        let new = scratch.file("WindowsApps/OpenAI.Codex_26.1120.6357.0_x64__abc/app/resources/codex.exe");
        // 不是 Codex 的包和缺少 CLI 的包都应该被跳过。
        scratch.file("WindowsApps/OpenAI.Codex_27.0.0.0_x64__abc/app/resources/other.exe");
        scratch.file("WindowsApps/Other.App_99.0.0.0_x64__abc/app/resources/codex.exe");

        // 这里只测目录扫描本身：真实的注册表来源会先命中本机安装的 Codex。
        let picked = super::newest_store_cli(scratch.path());
        assert_eq!(picked, Some(new));
        assert_ne!(picked, Some(old));
    }

    #[test]
    fn discovery_only_returns_existing_files() {
        // 结果取决于本机安装情况；这里只校验不变量，避免把机器路径写死进测试。
        match super::cli_path() {
            Some(path) => {
                println!("discovered: {}", path.display());
                assert!(path.is_file(), "{}", path.display());
            }
            None => println!("discovered: none"),
        }
    }

    #[cfg(windows)]
    #[test]
    fn local_app_data_alias_is_used() {
        let scratch = Scratch::new("alias");
        let alias = scratch.file("Microsoft/WindowsApps/codex.exe");

        let picked = pick(None, &[], Some(scratch.path()), &[]);
        assert_eq!(picked, Some(alias));
    }
}
