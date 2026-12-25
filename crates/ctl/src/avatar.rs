//! 이니셜 아바타 — **가상 이미지**(사용자 확정 08-11): 표시 이름 앞 2글자를 원 안에
//! 벡터 렌더한다(비트맵 자산 없음 — SVG처럼 수식으로 그린다).
//!
//! 실제 사진 픽셀 렌더는 M4-5(imgdec 격리 디코드) 이후 — 수신 이미지를 본체에서
//! 디코드하지 않는다(R-5). 그때까지 프로필 이미지가 있어도 이니셜이 대신 선다.

use crate::draw::{DrawCtx, FontSlot};
use crate::geom::Rect;
use crate::theme::Color;

/// 배경 팔레트 — 시드(키 지문 등)로 안정 선택(같은 상대는 늘 같은 색).
const PALETTE: [Color; 8] = [
    Color(0x005E_81AC), // 청회
    Color(0x00A3_BE8C), // 녹
    Color(0x00D0_8770), // 주황
    Color(0x00B4_8EAD), // 보라
    Color(0x00BF_616A), // 적
    Color(0x00D9_A62E), // 황
    Color(0x0058_A6A6), // 청록
    Color(0x006C_7A96), // 회청
];

/// 이름에서 이니셜 추출 — 공백을 건너뛴 앞 2글자(한글·한자는 그대로 2자).
#[must_use]
pub fn initials(name: &str) -> String {
    name.chars()
        .filter(|c| !c.is_whitespace())
        .take(2)
        .collect()
}

/// 시드 → 팔레트 색(안정 해시).
#[must_use]
pub fn avatar_color(seed: &[u8]) -> Color {
    let idx = seed.iter().fold(0usize, |a, b| {
        a.wrapping_mul(31).wrapping_add(usize::from(*b))
    });
    PALETTE[idx % PALETTE.len()]
}

/// 원형 이니셜 아바타를 `rect`(정사각 권장)에 그린다.
///
/// `font_delta_logical` = 기본 글꼴 대비 크기 증분(논리 px) — 호출자가 아바타 지름에
/// 맞춰 준다(목록 소형 ≈ +6 · 프로필 대형 ≈ +34). 절대 크기를 박지 않는 증분 규약
/// (docs: `select_font_sized`)을 따른다.
pub fn draw_avatar(
    ctx: &mut dyn DrawCtx,
    rect: Rect,
    name: &str,
    seed: &[u8],
    font_delta_logical: f32,
) {
    ctx.fill_ellipse(rect, avatar_color(seed));
    let ini = initials(name);
    if ini.is_empty() {
        return;
    }
    ctx.select_font_sized(FontSlot::Base, true, font_delta_logical);
    let tw = ctx.text_width(&ini);
    let th = ctx.text_height();
    ctx.text(
        rect.x + (rect.w - tw) / 2,
        rect.y + (rect.h - th) / 2,
        rect,
        &ini,
        Color(0x00FF_FFFF),
    );
}

/// 내장(12간지) 아바타 — **시드 색 원 배경 + 투명 배경 일러스트**(08-14).
/// 그림은 mkavatars가 0.92 배율로 안착시켜 원 안에 들어온다. 원 배경을 까는 이유 =
/// 일러스트가 투명 배경이라 패널 위에 맨몸으로 뜨면 "아바타"가 아니라 "스티커"로
/// 보이고, 이니셜·사진(원형)과 시각 문법이 어긋난다.
pub fn draw_builtin(ctx: &mut dyn DrawCtx, rect: Rect, img: &crate::theme::IconImage, seed: &[u8]) {
    ctx.fill_ellipse(rect, avatar_color(seed));
    ctx.image_scaled(rect, img, rect);
}

/// `boring-avatars` 스타일 4종.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoringStyle {
    Beam,
    Marble,
    Pixel,
    Ring,
}

impl BoringStyle {
    pub const ALL: [Self; 4] = [Self::Beam, Self::Marble, Self::Pixel, Self::Ring];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Beam => "beam",
            Self::Marble => "marble",
            Self::Pixel => "pixel",
            Self::Ring => "ring",
        }
    }

    #[must_use]
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "beam" => Some(Self::Beam),
            "marble" => Some(Self::Marble),
            "pixel" => Some(Self::Pixel),
            "ring" => Some(Self::Ring),
            _ => None,
        }
    }
}

