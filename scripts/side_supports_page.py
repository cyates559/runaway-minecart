import math,sys
o=[]
def r(c,x,y,w,h): return f'<rect class="{c}" x="{x:.1f}" y="{y:.1f}" width="{w:.1f}" height="{h:.1f}"/>'
def beam(c,x1,y1,x2,y2,w):
    d=math.hypot(x2-x1,y2-y1); a=-(y2-y1)/d*w/2; b=(x2-x1)/d*w/2
    p=[(x1+a,y1+b),(x2+a,y2+b),(x2-a,y2-b),(x1-a,y1-b)]
    return f'<polygon class="{c}" points="'+' '.join(f'{x:.1f},{y:.1f}' for x,y in p)+'"/>'
def t(x,y,s,a='start',b=False): return f'<text class="lbl" x="{x}" y="{y}" text-anchor="{a}"'+(' font-weight="600"' if b else '')+f'>{s}</text>'
def arr(x1,y1,x2,y2,m=1,both=False): return f'<line class="dim" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" marker-end="url(#a{m})"'+(f' marker-start="url(#a{m})"' if both else '')+'/>'
def fig(n,w,h,label,body,cap):
    return f'''<figure><div class="scroll"><svg viewBox="0 0 {w} {h}" role="img" aria-label="{label}">
<defs><marker id="a{n}" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0,0 L10,5 L0,10 z" fill="currentColor"/></marker></defs>
{chr(10).join(body)}
</svg></div><figcaption>{cap}</figcaption></figure>'''

# 1: bent beside bracket, 40 px = 1 m
def track(cx,y):  # y = top of cap/arm
    b=[]
    for s in(-18,18): b.append(r('t',cx+s-6,y-12,12,12))
    b.append(r('tie',cx-27,y-17,54,5))
    for s in(-18,18): b.append(r('rail',cx+s-2.5,y-23,5,6))
    return b
b=[t(170,24,'Today: held from below (a bent)','middle',True),t(570,24,'New: held from the side (a bracket)','middle',True)]
b+=[r('rockf',20,380,310,20),beam('g',122,210,218,350,7),beam('g',218,210,122,350,7),r('t',116,122,12,262),r('t',212,122,12,262),r('t',116,110,108,12)]+track(170,110)
b+=[t(245,92,'track'),t(245,120,'cap'),arr(242,116,227,116),t(245,180,'post'),arr(242,176,227,176),t(245,290,'X brace'),arr(242,286,190,300),t(170,416,'hall floor','middle')]
b+=['<path class="rockf" d="M420,50 L478,50 L482,120 L477,200 L483,290 L478,380 L760,380 L760,400 L420,400 Z"/>']
b+=[beam('g',470,222,590,122,11),r('g',446,110,170,12)]+track(562,110)
b+=[t(650,92,'track'),t(650,120,'arm'),arr(647,116,619,116),t(650,180,'strut'),arr(647,176,540,170),t(650,260,'open air,'),t(650,276,'no posts'),
    t(414,120,'socket','end'),arr(416,116,443,116),t(414,226,'strut foot','end'),arr(416,222,465,222),t(449,330,'rock','middle'),t(449,345,'wall','middle'),t(620,416,'hall floor, far below','middle')]
F1=fig(1,780,425,'Left, a bent: two posts and a cap holding the track up from the floor. Right, a bracket: an arm out of the rock wall with a slanting strut under it, holding the track from the side with open air below.',b,
 'Both look along the track. Left, the weight goes <b>down</b> two posts to the floor. Right, it goes <b>sideways</b> into the wall: the arm stops the track falling, and the strut stops the arm bending. Arm + strut = one bracket. The track on top is the same either way.')

# 2: along a wall, 10 px = 1 m
b=[r('rockw',20,40,720,210),r('rockf',20,250,720,14)]
Y=lambda x:110+(x-20)*0.12
for i in range(18):
    x=40+i*40; y=Y(x); h=(250-y)/10
    if h>8: b+=[r('g',x-2.5,y+10,5,20),r('g',x-4,y+5,8,7)]
    else: b+=[r('t',x-2.5,y+10,5,250-y-8),r('t',x-4,y+5,8,7)]
