#!/usr/bin/env python3
"""mkicons.py — SVG 아이콘 원본을 96x96 래스터 자산으로 굽는다 (개발 도구 · 배포물 아님).

왜 자체 래스터라이저인가: 종전 `mkicons.sh`/`mkicons-rgba.sh`는 rsvg-convert(librsvg)와
magick을 요구해 그 둘이 없는 개발 환경에서는 자산을 다시 구울 수 없었다. 아이콘 문법을
**직선 기하**(rect·line·polyline·polygon·circle·직선 path)로 좁혔으므로 그 범위만 읽는
래스터라이저를 저장소 안에 둔다 — 의존은 Pillow 하나다.

입력  : assets/icons-src/<name>.svg
출력  : crates/landchat-ui/assets/icon-<name>-96.alpha   (96*96   = 9,216 바이트)
        crates/landchat-ui/assets/<name>-96.rgba         (96*96*4 = 36,864 바이트)
사용법: python tools/mkicons.py [name ...]      (인자 없으면 icons-src 전체)

`data-knockout="1"`이 붙은 도형은 **이미 그린 것에서 덜어낸다**(투명 컷아웃). 신뢰 배지의
기호가 흰색이 아니라 투명이어야 하는 이유 = 내 기기 표시가 유채색 화소만 보라로 바꾸므로
(`peer_list::recolor_chroma`) 무채색 흰 화소는 바뀌지 않고 남는다. 표준 SVG 뷰어는 이 속성을
무시해 기호를 불투명하게 그리지만, 자산을 굽는 것은 이 파일뿐이다.

`id-*`는 **색이 정보**인 신뢰 배지라 RGBA로, 나머지는 모양만 쓰는 알파 마스크로 굽는다
(색은 런타임이 테마 기준색으로 틴트한다 — ToolIcon::Mask 계약).
"""

import os
import re
import sys
import xml.etree.ElementTree as ET

from PIL import Image, ImageDraw

SIZE = 96
SS = 8  # 슈퍼샘플 배율 — 96*8 = 768에서 그린 뒤 면적 평균으로 줄인다
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC_DIR = os.path.join(ROOT, "assets", "icons-src")
OUT_DIR = os.path.join(ROOT, "crates", "landchat-ui", "assets")
NS = "{http://www.w3.org/2000/svg}"


def _num(v, default=0.0):
    if v is None:
        return default
    return float(str(v).strip())


def _color(v):
    """#RGB·#RRGGBB·none → (r,g,b) 또는 None."""
    if v is None:
        return None
    v = v.strip().lower()
    if v in ("none", "transparent", ""):
        return None
    if v.startswith("#"):
        h = v[1:]
        if len(h) == 3:
            h = "".join(c * 2 for c in h)
        if len(h) == 6:
            return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))
    if v in ("currentcolor", "black"):
        return (0, 0, 0)
    if v == "white":
        return (255, 255, 255)
    raise ValueError("지원하지 않는 색: " + v)


def _points(v):
    nums = [float(n) for n in re.findall(r"-?\d*\.?\d+", v or "")]
    return list(zip(nums[0::2], nums[1::2]))


def _path_points(d):
    """M·L·H·V·Z만 읽는다(곡선 금지 — 아이콘 문법이 직선이다). → [(닫힘, [점…])…]"""
    toks = re.findall(r"([MmLlHhVvZz])|(-?\d*\.?\d+)", d)
    subs, cur = [], []
    x = y = 0.0
    start = (0.0, 0.0)
    cmd = None
    nums = []

    def flush(closed):
        if len(cur) >= 2:
            subs.append((closed, list(cur)))

    for letter, num in toks:
        if letter:
            if letter in "Zz":
                flush(True)
                cur = []
                x, y = start
                cur.append((x, y))
            cmd = letter
            nums = []
            continue
        if cmd is None:
            continue
        nums.append(float(num))
        step = 1 if cmd in "HhVv" else 2
        if len(nums) < step:
            continue
        if cmd == "M":
            flush(False)
            cur = []
            x, y = nums
            start = (x, y)
            cmd = "L"
        elif cmd == "m":
            flush(False)
            cur = []
            x, y = x + nums[0], y + nums[1]
            start = (x, y)
            cmd = "l"
        elif cmd == "L":
            x, y = nums
        elif cmd == "l":
            x, y = x + nums[0], y + nums[1]
        elif cmd == "H":
            x = nums[0]
        elif cmd == "h":
            x = x + nums[0]
        elif cmd == "V":
            y = nums[0]
        elif cmd == "v":
            y = y + nums[0]
        cur.append((x, y))
        nums = []
    flush(False)
    return subs