/// `boring-avatars` 5색 팔레트 6종(색감 선택용).
pub const BORING_PALETTES: [[[u8; 3]; 5]; 6] = [
    // 0: Vivid (Classic)
    [
        [0x92, 0xA1, 0xC6],
        [0x14, 0x6A, 0x7C],
        [0xF0, 0xAB, 0x3D],
        [0xC2, 0x71, 0xB4],
        [0xC2, 0x0D, 0x90],
    ],
    // 1: Sunset
    [
        [0x26, 0x46, 0x53],
        [0x2A, 0x9D, 0x8F],
        [0xE9, 0xC4, 0x6A],
        [0xF4, 0xA2, 0x61],
        [0xE7, 0x6F, 0x51],
    ],
    // 2: Nordic
    [
        [0x5E, 0x81, 0xAC],
        [0x88, 0xC0, 0xD0],
        [0xEB, 0xCB, 0x8B],
        [0xD0, 0x87, 0x70],
        [0xBF, 0x61, 0x6A],
    ],
    // 3: Neon
    [
        [0x0A, 0x03, 0x10],
        [0x49, 0x00, 0x7E],
        [0xFF, 0x00, 0x5B],
        [0xFF, 0x7D, 0x10],
        [0xFF, 0xB2, 0x38],
    ],
    // 4: Ocean
    [
        [0x03, 0x04, 0x5E],
        [0x00, 0x77, 0xB6],
        [0x00, 0xB4, 0xD8],
        [0x90, 0xE0, 0xEF],
        [0xCA, 0xF0, 0xF8],
    ],
    // 5: Pastel
    [
        [0xFF, 0xAD, 0xAD],
        [0xFF, 0xD6, 0xA5],
        [0xFD, 0xFF, 0xB6],
        [0xCA, 0xFF, 0xBF],
        [0x9B, 0xF6, 0xFF],
    ],
];

fn beam_hash(seed: &str) -> u32 {
    let mut h: i32 = 0;
    for ch in seed.chars() {
        h = h
            .wrapping_shl(5)
            .wrapping_sub(h)
            .wrapping_add(ch as i32);
    }
    h.unsigned_abs()
}

fn beam_digit(num: u32, ntn: u32) -> u32 {
    (num / 10u32.saturating_pow(ntn)) % 10
}

fn beam_bool(num: u32, ntn: u32) -> bool {
    beam_digit(num, ntn).is_multiple_of(2)
}

fn beam_unit(num: u32, range: i32, index: Option<u32>) -> f32 {
    let val = (num as i32 % range) as f32;
    if let Some(idx) = index {
        if beam_digit(num, idx).is_multiple_of(2) {
            return -val;
        }
    }
    val
}

fn beam_contrast(rgb: [u8; 3]) -> [u8; 3] {
    let yiq = (u32::from(rgb[0]) * 299 + u32::from(rgb[1]) * 587 + u32::from(rgb[2]) * 114) / 1000;
    if yiq >= 128 {
        [0, 0, 0]
    } else {
        [255, 255, 255]
    }
}

fn inv_transform(px: f32, py: f32, tx: f32, ty: f32, deg: f32, scale: f32) -> (f32, f32) {
    // 정방향: T(18,18) · R(deg) · S(scale) · T(-18,-18) · T(tx, ty)
    let x1 = px - 18.0;
    let y1 = py - 18.0;
    let rad = (-deg).to_radians();
    let (s, c) = rad.sin_cos();
    let rx = x1 * c - y1 * s;
    let ry = x1 * s + y1 * c;
    let sx = rx / scale + 18.0 - tx;
    let sy = ry / scale + 18.0 - ty;
    (sx, sy)
}

fn in_round_rect(x: f32, y: f32, rx: f32, ry: f32, rw: f32, rh: f32, rad: f32) -> bool {
    let cx = rx + rw * 0.5;
    let cy = ry + rh * 0.5;
    let hx = rw * 0.5 - rad;
    let hy = rh * 0.5 - rad;
    let dx = (x - cx).abs() - hx;
    let dy = (y - cy).abs() - hy;
    let ox = dx.max(0.0);
    let oy = dy.max(0.0);
    ox * ox + oy * oy + dx.max(dy).min(0.0) <= rad * rad
}

#[must_use]
fn lerp_rgb(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    [
        (f32::from(a[0]) + (f32::from(b[0]) - f32::from(a[0])) * t).round() as u8,
        (f32::from(a[1]) + (f32::from(b[1]) - f32::from(a[1])) * t).round() as u8,
        (f32::from(a[2]) + (f32::from(b[2]) - f32::from(a[2])) * t).round() as u8,
    ]
}