b+=[beam('t',20,Y(20)+2,740,Y(740)+2,4),beam('rail',20,Y(20)-2,740,Y(740)-2,3)]
sw=20+60/0.12
b+=[f'<line class="dim" x1="{sw}" y1="60" x2="{sw}" y2="250"/>',t(270,62,'on brackets: the floor is over 8 m down','middle',True),t(632,62,'on bents','middle',True),t(632,78,'the floor is close','middle'),
 t(54,215,'nothing on the floor'),arr(sw-14,Y(sw)+12,sw-14,249,2,True),t(sw-20,215,'8 m','end'),t(270,92,'rock wall, right behind the track','middle'),
 arr(40,280,80,280,2,True),t(90,284,'4 m between supports'),t(738,284,'hall floor','end')]
F2=fig(2,760,292,'A track running down along a hall wall, seen from inside the hall. Where the floor is more than 8 m down it sits on brackets; where the floor is nearer it sits on ordinary bents.',b,
 'The same wall seen from out in the hall, with the track running downhill to the right. You see each bracket end-on, so its arm and strut look like a short peg. In the pane’s suggestion, brackets are used when the wall is within about 4 m of the track and the floor is more than 8 m down; everywhere else keeps posts. The 4 m spacing is today’s for bents; nobody has picked one for brackets yet.')

# 3: helix core; 9 px = 1 m, R 20 m, 15 m fall per turn
cx=225; s=9; top=80
b=[t(cx,24,'Sliced down the middle','middle',True),t(615,24,'From above','middle',True),r('rockf',15,372,420,14)]
R=20*s
pts=[(1,top),(-1,top+67),(1,top+135),(-1,top+202)]
for (a,ya),(c,yc) in zip(pts,pts[1:]): b.append(f'<line class="ghost" x1="{cx+a*R}" y1="{ya}" x2="{cx+c*R}" y2="{yc}"/>')
for sd in(-1,1):
    i,j=cx+sd*17.4*s,cx+sd*15*s
    for k in range(5):
        y0=66+k*61; b+=[beam('g',i,y0,j,y0+61,2.5),beam('g',j,y0,i,y0+61,2.5),beam('g',i,y0,j,y0,3)]
    b+=[r('t',i-2.5,62,5,312),r('t',j-2.5,62,5,312)]
for a,y in pts:
    x=cx+a*R; b+=[beam('g',cx+a*17.4*s,y+26,x+a*4,y+8,3.5),beam('g',cx+a*15*s,y+7,x+a*9,y+7,4),r('tie',x-7,y+2,14,3),r('rail',x-5,y-2,3,4),r('rail',x+2,y-2,3,4)]
b+=[t(cx,200,'empty middle','middle'),arr(cx-R,352,cx+R,352,3,True),r('bg',cx-72,344,144,15),t(cx,356,'40 m across (36 to 90)','middle'),
 t(cx,104,'core','middle'),arr(cx+18,100,cx+14*s,96),arr(cx-18,100,cx-14*s,96),t(cx,268,'arm + strut','middle'),arr(cx-36,264,cx-18.6*s,294),t(cx,402,'hall floor','middle')]
b=[x.replace('#a1)','#a3)') for x in b]
px,py,q=615,200,6
b+=[f'<circle class="ringt" cx="{px}" cy="{py}" r="{20*q}"/>']
for k in range(24):
    a=k*math.pi/12; c_,s_=math.cos(a),math.sin(a)
    b.append(beam('g',px+15*q*c_,py+15*q*s_,px+21.2*q*c_,py+21.2*q*s_,3))
for rr in(17.4,15):
    b.append(f'<circle class="ringg" cx="{px}" cy="{py}" r="{rr*q}"/>')
    for k in range(24):
        a=k*math.pi/12; b.append(r('t',px+rr*q*math.cos(a)-2.5,py+rr*q*math.sin(a)-2.5,5,5))
