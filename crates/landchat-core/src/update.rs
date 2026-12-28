//! 새 버전 확인 — **판정만** 한다(네트워크·파일 교체는 `landchat-plat`).
//!
//! 소개 사이트가 이미 배포 조각을 내놓는다:
//!
//! ```text
//! https://jsini.co.kr/downloads/qurilandchat.manifest.json
//! ```
//!
//! 그 조각은 배포할 때 GitHub 릴리스에서 만들어진다(Funeralv2 의
//! `landchat_manifest.py`). **버전·받을 곳·크기가 한 파일에 있고 OS 별로 갈려** 있어
//! 여기서는 그것만 읽으면 된다. GitHub API 를 직접 두드리지 않는 이유 = 토큰 없는
//! 호출에 시간당 횟수 제한이 있고, 자료실이 이미 우리 배포의 정본이다.
//!
//! ## 왜 여기(의존 0 크레이트)인가
//!
//! 판정은 전부 순수 함수다 — 조각 글자 → 자산 목록, 두 버전 → 더 새것인가,
//! 이 OS·설치 방식 → 받을 자산 하나. 네트워크가 없으므로 시험이 쉽고, 실제로
//! 틀리기 쉬운 곳(버전 비교·조각 파싱)이 전부 이 파일 안에 있다.

/// 조각이 놓인 곳. 사이트가 CORS 없이 그대로 내놓는 정적 파일이다.
pub const MANIFEST_URL: &str = "https://jsini.co.kr/downloads/qurilandchat.manifest.json";

/// 사람이 직접 받으러 갈 곳(교체를 할 수 없는 설치 방식에서 연다).
pub const DOWNLOADS_URL: &str = "https://jsini.co.kr/ko/downloads";

/// 조각 한 줄 = 내려받을 수 있는 파일 하나.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asset {
    /// 조각이 들고 온 안정 키(`qurilandchat-win` 등) — 고르는 기준이다.
    pub key: String,
    /// 태그에서 `v` 를 뗀 값(`0.10.5`).
    pub version: String,
    /// 받을 절대 주소(GitHub Release).
    pub url: String,
    /// 받을 파일 이름.
    pub file_name: String,
    /// 바이트 수. 받은 뒤 대조해 **중간에 끊긴 파일을 실행하지 않는다**.
    pub size: u64,
    /// 화면에 보일 이름.
    pub title: String,
}

/// 이 설치가 어떤 자산을 받아야 하는가.
///
/// Windows 는 **설치본과 무설치가 갈린다** — 설치본은 받은 설치 프로그램을 실행하면
/// 그만이지만, 무설치 사용자에게 설치 프로그램을 돌리면 묻지도 않고 설치본으로
/// 바꿔 버리는 셈이다. 그래서 무설치는 교체하지 않고 자료실을 연다(아래 [`Plan`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// Windows 설치본 — NSIS 설치 프로그램(`.exe`).
    WindowsInstaller,
    /// Windows 무설치 — 압축본(`.zip`). 자동 교체 대상이 아니다.
    WindowsPortable,
    /// Linux x64 — `.tar.gz`.
    LinuxTarGz,
}

impl Target {
    /// 그 대상이 받아야 할 조각 키.
    #[must_use]
    pub fn asset_key(self) -> &'static str {
        match self {
            Self::WindowsInstaller => "qurilandchat-win",
            Self::WindowsPortable => "qurilandchat-win-zip",
            Self::LinuxTarGz => "qurilandchat-linux",
        }
    }
}

/// 확인 결과 — 화면과 다음 행동이 이것만 보고 갈린다.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Plan {
    /// 이미 최신(또는 내가 더 새것 — 개발 빌드).
    UpToDate { current: String, latest: String },
    /// 새 버전이 있고 **받아서 교체할 수 있다**.
    Upgrade { current: String, asset: Asset },
    /// 새 버전은 있는데 이 설치 방식은 자동 교체를 하지 않는다 — 자료실을 연다.
    Manual { current: String, latest: String },
}

/// 점으로 끊어 숫자로 읽는다. 숫자가 아닌 꼬리(`0.11.0-rc1`)는 **버린다** —
/// 비교에 쓰는 것은 앞의 숫자뿐이고, 꼬리까지 견주기 시작하면 규칙이 끝없이 는다.
/// 자리 수가 달라도 짧은 쪽을 0 으로 메워 비교한다(`0.11` < `0.11.1`).
fn parts(v: &str) -> Vec<u64> {
    v.trim()
        .trim_start_matches('v')
        .split('.')
        .map(|seg| {
            let digits: String = seg.chars().take_while(char::is_ascii_digit).collect();
            digits.parse().unwrap_or(0)
        })
        .collect()
}

