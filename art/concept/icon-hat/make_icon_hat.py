# 도깨비 감투 쓴 미스 아이콘 후보 가(a)·나(b)·다(c)와 compare.png를 만든다. 뒤에 web을 붙여 돌리면 고른 '다'로 web/ 아이콘과 final.png를 만든다.
# art/icons/make_icons.py는 감투 없는 옛 아이콘용이다. 그것을 돌리면 web/icons/ 가 옛 그림으로 덮이니, 지금 아이콘은 이 파일로만 만든다.
# 미스는 art/icons/make_icons.py가 원본에서 잰 좌표 그대로, 감투는 hat-b.png(48칸)에서 잰 모양이다.
from PIL import Image, ImageDraw, ImageFont
import os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
BLUE, BLACK, WHITE, GRAY = (168, 213, 234), (0, 0, 0), (255, 255, 255), (88, 88, 88)
TEAL, RED, HORN = (61, 107, 133), (210, 58, 58), (255, 214, 92)      # shop-set.js의 ROOF, RED, HORN
GOLD, GOLD_DARK = (255, 201, 40), (184, 122, 16)
PURPLE, HILL, MOON, FIRE, FIRE_IN = (150, 107, 189), (92, 70, 128), (232, 222, 250), (120, 222, 226), (222, 252, 250)
BX, BY, BL = 10.5, 9.5, 338.0                    # 지금 아이콘과 같은 정사각 틀
RECT = (12.5, 9.5, 346.5, 340.0, 50)

# head: 몸 중심·반지름, k: 눈·손·선 배율, hat: 가운데 x·아래 끝 y·칸 크기(가로, 세로), t: 안테나 막대와 기둥 폭
A = dict(head=(180.5, 341.2, 110), eyes=[(140, 302), (220.8, 302)], k=1.0, hands=[(62, 327, 19.4), (298.8, 327, 19.2)],
         hat=(180.5, 273, 4.45, 4.1), t=(84, 34, 274.5, 85, 26), night=False, far=(180.5, 204, 197))
B = dict(head=(179.5, 352, 137), eyes=[(125, 302), (234, 302)], k=1.45, hands=[(38, 320, 25), (321, 320, 25)],
         hat=(179.5, 263, 6.25, 4.55), t=(74, 17, 285, 61, 30), night=False, far=(179.5, 201, 214))
C = dict(B, night=True)
SETS = {'a': A, 'b': B, 'c': C}


def curve(p0, *segs, n=24):
    """3차 곡선과 직선을 잇는다. 점 1개면 직선, 3개면 곡선."""
    out = [p0]
    for s in segs:
        p = out[-1]
        if len(s) == 1:
            out.append(s[0]); continue
        a, b, c = s
        for i in range(1, n + 1):
            t = i / n; u = 1 - t
            out.append(tuple(u**3*p[j] + 3*u*u*t*a[j] + 3*u*t*t*b[j] + t**3*c[j] for j in (0, 1)))
    return out


# hat-b.png 모양 (가운데 x=0, y는 위에서 아래로 0~46)
HORN_L = curve((-16.3, 24), ((-16.2, 16), (-16, 10), (-15.7, 5)), ((-14, 9.5), (-11.5, 13), (-7, 17.5)), ((-8, 24),))
DOME = curve((-17.8, 39), ((-18, 32), (-17.5, 27), (-16.3, 23)), ((-14.5, 18), (-10, 16.5), (0, 16.5)),
             ((10, 16.5), (14.5, 18), (16.3, 23)), ((17.5, 27), (18, 32), (17.8, 39)), ((8, 43), (-8, 43), (-17.8, 39)))
BAND = curve((-19.5, 36), ((-12, 42.2), (12, 42.2), (19.5, 36)), ((19.5, 41.5),), ((13, 47.4), (-13, 47.4), (-19.5, 41.5)), ((-19.5, 36),))
STAR = [(0, -1), (.29, -.36), (.95, -.31), (.45, .14), (.59, .81), (0, .46), (-.59, .81), (-.45, .14), (-.95, -.31), (-.29, -.36)]