b+=[f'<circle class="ringr" cx="{px}" cy="{py}" r="{20.45*q}"/>',f'<circle class="ringr" cx="{px}" cy="{py}" r="{19.55*q}"/>',
 t(px,190,'core: a ring of','middle'),t(px,206,'posts just inside','middle'),t(px,222,'the track','middle'),
 t(px,352,'track (the outer ring)','middle'),arr(px,340,px,324,3)]
F3=fig(3,760,412,'Left, a helix sliced in half: a ring-shaped timber tower stands just inside the spiral and arms with struts reach out to hold each turn. Right, the same from above: the track circle outside, the ring of core posts inside it, arms between them.',b,
 'A helix is a spiral of track, with each turn passing over the one below. Posts straight down from an upper turn would brush the cart on the turn beneath, so the <b>core</b> stands inside the spiral and holds every turn with arms: it is a wall bracket with a timber tower in place of the rock. Real helixes are 36 to 90 m across, so I drew the core as a ring hugging the track, since a thin tower in the centre would need arms 18 m long or more. That shape is my reading; the pane hasn’t settled it.')

# 4: hall words, not to scale
b=['<path class="rockf" d="M20,40 L130,40 L130,82 L20,82 Z"/>','<path class="rockf" d="M20,112 L130,112 L130,260 L500,260 L640,300 L740,300 L740,325 L20,325 Z"/>','<path class="rockf" d="M610,40 L740,40 L740,272 L640,272 L610,260 Z"/>']
yy=lambda x:106+(x-130)*(150/250)
for x in(160,200,240,280,320):
    y=yy(x); b+=[r('t',x-3,y+6,6,262-y-6),r('t',x-6,y+3,12,6)]
b+=[f'<polyline class="line" points="20,106 130,106 380,256 500,256 640,296 740,296"/>','<line class="dim" x1="130" y1="50" x2="610" y2="50"/>',
 t(370,30,'open to the sky: no roof','middle'),t(370,66,'a roofed hall has rock across here','middle'),
 t(75,30,'rim','middle'),t(675,30,'rim','middle'),t(75,66,'rock','middle'),t(300,130,'trestle: a row of bents'),arr(297,127,246,158,4),
 t(400,200,'touch-down'),arr(425,206,390,250,4),t(440,280,'track on the floor','middle'),t(520,200,'cutting'),arr(545,206,560,262,4),t(75,132,'tunnel mouth','middle')]
F4=fig(4,760,335,'A hall with no roof seen from the side: the track comes out of a tunnel mouth high in the left wall, crosses on a trestle, touches down on the floor, then leaves through a cutting, a ramp dug into the floor.',b,
 'The words in the pane’s other three questions, in one hall (not to scale). A <b>cutting</b> is a trench ramp dug into the floor, so the track can go from lying on the floor to diving under it. A <b>floor pass</b> would come in at floor level and cross with no trestle at all.')