/// `latest` 가 `current` 보다 새것인가.
#[must_use]
pub fn is_newer(latest: &str, current: &str) -> bool {
    let (a, b) = (parts(latest), parts(current));
    let n = a.len().max(b.len());
    for i in 0..n {
        let (x, y) = (a.get(i).copied().unwrap_or(0), b.get(i).copied().unwrap_or(0));
        if x != y {
            return x > y;
        }
    }
    false
}

// ---------------------------------------------------------------------------
// 조각 읽기
// ---------------------------------------------------------------------------
//
// 조각은 **우리가 만든 파일**이고 모양이 고정이다 — 객체의 배열이고, 값은 글자
// 아니면 정수이며, 중첩이 없다. 그래서 일반 JSON 파서를 들이지 않고 그 모양만
// 읽는다(이 크레이트는 의존 0 이다).
//
// ⚠ 그래도 **믿고 읽지는 않는다**. 조각은 네트워크에서 온 바이트다 — 길이·깊이를
// 제한하고, 모르는 열쇠는 건너뛰고, 빠진 칸이 있으면 그 줄을 버린다.

/// 조각 글자의 상한(방어) — 조각 하나는 실측 2KB 안쪽이다.
const MAX_MANIFEST: usize = 64 * 1024;
/// 줄 수 상한(방어).
const MAX_ITEMS: usize = 32;

struct Scan<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> Scan<'a> {
    fn ws(&mut self) {
        while self.i < self.b.len() && self.b[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
    }

    fn eat(&mut self, c: u8) -> bool {
        self.ws();
        if self.i < self.b.len() && self.b[self.i] == c {
            self.i += 1;
            return true;
        }
        false
    }

    fn peek(&mut self) -> Option<u8> {
        self.ws();
        self.b.get(self.i).copied()
    }

    /// `"…"` 한 토막. `\" \\ \/ \n \r \t \uXXXX` 만 푼다(조각이 쓰는 전부).
    fn string(&mut self) -> Result<String, String> {
        if !self.eat(b'"') {
            return Err("문자열이 아니다".into());
        }
        let mut out = String::new();
        while self.i < self.b.len() {
            let c = self.b[self.i];
            self.i += 1;
            match c {
                b'"' => return Ok(out),
                b'\\' => {
                    let e = *self.b.get(self.i).ok_or("escape 가 끊겼다")?;
                    self.i += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'b' | b'f' => {}
                        b'u' => {
                            let hex = self
                                .b
                                .get(self.i..self.i + 4)
                                .ok_or("\\u 가 끊겼다")?
                                .to_vec();
                            self.i += 4;
                            let s = std::str::from_utf8(&hex).map_err(|_| "\\u 가 깨졌다")?;
                            let n = u32::from_str_radix(s, 16).map_err(|_| "\\u 가 숫자가 아니다")?;
                            // 서러게이트 쌍은 조각에 나오지 않는다 — 대체 문자로 둔다.
                            out.push(char::from_u32(n).unwrap_or('\u{FFFD}'));
                        }
                        _ => return Err("모르는 escape".into()),
                    }
                }
                c if c < 0x80 => out.push(c as char),
                c => {
                    // 여러 바이트 글자 — 선행 바이트가 말하는 길이만큼 한 번에 담는다.
                    // 한 바이트씩 char 로 바꾸면 한글이 깨진다(조각의 title 이 한글이다).
                    let start = self.i - 1;
                    let end = (start + utf8_len(c)).min(self.b.len());
                    out.push_str(
                        std::str::from_utf8(&self.b[start..end])
                            .map_err(|_| "UTF-8 이 아니다")?,
                    );
                    self.i = end;
                }
            }
        }
        Err("문자열이 닫히지 않았다".into())
    }

    /// 정수 한 토막(조각의 `size` 뿐 — 소수·지수는 쓰지 않는다).
    fn number(&mut self) -> Result<u64, String> {
        self.ws();
        let start = self.i;
        while self.i < self.b.len() && self.b[self.i].is_ascii_digit() {
            self.i += 1;
        }
        if start == self.i {
            return Err("숫자가 아니다".into());
        }
        std::str::from_utf8(&self.b[start..self.i])
            .map_err(|_| "숫자가 깨졌다".to_string())?
            .parse()
            .map_err(|_| "숫자가 너무 크다".to_string())
    }

    /// 열쇠 하나의 값을 건너뛴다(모르는 열쇠 — 조각이 늘어도 깨지지 않게).
    fn skip_value(&mut self) -> Result<(), String> {
        match self.peek().ok_or("값이 없다")? {
            b'"' => {
                self.string()?;
            }
            b'0'..=b'9' => {
                self.number()?;
            }
            b't' | b'f' | b'n' => {
                while self.i < self.b.len() && self.b[self.i].is_ascii_alphabetic() {
                    self.i += 1;
                }
            }
            _ => return Err("중첩은 읽지 않는다".into()),
        }
        Ok(())
    }
}