def render(size, s, x0=BX, y0=BY, scale=None, full=False):
    small = size <= 48
    ss = 16 if small else (4 if size >= 512 else 8)
    scale = scale or size / BL
    W, k = size * ss, scale * ss
    P = lambda x, y: ((x - x0) * k, (y - y0) * k)
    snap = (lambda x, y: (round((x - x0) * scale) * ss, round((y - y0) * scale) * ss)) if small else P
    im = Image.new('RGBA', (W, W), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    lw = 1.5 * s['k']
    circle = lambda x, y, r, c, dd=None: (dd or d).ellipse([*P(x - r, y - r), *P(x + r, y + r)], fill=c)

    # 바탕 (둥근 네모 또는 꽉 찬 네모)
    bg = Image.new('RGBA', (W, W), (PURPLE if s['night'] else BLUE) + (255,))
    b = ImageDraw.Draw(bg)
    if s['night']:
        if not small: circle(179.5, 128, 122, MOON, b)   # 작은 크기에서는 뿔이 묻혀서 뺀다
        b.ellipse([*P(-160, 262), *P(150, 560)], fill=HILL); b.ellipse([*P(200, 268), *P(520, 560)], fill=HILL)
        b.rectangle([*P(-400, 336), *P(800, 900)], fill=HILL)
        if not small:
            for x, y, r in [(40, 60, 7), (322, 78, 7), (300, 34, 4.5), (62, 28, 4.5)]:
                b.polygon([P(x + a*r*1.25, y + c*r*1.25) for a, c in STAR], fill=GOLD)
            for x, y, r in [(37, 214, 15), (322, 214, 15)]:     # 동그란 도깨비불
                for q, c in ((1, FIRE), (.52, FIRE_IN)):
                    r2, yy = r*q, y + r*(1-q)*.6
                    b.polygon([P(*p) for p in curve((x, yy - r2*2.1), ((x + r2*.3, yy - r2*1.2), (x + r2, yy - r2*.8), (x + r2, yy)),
                              ((x + r2, yy + r2*1.33), (x - r2, yy + r2*1.33), (x - r2, yy)), ((x - r2, yy - r2*.8), (x - r2*.2, yy - r2*1.1), (x, yy - r2*2.1)))], fill=c)
    if full:
        im.paste(bg)
    else:
        m = Image.new('L', (W, W), 0)
        ImageDraw.Draw(m).rounded_rectangle([*P(*RECT[:2]), *P(*RECT[2:4])], radius=RECT[4]*k, fill=255)
        im.paste(bg, (0, 0), m)

    # T 안테나 (감투 뒤)
    hx, hb, ux, uy = s['hat']
    x1, y1, x2, y2, half = s['t']
    d.rounded_rectangle([*snap(x1, y1), *snap(x2, y2)], radius=9 * k, fill=BLACK)
    d.rectangle([*snap(hx - half, y2 - 4), *snap(hx + half, hb - 60)], fill=BLACK)

    # 몸 (원본처럼 아래 선에서 잘린다)
    cx, cy, R = s['head']
    body = Image.new('RGBA', (W, W), (0, 0, 0, 0)); bd = ImageDraw.Draw(body)
    circle(cx, cy, R + lw/2, GRAY, bd); circle(cx, cy, R - lw/2, WHITE, bd)
    bd.rectangle([0, P(0, 345.5 + .75)[1], W, W], fill=(0, 0, 0, 0))
    chord = (R*R - (345.5 - cy)**2) ** .5
    bd.rectangle([*P(cx - chord, 344.75), *P(cx + chord, 346.25)], fill=GRAY)
    im.alpha_composite(body)

    # 감투
    H = lambda x, y: P(hx + x*ux, hb + (y - 46)*uy)
    def shape(pts, c):
        q = [H(*p) for p in pts]
        d.polygon(q, fill=c)
        if size <= 16: return
        w = max(1, round(lw * k))
        d.line(q + [q[0], q[1]], fill=GRAY, width=w, joint='curve')
    shape(HORN_L, HORN); shape([(-x, y) for x, y in HORN_L], HORN)
    shape(DOME, TEAL)
    if size <= 16:      # 빨간 띠를 픽셀 두 줄에 딱 맞춘다
        l, bt = snap(hx - 19.5*ux, hb); rr = snap(hx + 19.5*ux, hb)[0]
        d.rectangle([l, bt - 2*ss, rr - 1, bt - 1], fill=RED)
    else:
        shape(BAND, RED)
    x, y = hx, hb + (28.8 - 46)*uy
    r = 5.6 * (ux + uy) / 2
    if size <= 16:
        l, t = snap(x - 21, y - 21); d.rectangle([l, t, l + 2*ss - 1, t + 2*ss - 1], fill=GOLD)
    else:
        circle(x, y, r * 1.17, GOLD_DARK); circle(x, y, r, GOLD)
        if not small:
            d.polygon([P(x + a*r*.92, y + c*r*.92) for a, c in STAR], fill=WHITE)

    # 눈, 손
    for ex, ey in s['eyes']:
        rx, ry = 9.6 * s['k'], 21.7 * s['k']
        if small:
            w, h = max(1, round(2*rx*scale)), max(2, round(2*ry*scale))
            l, t = round((ex - x0)*scale - w/2) * ss, round((ey - y0)*scale - h/2) * ss
            (d.rectangle if w <= 3 else d.ellipse)([l, t, l + w*ss - 1, t + h*ss - 1], fill=BLACK)
        else:
            d.ellipse([*P(ex - rx, ey - ry), *P(ex + rx, ey + ry)], fill=BLACK)
    for x, y, r in s['hands']:
        circle(x, y, r + lw/2, GRAY); circle(x, y, r - lw/2, WHITE)
    return im.resize((size, size), Image.BOX if small else Image.LANCZOS)


def phone(size, s):
    """폰용: 뿔·안테나·손이 모두 가운데 80% 원 안에 들어가게 줄인다."""
    cx, cy, far = s['far']
    sc = size * .40 / far
    return render(size, s, cx - size/2/sc, cy - size/2/sc, sc, full=True)


def apple(size, s):
    """아이폰용: 투명 없이 꽉 채우고, 둥근 모서리에 손과 안테나가 잘리지 않게 조금 줄인다."""
    span = BL / .84
    return render(size, s, 179.5 - span/2, 182 - span/2, size / span, full=True).convert('RGB')


def write_web(s):
    web = os.path.join(ROOT, 'web', 'icons')
    ims = {'favicon-16.png': render(16, s), 'favicon-32.png': render(32, s), 'apple-touch-icon.png': apple(180, s),
           'icon-192.png': render(192, s), 'icon-512.png': render(512, s), 'icon-maskable-512.png': phone(512, s).convert('RGB')}
    for n, im in ims.items():
        im.save(os.path.join(web, n), optimize=True)
    for p in (os.path.join(web, 'favicon.ico'), os.path.join(ROOT, 'web', 'favicon.ico')):
        render(48, s).save(p, format='ICO', sizes=[(16, 16), (32, 32), (48, 48)], append_images=[ims['favicon-16.png'], ims['favicon-32.png']])
    # 저장된 파일을 다시 열어 모은다. 아이폰·폰용은 실제로 잘리는 모양으로도 보인다
    op = lambda n: Image.open(os.path.join(web, n)).convert('RGBA')
    def cut(im, r):
        m = Image.new('L', (im.width*4,)*2, 0); ImageDraw.Draw(m).rounded_rectangle([0, 0, im.width*4-1, im.width*4-1], radius=r*im.width*4, fill=255)
        im = im.copy(); im.putalpha(m.resize(im.size, Image.LANCZOS)); return im
    ico = Image.open(os.path.join(web, 'favicon.ico'))
    icos = [ico.ico.getimage((n, n)).convert('RGBA') for n in (16, 32, 48)]
    z = lambda im, n: im.resize((n, n), Image.NEAREST)
    a, k = op('apple-touch-icon.png'), op('icon-maskable-512.png')
    items = [(20, 50, 'icon-512', op('icon-512.png')), (560, 50, 'icon-maskable-512', k), (1100, 50, 'maskable 둥글게', cut(k, .5).resize((360, 360), Image.LANCZOS)),
             (1100, 470, 'icon-192', op('icon-192.png')), (20, 620, 'apple-touch-icon 180', a), (220, 620, '아이폰 모서리', cut(a, .225)),
             (430, 620, 'favicon-32', op('favicon-32.png')), (560, 620, '32 확대', z(op('favicon-32.png'), 192)),
             (780, 620, 'favicon-16', op('favicon-16.png')), (890, 620, '16 확대', z(op('favicon-16.png'), 192)),
             (1110, 720, 'favicon.ico 16·32·48', icos[0]), (1140, 720, '', icos[1]), (1185, 720, '', icos[2])]
    out = Image.new('RGBA', (1490, 840), (245, 245, 245, 255)); d = ImageDraw.Draw(out)
    f = ImageFont.truetype('C:/Windows/Fonts/malgunbd.ttf', 17)
    for x, y, t, im in items:
        d.text((x, y - 28), t, font=f, fill=(40, 40, 40)); out.alpha_composite(im, (x, y))
    out.convert('RGB').save(os.path.join(HERE, 'final.png'), optimize=True)


def far_check(s):
    cx, cy, far = s['far']; hx, hb, ux, uy = s['hat']; x1, y1, x2, y2, _ = s['t']
    pts = [(x1, y1), (x2, y1)] + [(hx + sg*15.7*ux, hb - 41*uy) for sg in (-1, 1)]
    ds = [((x-cx)**2 + (y-cy)**2)**.5 for x, y in pts] + [((x-cx)**2 + (y-cy)**2)**.5 + r for x, y, r in s['hands']]
    return round(max(ds), 1), far


if __name__ == '__main__':
    if sys.argv[1:] == ['web']:
        write_web(C); sys.exit()
    for n, s in SETS.items():
        print(n, '가장 먼 점 / 안전 원 반지름', far_check(s))
        render(1024, s).save(os.path.join(HERE, f'icon-{n}.png'), optimize=True)
    web = lambda f: Image.open(os.path.join(ROOT, 'art', 'icons', f)).convert('RGBA')
    cols = [('지금', web('icon-512.png'), web('icon-maskable-512.png'), web('favicon-32.png'), web('favicon-16.png'), web('icon-192.png'))]
    for l, n in zip('가나다', 'abc'):
        s = SETS[n]
        cols.append((l, render(1024, s), phone(512, s), render(32, s), render(16, s), render(192, s)))
    CW, HH = 400, 1420
    out = Image.new('RGBA', (CW*4 + 130, HH), (245, 245, 245, 255)); d = ImageDraw.Draw(out)
    F = lambda n: ImageFont.truetype('C:/Windows/Fonts/malgunbd.ttf', n)
    for y, t in [(260, '큰 크기'), (610, '둥근 폰\n아이콘'), (815, '192'), (985, '실제 32·16'), (1110, '32 확대'), (1310, '16 확대')]:
        d.multiline_text((16, y), t, font=F(20), fill=(70, 70, 70), anchor='lm' if '\n' not in t else None)
    for i, (l, big, ph, i32, i16, i192) in enumerate(cols):
        x = 130 + i*CW; c = x + CW//2 - 10
        put = lambda im, y: out.alpha_composite(im, (c - im.width//2, y))
        d.text((c, 40), l, font=F(44), fill=(20, 20, 20), anchor='mm')
        put(big.resize((360, 360), Image.LANCZOS), 80)
        m = Image.new('L', (1024, 1024), 0); ImageDraw.Draw(m).ellipse([0, 0, 1023, 1023], fill=255)
        ph = ph.resize((240, 240), Image.LANCZOS); ph.putalpha(m.resize((240, 240), Image.LANCZOS)); put(ph, 470)
        put(i192.resize((192, 192)), 725)
        d.rectangle([c - 90, 945, c - 2, 1020], fill=(255, 255, 255)); d.rectangle([c, 945, c + 88, 1020], fill=(45, 45, 48))
        for bx in (c - 90, c):
            out.alpha_composite(i32, (bx + 8, 966)); out.alpha_composite(i16, (bx + 58, 974))
        put(i32.resize((192, 192), Image.NEAREST), 1030); put(i16.resize((176, 176), Image.NEAREST), 1230)
    out.convert('RGB').save(os.path.join(HERE, 'compare.png'), optimize=True)
