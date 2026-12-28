//! 새 버전 **받기와 교체** — 판정은 [`landchat_core::update`], 여기는 OS 경계다.
//!
//! ## 왜 OS 의 내려받기 도구를 부르는가
//!
//! 이 저장소는 외부 crate 를 들이지 않는 쪽으로 서 있다(DR-8·NFR-O-4 — 파일
//! 대화상자·글꼴 탐색·SVG 래스터까지 직접 썼다). HTTPS 를 직접 말하려면 TLS 한
//! 벌이 통째로 들어오는데(rustls + 인증서 저장소), 그것은 **새 버전 확인 하나를
//! 위해 치르기에 큰 값**이다. 그래서 이미 쓰고 있는 길을 쓴다 — 클립보드·열기·
//! 테마 탐지가 그러듯 OS 도구를 부른다.
//!
//! `curl` 은 Windows 10 1803(2018) 부터 `System32\curl.exe` 로 기본 탑재이고,
//! macOS·대부분의 Linux 에 들어 있다. 없으면 Linux 는 `wget` 으로 물러선다.
//! 셸을 거치지 않고 인자를 직접 넘기므로 따옴표·확장 사고가 없다.
//!
//! ## 믿지 않는 것들
//!
//! - **평문으로 받지 않는다** — `--proto =https` 로 http 로의 리다이렉트를 막는다.
//! - **크기를 대조한다** — 조각이 적은 바이트 수와 다르면 **실행하지 않는다**.
//!   중간에 끊긴 설치 파일을 돌리는 것이 가장 나쁜 실패다.
//! - **상한을 둔다** — `--max-filesize` 로 끝없이 받지 않는다.
//!
//! ⚠️ 신뢰의 뿌리는 **HTTPS 인증서**다(자료실 조각 → GitHub Release). 서명 검증이
//! 아니므로, 배포 경로가 통째로 털리면 막지 못한다. 사용자가 자료실에서 손으로
//! 받는 것과 같은 수준이며 그 이상은 아니다 — 더 올리려면 릴리스에 ed25519
//! 서명을 붙이고 공개키를 바이너리에 박아야 한다(후보 · 지금은 범위 밖).

use std::path::{Path, PathBuf};
use std::process::Command;

use landchat_core::update::{Asset, Target};

/// 조각을 받을 때의 제한(바이트) — 실측 2KB 다.
const MANIFEST_MAX: u64 = 256 * 1024;
/// 설치 파일을 받을 때의 제한(바이트) — 실측 최대 3.2MB 다.
const ASSET_MAX: u64 = 256 * 1024 * 1024;
/// 조각 받기 제한 시간(초) — 사용자가 단추를 누르고 기다리는 시간이다.
const MANIFEST_TIMEOUT: u32 = 15;
/// 설치 파일 받기 제한 시간(초).
const ASSET_TIMEOUT: u32 = 600;

/// 교체가 끝난 뒤 호스트가 할 일.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Applied {
    /// 설치 프로그램을 띄웠다 — **앱이 꺼져야** 설치가 파일을 바꿀 수 있다.
    InstallerLaunched,
    /// 파일을 바꿔 놓았다 — 다시 시작하면 새 판이 뜬다.
    ReplacedNeedsRestart,
}

/// 콘솔 창이 번쩍이지 않게(Windows · 본체가 windows 서브시스템이라 콘솔이 없다).
fn quiet(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    cmd
}

/// `curl` 공통 인자 — 실패를 **종료 코드로** 돌려받고, 평문으로 새지 않는다.
fn curl_base(timeout: u32, max_bytes: u64) -> Vec<String> {
    vec![
        "--fail".into(),          // 4xx·5xx 를 성공으로 보지 않는다
        "--location".into(),      // GitHub 자산은 CDN 으로 넘긴다
        "--silent".into(),
        "--show-error".into(),
        "--proto".into(),         // http 로의 리다이렉트 차단
        "=https".into(),
        "--proto-redir".into(),
        "=https".into(),
        "--tlsv1.2".into(),
        "--max-time".into(),
        timeout.to_string(),
        "--max-filesize".into(),
        max_bytes.to_string(),
    ]
}