/// 선행 바이트가 말하는 UTF-8 글자 길이.
fn utf8_len(b: u8) -> usize {
    match b {
        0xF0..=0xF7 => 4,
        0xE0..=0xEF => 3,
        0xC0..=0xDF => 2,
        _ => 1,
    }
}

/// 조각 글자 → 자산 목록. 모양이 아니면 `Err`, 칸이 빠진 줄은 **조용히 버린다**
/// (한 줄이 모자라다고 나머지 OS 까지 못 받게 할 이유가 없다).
pub fn parse_manifest(text: &str) -> Result<Vec<Asset>, String> {
    if text.len() > MAX_MANIFEST {
        return Err("조각이 너무 크다".into());
    }
    let mut s = Scan {
        b: text.as_bytes(),
        i: 0,
    };
    if !s.eat(b'[') {
        return Err("배열이 아니다".into());
    }
    let mut out = Vec::new();
    if s.eat(b']') {
        return Ok(out);
    }
    loop {
        if out.len() >= MAX_ITEMS {
            return Err("줄이 너무 많다".into());
        }
        if !s.eat(b'{') {
            return Err("객체가 아니다".into());
        }
        let (mut key, mut version, mut url) = (None, None, None);
        let (mut file_name, mut title, mut size) = (None, None, None);
        if !s.eat(b'}') {
            loop {
                let k = s.string()?;
                if !s.eat(b':') {
                    return Err(": 가 없다".into());
                }
                match k.as_str() {
                    "key" => key = Some(s.string()?),
                    "version" => version = Some(s.string()?),
                    "url" => url = Some(s.string()?),
                    "fileName" => file_name = Some(s.string()?),
                    "title" => title = Some(s.string()?),
                    "size" => size = Some(s.number()?),
                    _ => s.skip_value()?,
                }
                if s.eat(b',') {
                    continue;
                }
                if s.eat(b'}') {
                    break;
                }
                return Err("객체가 닫히지 않았다".into());
            }
        }
        if let (Some(key), Some(version), Some(url), Some(file_name), Some(size)) =
            (key, version, url, file_name, size)
        {
            // 받을 곳은 **https 여야 한다** — 조각이 바뀌어도 평문으로 내려받지 않는다.
            if url.starts_with("https://") && size > 0 {
                let title = title.unwrap_or_else(|| file_name.clone());
                out.push(Asset {
                    key,
                    version,
                    url,
                    file_name,
                    size,
                    title,
                });
            }
        }
        if s.eat(b',') {
            continue;
        }
        if s.eat(b']') {
            return Ok(out);
        }
        return Err("배열이 닫히지 않았다".into());
    }
}