html=f'''<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>Side supports: every piece and its name</title>
<meta name="claude:search" content="A reference page with four labelled diagrams of timber that holds minecart track from the side: a wall bracket (arm, strut, socket) beside an ordinary trestle bent, brackets along a hall wall, a helix core seen in section and from above, and a hall with its rim, touch-down and cutting. Includes a plain-words guide to the design question and a glossary. Companion to a page on mine timber names.">
<style>
:root{{color-scheme:light dark}}:root[data-theme=light]{{color-scheme:light}}:root[data-theme=dark]{{color-scheme:dark}}
body{{font:16px/1.5 system-ui,sans-serif;max-width:860px;margin:2rem auto;padding:0 1rem;background:Canvas;color:CanvasText}}
h1{{font-size:1.6rem;line-height:1.15}}h2{{font-size:1.2rem;margin-top:2.2rem}}
figure{{margin:1rem 0 2rem}}.scroll{{overflow-x:auto}}svg{{width:100%;min-width:640px;height:auto;display:block}}
figcaption{{font-size:.93rem;margin-top:.5rem}}
dl{{display:grid;grid-template-columns:max-content minmax(0,1fr);gap:.4rem 1rem}}dt{{font-weight:600}}dd{{margin:0}}
.wide{{grid-template-columns:minmax(0,15rem) minmax(0,1fr);gap:.8rem 1.2rem}}
@media(max-width:600px){{dl,.wide{{grid-template-columns:minmax(0,1fr);gap:.1rem}}dd{{margin-bottom:.7rem}}}}
.t{{fill:#9c6a3c;stroke:currentColor}}.g{{fill:#d99a4e;stroke:currentColor}}.t,.g,.rail,.tie{{stroke-width:.8}}
.rail{{fill:#b7bcc8;stroke:currentColor}}.tie{{fill:#7a4f2a;stroke:currentColor}}
.rockf{{fill:#8b8f96;fill-opacity:.4;stroke:currentColor;stroke-width:1.2}}.rockw{{fill:#8b8f96;fill-opacity:.16}}
.lbl{{font-size:12.5px;fill:currentColor}}.dim{{stroke:currentColor;stroke-dasharray:3 3;fill:none}}
.ghost{{stroke:#b7bcc8;stroke-width:3;stroke-dasharray:7 5}}.bg{{fill:Canvas}}
.ringt{{fill:none;stroke:#7a4f2a;stroke-width:8}}.ringg{{fill:none;stroke:#d99a4e;stroke-width:2}}.ringr{{fill:none;stroke:#b7bcc8;stroke-width:1.6}}
.line{{fill:none;stroke:#7a4f2a;stroke-width:5}}
</style></head><body>
<h1>Side supports: every piece and its name</h1>
<p>Everything the game builds today holds the track up from <b>underneath</b>. A side support holds it from <b>beside</b>: timber reaching out from a rock wall, or from a tower inside a spiral. None of these are built yet.</p>
<h2>A bracket holds track off a wall</h2>{F1}
<h2>Where brackets would take over from posts</h2>{F2}
<h2>A core does the same job inside a helix</h2>{F3}
<h2>What each answer to the “Side support” question means</h2>
<dl class="wide">
<dt>Helix core, and brackets along hall walls</dt><dd>Build both: the second and third drawings. The track may also run close along a hall’s wall, which the rules so far don’t allow.</dd>
<dt>Helix core only, for now</dt><dd>Build the third drawing. Wall brackets are written down for a later round.</dd>
<dt>Also in tunnels and shafts</dt><dd>Both, plus brackets outside halls: anywhere a wall is near and the ground is far, such as a tunnel crossing a deep pit.</dd>
<dt>Something else</dt><dd>You describe it, and the pane asks one follow-up.</dd>
</dl>
<h2>The other words in those questions</h2>{F4}
<h2>Glossary</h2>
<dl>
<dt>side support</dt><dd>Anything that holds the track from beside it. Brackets and the helix core are the two kinds.</dd>
<dt>bracket</dt><dd>One arm and one strut, fixed to a rock wall.</dd>
<dt>arm</dt><dd>The level timber that sticks out under the track. It does the job a cap does in a bent.</dd>
<dt>strut</dt><dd>The slanting timber under the arm, from its outer end back down to the wall. A knee brace is a small one.</dd>
<dt>socket</dt><dd>The hole in the rock that the arm’s end sits in.</dd>
<dt>core</dt><dd>The timber tower inside a helix, with arms out to every turn.</dd>
<dt>bent</dt><dd>Today’s support: two posts and a cap, standing on the floor. A row of them is a trestle.</dd>
<dt>helix</dt><dd>A spiral of track going down, each turn above the next.</dd>
<dt>hall</dt><dd>A big cave room the track passes through. An open hall has no roof.</dd>
<dt>rim</dt><dd>The top edge of an open hall’s walls, where the rock stops and the sky starts.</dd>
<dt>touch-down</dt><dd>Where a trestle gets so low that the track meets the floor.</dd>
<dt>cutting</dt><dd>A trench ramp dug into the floor for the track to leave by.</dd>
</dl>
<p>The everyday timber words (set, post, cap, girt, stringer, crib) are in <a href="https://claude.ai/artifact/5dxrFQRw6QtngS5F7cXRoW">Mine timber: every piece and its name</a>.</p>
</body></html>'''
open(sys.argv[1],'w',encoding='utf-8',newline='\n').write(html)