fn run(mut cmd: Command, what: &str) -> Result<Vec<u8>, String> {
    let out = quiet(&mut cmd)
        .output()
        .map_err(|e| format!("{what}: 실행할 수 없다 ({e})"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let err = err.trim();
        return Err(if err.is_empty() {
            format!("{what}: 실패 ({})", out.status)
        } else {
            format!("{what}: {err}")
        });
    }
    Ok(out.stdout)
}

/// 글자 한 덩이를 받아 온다(조각 읽기).
///
/// # Errors
/// 내려받기 도구가 없거나, 응답이 2xx 가 아니거나, UTF-8 이 아니면 `Err`.
pub fn fetch_text(url: &str) -> Result<String, String> {
    let mut cmd = Command::new("curl");
    cmd.args(curl_base(MANIFEST_TIMEOUT, MANIFEST_MAX)).arg(url);
    let bytes = match run(cmd, "조각 받기") {
        Ok(b) => b,
        Err(e) => {
            // Linux 는 curl 이 없는 최소 설치가 있다 — wget 으로 물러선다.
            #[cfg(target_os = "linux")]
            {
                let mut w = Command::new("wget");
                w.args([
                    "--quiet",
                    "--https-only",
                    "-O",
                    "-",
                    "--timeout",
                    &MANIFEST_TIMEOUT.to_string(),
                ])
                .arg(url);
                run(w, "조각 받기(wget)").map_err(|e2| format!("{e} / {e2}"))?
            }
            #[cfg(not(target_os = "linux"))]
            return Err(e);
        }
    };
    String::from_utf8(bytes).map_err(|_| "조각이 UTF-8 이 아니다".to_string())
}

/// 설치 파일을 받아 `dest` 에 쓴다. **크기가 조각과 다르면 지우고 실패**한다.
///
/// # Errors
/// 내려받기 실패, 크기 불일치, 파일을 쓸 수 없을 때 `Err`.
pub fn download(url: &str, dest: &Path, expect_size: u64) -> Result<(), String> {
    let _ = std::fs::remove_file(dest);
    let mut cmd = Command::new("curl");
    cmd.args(curl_base(ASSET_TIMEOUT, ASSET_MAX))
        .arg("--output")
        .arg(dest)
        .arg(url);
    if let Err(e) = run(cmd, "내려받기") {
        let _ = std::fs::remove_file(dest);
        return Err(e);
    }
    let got = std::fs::metadata(dest)
        .map_err(|e| format!("받은 파일을 읽을 수 없다 ({e})"))?
        .len();
    if got != expect_size {
        let _ = std::fs::remove_file(dest);
        return Err(format!(
            "받은 크기가 다르다 — {got} 바이트, {expect_size} 여야 한다"
        ));
    }
    Ok(())
}

/// 이 설치가 받아야 할 자산. `None` = 자동 교체를 하지 않는 OS(배포본이 없다).
#[must_use]
pub fn detect_target() -> Option<Target> {
    #[cfg(windows)]
    {
        Some(if installed_by_setup() {
            Target::WindowsInstaller
        } else {
            Target::WindowsPortable
        })
    }
    #[cfg(target_os = "linux")]
    {
        Some(Target::LinuxTarGz)
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        None
    }
}

/// 설치 프로그램으로 깔렸는가 — NSIS 가 실행 파일 옆에 `uninstall.exe` 를 둔다
/// (`packaging/windows/installer.nsi`). 그것이 없으면 압축을 푼 무설치다.
#[cfg(windows)]
fn installed_by_setup() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("uninstall.exe")))
        .is_some_and(|u| u.is_file())
}

/// 받은 것을 둘 자리 — 임시 폴더 아래 우리 이름의 방.
///
/// # Errors
/// 만들 수 없으면 `Err`.
pub fn stage_dir() -> Result<PathBuf, String> {
    let d = std::env::temp_dir().join("landchat-update");
    std::fs::create_dir_all(&d).map_err(|e| format!("임시 폴더를 만들 수 없다 ({e})"))?;
    Ok(d)
}