/// 조각과 지금 버전·설치 방식으로 할 일을 정한다.
#[must_use]
pub fn plan(assets: &[Asset], current: &str, target: Target) -> Plan {
    // 조각의 모든 줄은 같은 판이다. 그래도 가장 높은 것을 고른다 — 조각이
    // 섞여 들어와도 뒤로 내려가지 않는다.
    let latest = assets
        .iter()
        .map(|a| a.version.as_str())
        .max_by(|a, b| {
            if is_newer(a, b) {
                std::cmp::Ordering::Greater
            } else if is_newer(b, a) {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .unwrap_or(current)
        .to_string();

    if !is_newer(&latest, current) {
        return Plan::UpToDate {
            current: current.to_string(),
            latest,
        };
    }
    match assets
        .iter()
        .find(|a| a.key == target.asset_key() && is_newer(&a.version, current))
    {
        // 무설치는 자동 교체 대상이 아니다 — 묻지 않고 설치본으로 바꾸지 않는다.
        Some(_) | None if target == Target::WindowsPortable => Plan::Manual {
            current: current.to_string(),
            latest,
        },
        Some(a) => Plan::Upgrade {
            current: current.to_string(),
            asset: a.clone(),
        },
        None => Plan::Manual {
            current: current.to_string(),
            latest,
        },
    }
}

/// 대상이 없을 수도 있는 쪽([`crate::update`] 를 부르는 OS 경계가 `None` 을 줄 때).
/// `None` = 그 OS 로 배포하는 자산이 없다 — 새 판이 있어도 **자료실로 보낸다**.
#[must_use]
pub fn plan_opt(assets: &[Asset], current: &str, target: Option<Target>) -> Plan {
    match target {
        Some(t) => plan(assets, current, t),
        None => match plan(assets, current, Target::WindowsPortable) {
            // 무설치도 자동 교체를 하지 않으므로 판정이 같다 — UpToDate/Manual 뿐이다.
            p @ (Plan::UpToDate { .. } | Plan::Manual { .. }) => p,
            Plan::Upgrade { current, asset } => Plan::Manual {
                current,
                latest: asset.version,
            },
        },
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"[
  {
    "key": "qurilandchat-win",
    "version": "0.10.5",
    "url": "https://github.com/quristyle/QuriLandChat/releases/download/v0.10.5/QuriLandChat-0.10.5-windows-x64.exe",
    "fileName": "QuriLandChat-0.10.5-windows-x64.exe",
    "size": 1664594,
    "date": "2026-12-26T00:00:00Z",
    "category": "로컬 메신저",
    "categoryEn": "LAN messenger",
    "title": "QuriLandChat (Windows 설치본)",
    "titleEn": "QuriLandChat for Windows (installer)",
    "desc": "Windows 10/11 x64.",
    "descEn": "Windows 10/11 x64."
  },
  {
    "key": "qurilandchat-win-zip",
    "version": "0.10.5",
    "url": "https://github.com/quristyle/QuriLandChat/releases/download/v0.10.5/QuriLandChat-0.10.5-windows-x64.zip",
    "fileName": "QuriLandChat-0.10.5-windows-x64.zip",
    "size": 2119655,
    "title": "QuriLandChat (Windows 무설치)"
  },
  {
    "key": "qurilandchat-linux",
    "version": "0.10.5",
    "url": "https://github.com/quristyle/QuriLandChat/releases/download/v0.10.5/QuriLandChat-0.10.5-linux-x64.tar.gz",
    "fileName": "QuriLandChat-0.10.5-linux-x64.tar.gz",
    "size": 3241027,
    "title": "QuriLandChat (Linux x64)"
  }
]
"#;

    #[test]
    fn 버전_비교는_자리마다_숫자로_본다() {
        assert!(is_newer("0.10.5", "0.10.4"));
        assert!(is_newer("0.11.0", "0.10.99"));
        assert!(is_newer("1.0.0", "0.99.99"));
        assert!(!is_newer("0.10.4", "0.10.4"));
        assert!(!is_newer("0.10.3", "0.10.4"));
        // 자리 수가 달라도 짧은 쪽을 0 으로 메운다.
        assert!(is_newer("0.11.1", "0.11"));
        assert!(!is_newer("0.11", "0.11.0"));
        // v 접두와 숫자 아닌 꼬리는 버린다.
        assert!(is_newer("v0.10.5", "0.10.4"));
        assert!(!is_newer("0.10.4-rc1", "0.10.4"));
        // 10 을 9 보다 작게 보는 글자 비교가 아니다(가장 흔한 버그).
        assert!(is_newer("0.10.0", "0.9.9"));
    }

    #[test]
    fn 조각을_읽어_자산_셋을_만든다() {
        let a = parse_manifest(SAMPLE).expect("읽힌다");
        assert_eq!(a.len(), 3);
        assert_eq!(a[0].key, "qurilandchat-win");
        assert_eq!(a[0].size, 1_664_594);
        assert_eq!(a[0].title, "QuriLandChat (Windows 설치본)"); // 한글(비-ASCII) 보존
        assert!(a[2].url.ends_with("linux-x64.tar.gz"));
    }

    #[test]
    fn 평문_주소와_크기_0_은_버린다() {
        let j = r#"[{"key":"a","version":"9.9.9","url":"http://x/a.exe","fileName":"a.exe","size":1},
                    {"key":"b","version":"9.9.9","url":"https://x/b.exe","fileName":"b.exe","size":0},
                    {"key":"qurilandchat-win","version":"9.9.9","url":"https://x/c.exe","fileName":"c.exe","size":7}]"#;
        let a = parse_manifest(j).expect("읽힌다");
        assert_eq!(a.len(), 1, "https 이고 크기가 있는 줄만 남는다");
        assert_eq!(a[0].file_name, "c.exe");
    }

    #[test]
    fn 칸이_빠진_줄은_버리고_나머지는_살린다() {
        let j = r#"[{"key":"a","version":"9.9.9","url":"https://x/a"},
                    {"key":"qurilandchat-linux","version":"9.9.9","url":"https://x/b.tgz","fileName":"b.tgz","size":3}]"#;
        let a = parse_manifest(j).expect("읽힌다");
        assert_eq!(a.len(), 1);
        assert_eq!(a[0].key, "qurilandchat-linux");
    }

    #[test]
    fn 모르는_열쇠가_늘어도_깨지지_않는다() {
        let j = r#"[{"zzz":true,"nope":null,"n":12,"key":"qurilandchat-win","version":"9.9.9",
                     "url":"https://x/a.exe","fileName":"a.exe","size":5,"extra":"x"}]"#;
        assert_eq!(parse_manifest(j).expect("읽힌다").len(), 1);
    }

    #[test]
    fn 모양이_아니면_에러고_빈_배열은_빈_목록이다() {
        assert!(parse_manifest("{}").is_err());
        assert!(parse_manifest("[{\"key\":").is_err());
        assert!(parse_manifest("[{\"a\":[1]}]").is_err(), "중첩은 읽지 않는다");
        assert_eq!(parse_manifest("[]").expect("빈 배열"), vec![]);
        assert!(parse_manifest(&"x".repeat(MAX_MANIFEST + 1)).is_err());
    }

    #[test]
    fn 최신이면_교체하지_않는다() {
        let a = parse_manifest(SAMPLE).expect("읽힌다");
        let p = plan(&a, "0.10.5", Target::WindowsInstaller);
        assert!(matches!(p, Plan::UpToDate { .. }));
        // 내가 더 새것(개발 빌드)이어도 내려가지 않는다.
        assert!(matches!(
            plan(&a, "0.11.0", Target::LinuxTarGz),
            Plan::UpToDate { .. }
        ));
    }

    #[test]
    fn 설치본과_리눅스는_교체_대상이다() {
        let a = parse_manifest(SAMPLE).expect("읽힌다");
        let Plan::Upgrade { asset, current } = plan(&a, "0.10.4", Target::WindowsInstaller) else {
            panic!("교체여야 한다");
        };
        assert_eq!(current, "0.10.4");
        assert_eq!(asset.key, "qurilandchat-win");

        let Plan::Upgrade { asset, .. } = plan(&a, "0.10.4", Target::LinuxTarGz) else {
            panic!("교체여야 한다");
        };
        assert_eq!(asset.key, "qurilandchat-linux");
    }

    #[test]
    fn 무설치는_묻지_않고_설치본으로_바꾸지_않는다() {
        let a = parse_manifest(SAMPLE).expect("읽힌다");
        let p = plan(&a, "0.10.4", Target::WindowsPortable);
        assert!(
            matches!(p, Plan::Manual { ref latest, .. } if latest == "0.10.5"),
            "무설치는 자료실을 연다: {p:?}"
        );
    }

    #[test]
    fn 배포본이_없는_운영체제는_언제나_자료실로_보낸다() {
        let a = parse_manifest(SAMPLE).expect("읽힌다");
        assert!(matches!(
            plan_opt(&a, "0.10.4", None),
            Plan::Manual { ref latest, .. } if latest == "0.10.5"
        ));
        assert!(matches!(
            plan_opt(&a, "0.10.5", None),
            Plan::UpToDate { .. }
        ));
        // 대상이 있으면 그대로 넘긴다.
        assert!(matches!(
            plan_opt(&a, "0.10.4", Some(Target::LinuxTarGz)),
            Plan::Upgrade { .. }
        ));
    }
    #[test]
    fn 내_대상_자산이_없으면_자료실을_연다() {
        let j = r#"[{"key":"qurilandchat-win","version":"9.9.9","url":"https://x/a.exe",
                     "fileName":"a.exe","size":5}]"#;
        let a = parse_manifest(j).expect("읽힌다");
        assert!(matches!(
            plan(&a, "0.10.4", Target::LinuxTarGz),
            Plan::Manual { .. }
        ));
    }
}
