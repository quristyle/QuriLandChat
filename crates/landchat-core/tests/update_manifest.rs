//! 운영 조각 고정 자료 — **사이트가 실제로 내놓는 바이트**로 파서를 박제한다.
//!
//! `fixtures/qurilandchat.manifest.json` 은 jsini.co.kr 에서 그대로 받아 둔 것이다
//! (Funeralv2 의 `landchat_manifest.py` 산출물). 저쪽이 칸 이름을 바꾸면 여기서
//! 먼저 깨진다 — 사용자가 「확인」을 눌렀을 때 조용히 실패하는 것보다 낫다.
//!
//! 네트워크를 타지 않는다. 조각을 새로 받아 바꾸는 것은 사람이 한다.

use landchat_core::update::{parse_manifest, plan, Plan, Target};

const LIVE: &str = include_str!("fixtures/qurilandchat.manifest.json");

#[test]
fn 운영_조각을_그대로_읽는다() {
    let assets = parse_manifest(LIVE).expect("운영 조각이 읽혀야 한다");
    assert_eq!(assets.len(), 3, "Windows 설치본·무설치·Linux 셋이다");

    for t in [
        Target::WindowsInstaller,
        Target::WindowsPortable,
        Target::LinuxTarGz,
    ] {
        let a = assets
            .iter()
            .find(|a| a.key == t.asset_key())
            .unwrap_or_else(|| panic!("{} 자산이 조각에 없다", t.asset_key()));
        assert!(a.url.starts_with("https://github.com/quristyle/QuriLandChat/releases/download/"));
        assert!(a.size > 0, "{}: 크기가 0", a.key);
        assert!(a.file_name.starts_with("QuriLandChat-"), "{}", a.file_name);
        assert!(!a.version.is_empty());
    }

    // 비-ASCII(한글) 가 깨지지 않는다 — 직접 쓴 파서라 여기서 확인한다.
    let win = assets.iter().find(|a| a.key == "qurilandchat-win").expect("설치본");
    assert!(win.title.contains("Windows"), "{}", win.title);
}

#[test]
fn 운영_조각_버전보다_낮으면_교체_판정이_선다() {
    let assets = parse_manifest(LIVE).expect("읽힌다");
    let live_ver = assets[0].version.clone();

    // 조각과 같은 판이면 최신이다.
    assert!(matches!(
        plan(&assets, &live_ver, Target::WindowsInstaller),
        Plan::UpToDate { .. }
    ));

    // 아주 낮은 판에서는 설치본·Linux 가 교체로, 무설치는 자료실로 간다.
    assert!(matches!(
        plan(&assets, "0.0.1", Target::WindowsInstaller),
        Plan::Upgrade { .. }
    ));
    assert!(matches!(
        plan(&assets, "0.0.1", Target::LinuxTarGz),
        Plan::Upgrade { .. }
    ));
    assert!(matches!(
        plan(&assets, "0.0.1", Target::WindowsPortable),
        Plan::Manual { .. }
    ));
}