/// `boring-avatars` Beam 스타일 원형 아바타를 `side × side` straight-alpha RGBA로 생성한다.
/// 폐쇄망에서도 외부 자산·네트워크 없이 시드 문자열만으로 동일 얼굴이 결정적으로 생성된다.
#[must_use]
pub fn boring_beam_rgba(seed: &str, side: u32) -> Vec<u8> {
    let num = beam_hash(seed);
    let pal_idx = (num as usize / 7) % BORING_PALETTES.len();
    boring_avatar_rgba(BoringStyle::Beam, seed, pal_idx, side)
}

/// `boring-avatars` 4종 스타일(`beam`, `marble`, `pixel`, `ring`)과 팔레트 인덱스로
/// 원형 아바타(`side × side` straight-alpha RGBA)를 생성한다.
#[must_use]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn boring_avatar_rgba(
    style: BoringStyle,
    seed: &str,
    palette_idx: usize,
    side: u32,
) -> Vec<u8> {
    let n = side.max(1) as usize;
    let mut out = vec![0u8; n * n * 4];
    let num = beam_hash(seed);
    let pal = &BORING_PALETTES[palette_idx % BORING_PALETTES.len()];
    let range = pal.len();

    // Beam 파라미터
    let wrapper_color = pal[(num as usize) % range];
    let pre_tx = beam_unit(num, 10, Some(1));
    let wrapper_tx = if pre_tx < 5.0 { pre_tx + 4.0 } else { pre_tx };
    let pre_ty = beam_unit(num, 10, Some(2));
    let wrapper_ty = if pre_ty < 5.0 { pre_ty + 4.0 } else { pre_ty };
    let face_color = beam_contrast(wrapper_color);
    let bg_color = pal[(num as usize + 13) % range];
    let wrapper_rot = beam_unit(num, 360, None);
    let wrapper_scale = 1.0 + beam_unit(num, 3, None) / 10.0;
    let is_mouth_open = beam_bool(num, 2);
    let is_circle = beam_bool(num, 1);
    let eye_spread = beam_unit(num, 5, None);
    let mouth_spread = beam_unit(num, 3, None);
    let face_rot = beam_unit(num, 10, Some(3));
    let face_tx = if wrapper_tx > 6.0 {
        wrapper_tx * 0.5
    } else {
        beam_unit(num, 8, Some(1))
    };
    let face_ty = if wrapper_ty > 6.0 {
        wrapper_ty * 0.5
    } else {
        beam_unit(num, 7, Some(2))
    };
    let wrapper_rad = if is_circle { 18.0 } else { 6.0 };
    let mouth_y = 19.0 + mouth_spread;

    // Marble 파라미터
    let m_c0 = pal[(num as usize) % range];
    let m_c1 = pal[(num as usize + 1) % range];
    let m_c2 = pal[(num as usize + 2) % range];
    let m_x1 = 18.0 + beam_unit(num, 12, Some(1));
    let m_y1 = 18.0 + beam_unit(num, 12, Some(2));
    let m_r1 = 14.0 + (beam_digit(num, 3) as f32);
    let m_x2 = 18.0 + beam_unit(num.wrapping_add(37), 12, Some(2));
    let m_y2 = 18.0 + beam_unit(num.wrapping_add(53), 12, Some(1));
    let m_r2 = 13.0 + (beam_digit(num, 4) as f32);

    // Ring 파라미터
    let r_cols = [
        pal[(num as usize) % range],
        pal[(num as usize + 1) % range],
        pal[(num as usize + 2) % range],
        pal[(num as usize + 3) % range],
        pal[(num as usize + 4) % range],
    ];
    let r_angle = beam_unit(num, 360, None).to_radians();

    const SS: usize = 3;
    let inv_ss = 1.0 / (SS * SS) as f32;
    let scale_to_36 = 36.0 / n as f32;

    for py in 0..n {
        for px in 0..n {
            let mut r_acc = 0.0f32;
            let mut g_acc = 0.0f32;
            let mut b_acc = 0.0f32;
            let mut a_acc = 0.0f32;

            for sy in 0..SS {
                for sx in 0..SS {
                    let vx = (px as f32 + (sx as f32 + 0.5) / SS as f32) * scale_to_36;
                    let vy = (py as f32 + (sy as f32 + 0.5) / SS as f32) * scale_to_36;
                    let dx = vx - 18.0;
                    let dy = vy - 18.0;
                    let dist = (dx * dx + dy * dy).sqrt();
                    if dist > 18.0 {
                        continue;
                    }

                    let col = match style {
                        BoringStyle::Beam => {
                            let mut c = bg_color;
                            let (wx, wy) = inv_transform(
                                vx,
                                vy,
                                wrapper_tx,
                                wrapper_ty,
                                wrapper_rot,
                                wrapper_scale,
                            );
                            if in_round_rect(wx, wy, 0.0, 0.0, 36.0, 36.0, wrapper_rad) {
                                c = wrapper_color;
                            }
                            let (fx, fy) = inv_transform(vx, vy, face_tx, face_ty, face_rot, 1.0);
                            let left_eye =
                                in_round_rect(fx, fy, 14.0 - eye_spread, 14.0, 1.5, 2.0, 0.75);
                            let right_eye =
                                in_round_rect(fx, fy, 20.0 + eye_spread, 14.0, 1.5, 2.0, 0.75);
                            let mouth = if is_mouth_open {
                                if (15.0..=21.0).contains(&fx) {
                                    let t = (fx - 18.0) / 3.0;
                                    let curve_y = mouth_y + 1.1 * (1.0 - t * t);
                                    (fy - curve_y).abs() <= 0.75
                                } else {
                                    false
                                }
                            } else {
                                let mx = (fx - 18.0) / 5.0;
                                let my = (fy - mouth_y) / 3.75;
                                fy >= mouth_y && (mx * mx + my * my) <= 1.0
                            };
                            if left_eye || right_eye || mouth {
                                c = face_color;
                            }
                            c
                        }
                        BoringStyle::Marble => {
                            let d1 = ((vx - m_x1).powi(2) + (vy - m_y1).powi(2)).sqrt();
                            let w1 = (1.0 - d1 / m_r1).clamp(0.0, 1.0);
                            let w1 = w1 * w1 * (3.0 - 2.0 * w1);
                            let d2 = ((vx - m_x2).powi(2) + (vy - m_y2).powi(2)).sqrt();
                            let w2 = (1.0 - d2 / m_r2).clamp(0.0, 1.0);
                            let w2 = w2 * w2 * (3.0 - 2.0 * w2);
                            let c = lerp_rgb(m_c0, m_c1, w1);
                            lerp_rgb(c, m_c2, w2 * 0.85)
                        }
                        BoringStyle::Pixel => {
                            let gx = (vx / 4.5).floor().clamp(0.0, 7.0) as u32;
                            let gy = (vy / 4.5).floor().clamp(0.0, 7.0) as u32;
                            let h = num
                                .wrapping_add(gx.wrapping_mul(31))
                                .wrapping_add(gy.wrapping_mul(17))
                                ^ (gx.wrapping_mul(gy).wrapping_mul(7));
                            pal[(h as usize) % range]
                        }
                        BoringStyle::Ring => {
                            let rot_x = dx * r_angle.cos() - dy * r_angle.sin();
                            let half = usize::from(rot_x >= 0.0);
                            if dist < 4.5 {
                                r_cols[4]
                            } else if dist < 9.0 {
                                r_cols[(2 + half) % 5]
                            } else if dist < 13.5 {
                                r_cols[(1 + half) % 5]
                            } else {
                                r_cols[half % 5]
                            }
                        }
                    };

                    r_acc += f32::from(col[0]);
                    g_acc += f32::from(col[1]);
                    b_acc += f32::from(col[2]);
                    a_acc += 1.0;
                }
            }

            if a_acc > 0.0 {
                let idx = (py * n + px) * 4;
                out[idx] = (r_acc / a_acc).round() as u8;
                out[idx + 1] = (g_acc / a_acc).round() as u8;
                out[idx + 2] = (b_acc / a_acc).round() as u8;
                out[idx + 3] = ((a_acc * inv_ss) * 255.0).round() as u8;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_skip_whitespace_and_cap_two() {
        assert_eq!(initials("홍 길동"), "홍길");
        assert_eq!(initials("bob"), "bo");
        assert_eq!(initials("★테스트단말"), "★테");
        assert_eq!(initials(""), "");
    }

    #[test]
    fn color_is_stable_per_seed() {
        assert_eq!(avatar_color(b"abc").0, avatar_color(b"abc").0);
        // 같은 팔레트 안(공식 보증은 아님) — 최소한 패닉 없이 인덱싱.
        let _ = avatar_color(&[]);
    }
}
