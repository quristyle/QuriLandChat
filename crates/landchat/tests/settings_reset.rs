//! 설정 초기화 원천 점검(08-15 사용자 요청 "기본값 초기화에서도 정상 초기화").
//!
//! 초기화(do_reset_settings)는 레지스트리 항목의 **기본값 쌍 전체**를 돌린다 —
//! `e.key` 하나만 돌던 시절 값 키가 여럿인 항목(FontSection = family+size)의
//! 짝 키가 새던 회귀를 박제한다. 기본값 정책(사용자 확정)도 여기서 고정한다.

use landchat_ui::settings::{registry, SettingKind, SettingsState};

/// 초기화가 도는 것과 같은 (키, 기본값) 전개.
fn reset_pairs() -> Vec<(&'static str, String)> {
    registry()
        .iter()
        .filter(|e| !matches!(e.kind, SettingKind::Action { .. }))
        .flat_map(landchat_ui::settings::Entry::default_values)
        .collect()
}

#[test]
fn reset_covers_every_value_key_of_every_entry() {
    let pairs = reset_pairs();
    let keys: Vec<&str> = pairs.iter().map(|(k, _)| *k).collect();
    // ★ 값 키가 여럿인 항목의 짝 키 — e.key만 돌면 여기서 샌다(실제로 샜던 회귀).
    assert!(keys.contains(&"font.base.family"));
    assert!(keys.contains(&"font.base.size"), "FontSection 짝 키(size)");
    // 시드(with_defaults)와 초기화가 같은 원천을 쓴다 — 어긋나면 초기화 ≠ 첫 실행.
    let seeded = SettingsState::with_defaults();
    for (k, d) in &pairs {
        assert_eq!(seeded.get(k), d, "{k}: 시드와 초기화 기본값이 다르다");
    }
}

#[test]
fn confirmed_defaults_hold() {
    let d = SettingsState::with_defaults();
    // M3-2d 사용자 재확정(12-28) — 3-OS 공통 기본 켬(X = 트레이로 내려감).
    assert_eq!(d.get("ui.close_to_tray"), "on");
    // 일반-시스템 기본(12-28 사용자 확정) — 컨트롤 크기 "작게" · 툴바 아이콘 16x16.
    assert_eq!(d.get("ui.control_size"), "s");
    assert_eq!(d.get("ui.toolbar_size"), "16");
    // 시스템 시작 시 자동 실행(08-20 사용자 확정) — 3-OS 공통 **기본 켬**(옵트아웃).
    assert_eq!(d.get("app.autostart"), "on");
    // 프로필 공개 = 기본 비노출(DR-22 옵트인).
    for k in ["profile.share.basic", "profile.share.email"] {
        assert_eq!(d.get(k), "on", "{k}");
    }
    assert_eq!(d.get("profile.share.phone"), "off");
    // 세션 배지 실루엣(M3-19) — 기본 켬.
    assert_eq!(d.get("ui.link_badge_shape"), "on");
    // 목록 정렬 기본(08-15 사용자 확정) — 최근 대화 우선.
    assert_eq!(d.get("ui.list_sort"), "chat");
    // 알림(M3-8) — 표시는 기본 켬 · 본문 미리보기는 기본 끔(화면 공유 안전 — FR-S-42 결).
    assert_eq!(d.get("notify.enabled"), "on");
    assert_eq!(d.get("notify.preview"), "off");
    // 알림 강도(M3-8 잔여 · 11-06) — 소리 기본 켬 · 일반 등급 토스트 기본 켬(종전 동작 유지).
    assert_eq!(d.get("notify.sound"), "on");
    assert_eq!(d.get("notify.normal_toast"), "on");
    // 휠 관성(M3-1b ① · 11-06) — 기본 켬.
    assert_eq!(d.get("ui.wheel_smooth"), "on");
    // 창 투명도(기본 0% — 불투명).
    assert_eq!(d.get("window.transparency"), "0");
    assert_eq!(d.get("window.transparency_blur"), "0");
    assert_eq!(d.get("window.dialog_keeps_active"), "on");
    assert_eq!(d.get("window.blur_grace_ms"), "150");
}

/// 새 버전 항목 셋(12-29) — 화면은 레지스트리로 그려지므로 **여기 있으면 뜬다**.
#[test]
fn 새_버전_항목이_레지스트리에_있고_자동확인은_기본_꺼짐이다() {
    let keys: Vec<&str> = registry().iter().map(|e| e.key).collect();
    for k in ["app.update.check", "app.update.auto", "app.update.apply"] {
        assert!(keys.contains(&k), "{k} 가 설정 레지스트리에 없다");
    }

    // 확인·교체는 값이 아니라 행위다 — 초기화가 값으로 돌리면 안 된다.
    for k in ["app.update.check", "app.update.apply"] {
        let e = registry().iter().find(|e| e.key == k).expect(k);
        assert!(
            matches!(e.kind, SettingKind::Action { .. }),
            "{k} 는 Action 이어야 한다"
        );
        assert!(e.default_values().is_empty(), "{k} 는 값을 갖지 않는다");
    }

    // 폐쇄망 기본값(README·DR-1) — 켜지 않으면 바깥으로 나가지 않는다.
    let d = SettingsState::with_defaults();
    assert_eq!(d.get("app.update.auto"), "off");
}