class Canvas:
    """좌표는 viewBox 단위 — 그릴 때 `scale`을 곱해 슈퍼샘플 화소로 옮긴다."""

    def __init__(self, scale, base_rgb):
        px = SIZE * SS
        self.scale = scale
        self.cov = Image.new("L", (px, px), 0)  # 덮임 = 알파의 원천
        self.rgb = Image.new("RGB", (px, px), base_rgb)  # 색(바탕을 기준색으로 = 프린지 방지)
        self.dcov = ImageDraw.Draw(self.cov)
        self.drgb = ImageDraw.Draw(self.rgb)

    def _s(self, pts):
        return [(x * self.scale, y * self.scale) for x, y in pts]

    def fill_poly(self, pts, rgb, knock=False):
        p = self._s(pts)
        self.dcov.polygon(p, fill=0 if knock else 255)
        if not knock:
            self.drgb.polygon(p, fill=rgb)

    def fill_ellipse(self, box, rgb, knock=False):
        b = [v * self.scale for v in box]
        self.dcov.ellipse(b, fill=0 if knock else 255)
        if not knock:
            self.drgb.ellipse(b, fill=rgb)

    def stroke_ellipse(self, box, w, rgb, knock=False):
        b = [v * self.scale for v in box]
        wpx = max(1, round(w * self.scale))
        self.dcov.ellipse(b, outline=0 if knock else 255, width=wpx)
        if not knock:
            self.drgb.ellipse(b, outline=rgb, width=wpx)

    def stroke(self, pts, closed, w, rgb, knock=False):
        """butt 캡 + 축정렬 사각 조인트 = 90°에서 정확한 마이터, 45°에서 근사."""
        cov_v = 0 if knock else 255
        p = self._s(pts)
        h = w * self.scale / 2.0
        segs = list(zip(p, p[1:]))
        if closed and len(p) > 2:
            segs.append((p[-1], p[0]))
        for (x0, y0), (x1, y1) in segs:
            dx, dy = x1 - x0, y1 - y0
            ln = (dx * dx + dy * dy) ** 0.5
            if ln < 1e-9:
                continue
            nx, ny = -dy / ln * h, dx / ln * h
            quad = [(x0 + nx, y0 + ny), (x1 + nx, y1 + ny),
                    (x1 - nx, y1 - ny), (x0 - nx, y0 - ny)]
            self.dcov.polygon(quad, fill=cov_v)
            if not knock:
                self.drgb.polygon(quad, fill=rgb)
        joints = p if closed else p[1:-1]
        for jx, jy in joints:
            box = [jx - h, jy - h, jx + h, jy + h]
            self.dcov.rectangle(box, fill=cov_v)
            if not knock:
                self.drgb.rectangle(box, fill=rgb)