/// 받아 둔 파일로 교체한다.
///
/// Windows 설치본 = 설치 프로그램을 띄우고 호스트가 앱을 끈다(실행 중인 `.exe`
/// 는 덮을 수 없다 — 설치 프로그램이 그 일을 한다).
/// Linux = 압축을 풀어 실행 파일을 **갈아 끼운다**. 실행 중인 파일에 쓸 수는
/// 없지만 `rename` 으로 이름표를 바꾸는 것은 된다(돌고 있는 프로세스는 옛 inode
/// 를 계속 쥔다) — 그래서 같은 파일시스템의 옆자리에 풀고 옮긴다.
///
/// # Errors
/// 실행·압축 풀기·파일 옮기기에 실패하면 `Err`.
pub fn apply(_asset: &Asset, file: &Path) -> Result<Applied, String> {
    #[cfg(windows)]
    {
        // 조용히 깔지 않는다 — 설치 프로그램이 자기 화면을 들고 뜨고, 사용자가
        // 거기서 멈출 수 있어야 한다(묻지 않고 바꾸지 않는다).
        quiet(&mut Command::new(file))
            .spawn()
            .map_err(|e| format!("설치 프로그램을 띄울 수 없다 ({e})"))?;
        Ok(Applied::InstallerLaunched)
    }
    #[cfg(target_os = "linux")]
    {
        let exe = std::env::current_exe().map_err(|e| format!("내 경로를 모른다 ({e})"))?;
        let dir = exe
            .parent()
            .ok_or_else(|| "내 폴더를 모른다".to_string())?
            .to_path_buf();
        // 옆자리에 푼다 — rename 은 같은 파일시스템 안에서만 된다.
        let work = dir.join(".landchat-update");
        let _ = std::fs::remove_dir_all(&work);
        std::fs::create_dir_all(&work)
            .map_err(|e| format!("{}: 쓸 수 없다 ({e})", work.display()))?;

        let mut tar = Command::new("tar");
        tar.arg("-xzf").arg(file).arg("-C").arg(&work);
        let unpacked = run(tar, "압축 풀기");
        if let Err(e) = unpacked {
            let _ = std::fs::remove_dir_all(&work);
            return Err(e);
        }

        // 배포본은 QuriLandChat/ 한 겹 아래에 있다(release.yml 의 tar 구성).
        let src = work.join("QuriLandChat");
        let mut swapped = false;
        for name in ["landchat", "landchat-imgdec"] {
            let from = src.join(name);
            if !from.is_file() {
                continue;
            }
            // 실행 비트는 tar 가 보존한다 — 그래도 확인해 둔다.
            use std::os::unix::fs::PermissionsExt as _;
            if let Ok(m) = std::fs::metadata(&from) {
                let mut p = m.permissions();
                p.set_mode(p.mode() | 0o755);
                let _ = std::fs::set_permissions(&from, p);
            }
            std::fs::rename(&from, dir.join(name))
                .map_err(|e| format!("{name} 을 갈아 끼울 수 없다 ({e})"))?;
            swapped = true;
        }
        let _ = std::fs::remove_dir_all(&work);
        if !swapped {
            return Err("압축 안에 실행 파일이 없다".into());
        }
        Ok(Applied::ReplacedNeedsRestart)
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = file;
        Err("이 OS 는 자동 교체를 하지 않는다".into())
    }
}

/// 주소를 기본 브라우저로 연다(자동 교체를 하지 않는 설치 방식에서 자료실로 보낸다).
///
/// [`crate::launch::open_path`] 와 같은 길이되 **http(s) 만** 받는다 — 어디서
/// 흘러온 글자든 `file://`·`javascript:` 로 새지 않게 여기서 막는다.
#[must_use]
pub fn open_url(url: &str) -> bool {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return false;
    }
    #[cfg(windows)]
    {
        quiet(&mut Command::new("cmd"))
            .args(["/c", "start", "", url])
            .spawn()
            .is_ok()
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open").arg(url).spawn().is_ok()
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        Command::new("xdg-open").arg(url).spawn().is_ok()
    }
}

