# 표지 아트 생성 (오리지널, 결정적 난수): B-트리 + 해시 버킷 + 격자
import random
random.seed(20261130)
W, H = 182, 257
o = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}">',
'<defs><linearGradient id="bg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#070f22"/><stop offset="0.55" stop-color="#11274a"/><stop offset="1" stop-color="#1b3a6b"/></linearGradient>',
'<radialGradient id="glow" cx="0.5" cy="0.5" r="0.5"><stop offset="0" stop-color="#7fe3cf" stop-opacity="0.45"/><stop offset="1" stop-color="#7fe3cf" stop-opacity="0"/></radialGradient></defs>',
f'<rect width="{W}" height="{H}" fill="url(#bg)"/>']
for x in range(0, W, 6):
    o.append(f'<line x1="{x}" y1="0" x2="{x}" y2="{H}" stroke="#9fbcf2" stroke-opacity="0.05" stroke-width="0.2"/>')
for y in range(0, H, 6):
    o.append(f'<line x1="0" y1="{y}" x2="{W}" y2="{y}" stroke="#9fbcf2" stroke-opacity="0.05" stroke-width="0.2"/>')
o.append('<circle cx="100" cy="60" r="60" fill="url(#glow)"/>')
# B-트리: 노드는 키 칸이 있는 둥근 사각형
def node(cx, y, k, hi=False):
    cw, ch = 5.2, 5.2
    x0 = cx - k*cw/2
    o.append(f'<rect x="{x0:.1f}" y="{y}" width="{k*cw:.1f}" height="{ch}" rx="1" fill="{"#14a38b" if hi else "#1f4a85"}" fill-opacity="{0.95 if hi else 0.7}" stroke="#9fbcf2" stroke-opacity="0.6" stroke-width="0.3"/>')
    for i in range(1, k):
        o.append(f'<line x1="{x0+i*cw:.1f}" y1="{y}" x2="{x0+i*cw:.1f}" y2="{y+ch}" stroke="#9fbcf2" stroke-opacity="0.5" stroke-width="0.25"/>')
    return x0, cw
levels = [(1, [3]), (4, [2, 3, 3, 2]), (12, None)]
y = 30
root_x0, cw = node(100, y, 3, True)
kids = [40, 80, 120, 160]
for i, cx in enumerate(kids):
    px = root_x0 + i*cw
    o.append(f'<line x1="{px:.1f}" y1="{y+5.2}" x2="{cx}" y2="{y+22}" stroke="#7fe3cf" stroke-opacity="{0.9 if i==2 else 0.35}" stroke-width="{0.7 if i==2 else 0.35}"/>')
    x0, _ = node(cx, y+22, [2, 3, 3, 2][i], i == 2)
    k = [2, 3, 3, 2][i]
    for j in range(k+1):
        lx = cx - 14 + j*28/k
        hl = (i == 2 and j == 1)
        o.append(f'<line x1="{x0+j*cw:.1f}" y1="{y+27.2}" x2="{lx:.1f}" y2="{y+44}" stroke="#7fe3cf" stroke-opacity="{0.9 if hl else 0.25}" stroke-width="{0.6 if hl else 0.3}"/>')
        node(lx, y+44, random.choice([1, 2]), hl)
# 해시 버킷 배열과 체인
bx, by = 16, 100
for i in range(25):
    x = bx + i*6
    filled = random.random() < 0.6
    o.append(f'<rect x="{x}" y="{by}" width="5" height="5" rx="0.6" fill="{"#14a38b" if filled else "none"}" fill-opacity="0.8" stroke="#9fbcf2" stroke-opacity="0.55" stroke-width="0.3"/>')
    if filled:
        n = random.choice([0, 1, 1, 2, 3])
        for j in range(n):
            cy = by + 9 + j*5
            o.append(f'<line x1="{x+2.5}" y1="{cy-4}" x2="{x+2.5}" y2="{cy-1}" stroke="#7fe3cf" stroke-opacity="0.5" stroke-width="0.3"/>')
            o.append(f'<circle cx="{x+2.5}" cy="{cy+1}" r="1.6" fill="#7fe3cf" fill-opacity="{0.8-0.2*j}"/>')
o.append('</svg>')
open("figures/cover.svg", "w").write("\n".join(o))