def render(svg_path):
    root = ET.parse(svg_path).getroot()
    vb = [float(v) for v in re.findall(r"-?\d*\.?\d+", root.get("viewBox", "0 0 24 24"))]
    vx, vy, vw, vh = vb
    if abs(vw - vh) > 1e-6:
        raise ValueError(svg_path + ": viewBox가 정사각이 아니다")
    scale = SIZE * SS / vw

    inherited = {
        "fill": root.get("fill", "none"),
        "stroke": root.get("stroke", "none"),
        "stroke-width": root.get("stroke-width", "2"),
        "data-knockout": root.get("data-knockout"),
    }
    # 바탕색 = 첫 도형의 색(리샘플 프린지가 배지 색에 녹아들도록)
    base = (0, 0, 0)
    for el in root.iter():
        c = _color(el.get("fill")) or _color(el.get("stroke"))
        if c:
            base = c
            break

    cv = Canvas(scale, base)

    def shift(pts):
        return [(x - vx, y - vy) for x, y in pts]

    def draw(el, inh):
        tag = el.tag.replace(NS, "")
        cur = dict(inh)
        for k in ("fill", "stroke", "stroke-width", "data-knockout"):
            if el.get(k) is not None:
                cur[k] = el.get(k)
        if tag == "g":
            for ch in el:
                draw(ch, cur)
            return
        knock = cur.get("data-knockout") == "1"
        f, s = _color(cur["fill"]), _color(cur["stroke"])
        w = _num(cur["stroke-width"], 2.0)

        if tag == "rect":
            x, y = _num(el.get("x")), _num(el.get("y"))
            rw, rh = _num(el.get("width")), _num(el.get("height"))
            pts = shift([(x, y), (x + rw, y), (x + rw, y + rh), (x, y + rh)])
            if f:
                cv.fill_poly(pts, f, knock)
            if s:
                cv.stroke(pts, True, w, s, knock)
        elif tag == "circle":
            cx, cy, r = _num(el.get("cx")), _num(el.get("cy")), _num(el.get("r"))
            box = (cx - vx - r, cy - vy - r, cx - vx + r, cy - vy + r)
            if f:
                cv.fill_ellipse(box, f, knock)
            if s:
                cv.stroke_ellipse(box, w, s, knock)
        elif tag == "line":
            pts = shift([(_num(el.get("x1")), _num(el.get("y1"))),
                         (_num(el.get("x2")), _num(el.get("y2")))])
            if s:
                cv.stroke(pts, False, w, s, knock)
        elif tag in ("polyline", "polygon"):
            pts = shift(_points(el.get("points")))
            closed = tag == "polygon"
            if f:
                cv.fill_poly(pts, f, knock)
            if s:
                cv.stroke(pts, closed, w, s, knock)
        elif tag == "path":
            for closed, pts in _path_points(el.get("d", "")):
                pts = shift(pts)
                if f:
                    cv.fill_poly(pts, f, knock)
                if s:
                    cv.stroke(pts, closed, w, s, knock)

    for ch in root:
        draw(ch, inherited)

    box = (SIZE, SIZE)
    return cv.cov.resize(box, Image.Resampling.BOX), cv.rgb.resize(box, Image.Resampling.BOX)


def bake(name):
    svg = os.path.join(SRC_DIR, name + ".svg")
    if not os.path.isfile(svg):
        sys.exit("error: 원본이 없다 — " + svg)
    alpha, rgb = render(svg)
    if name.startswith("id-"):
        out = os.path.join(OUT_DIR, "{}-{}.rgba".format(name, SIZE))
        data = Image.merge("RGBA", (*rgb.split(), alpha)).tobytes()
        want = SIZE * SIZE * 4
    else:
        out = os.path.join(OUT_DIR, "icon-{}-{}.alpha".format(name, SIZE))
        data = alpha.tobytes()
        want = SIZE * SIZE
    if len(data) != want:
        sys.exit("error: {} 크기가 {} — {} 여야 한다".format(out, len(data), want))
    with open(out, "wb") as fh:
        fh.write(data)
    print("ok  {}  ({} bytes)".format(os.path.relpath(out, ROOT), len(data)))


def main():
    names = sys.argv[1:]
    if not names:
        names = sorted(f[:-4] for f in os.listdir(SRC_DIR) if f.endswith(".svg"))
    for n in names:
        bake(n)


if __name__ == "__main__":
    main()