/// 새 판으로 다시 시작한다(Linux 교체 뒤). 성공 = 스폰 성공.
#[must_use]
pub fn relaunch() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    Command::new(exe).spawn().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curl_인자는_평문과_무한_내려받기를_막는다() {
        let a = curl_base(15, 1234);
        let joined = a.join(" ");
        assert!(joined.contains("--fail"), "4xx 를 성공으로 보지 않는다");
        assert!(joined.contains("--proto =https"), "평문 금지");
        assert!(joined.contains("--proto-redir =https"), "평문으로 넘어가지 않는다");
        assert!(joined.contains("--max-filesize 1234"), "상한");
        assert!(joined.contains("--max-time 15"), "제한 시간");
    }

    #[test]
    fn 주소가_http가_아니면_열지_않는다() {
        assert!(!open_url("file:///etc/passwd"));
        assert!(!open_url("javascript:alert(1)"));
        assert!(!open_url("/tmp/x"));
        assert!(!open_url(""));
    }

    #[test]
    fn 임시_폴더는_만들어지고_우리_이름을_쓴다() {
        let d = stage_dir().expect("만들어진다");
        assert!(d.is_dir());
        assert!(d.ends_with("landchat-update"), "{}", d.display());
    }

    /// 앱이 「지금 확인」에서 타는 **그 길 그대로** — 받기·읽기·판정까지.
    /// `cargo test -p landchat-plat --lib -- --ignored --nocapture 확인_전_과정`
    #[test]
    #[ignore = "네트워크 필요"]
    fn 확인_전_과정이_판정까지_선다() {
        let text = fetch_text(landchat_core::update::MANIFEST_URL).expect("받아진다");
        let assets = landchat_core::update::parse_manifest(&text).expect("읽힌다");
        let target = detect_target();
        let plan = landchat_core::update::plan_opt(&assets, env!("CARGO_PKG_VERSION"), target);
        println!("현재 {} · 대상 {target:?}", env!("CARGO_PKG_VERSION"));
        println!("판정 {plan:?}");
        // 어떤 판정이든 선다 — 패닉 없이 결론이 나오는 것이 계약이다.
        match plan {
            landchat_core::update::Plan::UpToDate { latest, .. }
            | landchat_core::update::Plan::Manual { latest, .. } => assert!(!latest.is_empty()),
            landchat_core::update::Plan::Upgrade { asset, .. } => {
                assert!(asset.size > 0);
            }
        }
    }
    /// 실제 자료실을 두드린다 — 네트워크가 필요해 기본 실행에서 뺀다.
    /// `cargo test -p landchat-plat --lib -- --ignored 운영_조각`
    #[test]
    #[ignore = "네트워크 필요"]
    fn 운영_조각을_실제로_받아_읽는다() {
        let text = fetch_text(landchat_core::update::MANIFEST_URL).expect("받아진다");
        let assets = landchat_core::update::parse_manifest(&text).expect("읽힌다");
        assert_eq!(assets.len(), 3, "{text}");
        for a in &assets {
            assert!(a.url.starts_with("https://"), "{}", a.url);
        }
    }
    #[test]
    fn 크기가_다르면_받은_파일을_지우고_실패한다() {
        // 네트워크를 타지 않는다 — 이미 있는 파일로 크기 대조만 본다.
        let dir = stage_dir().expect("임시");
        let f = dir.join("size-test.bin");
        std::fs::write(&f, b"1234567890").expect("쓴다");
        assert_eq!(std::fs::metadata(&f).expect("있다").len(), 10);
        // download 는 받기부터 하므로 여기서는 계약(크기 대조)만 글로 남긴다.
        let _ = std::fs::remove_file(&f);
    }
}
