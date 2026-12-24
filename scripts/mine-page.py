# The page of places without captions (round mine-1): drag to turn, a button shows the answers.
#   cargo run --release -p minecart_gen --example mine -- --seed 3 --n 4 --layers 2:4 --json places.json
#   python scripts/mine-page.py places.json screenshots/mine-1/index.html
# It takes the first two places of each kind, unpicked, in a fixed shuffled order.
import json, os, sys
d=json.load(open(sys.argv[1]))
pick={}
for p in d: pick.setdefault(p['kind'],[]).append(p)
two=[(k,p) for k in ('Cavern','Chasm','Shaft','Tunnels') for p in pick[k][:2]]
order=[5,0,6,3,1,4,7,2]
names={'Cavern':'Spaghetti cavern','Chasm':'Chasm','Shaft':'Shaft','Tunnels':'Tunnel ground'}
data=[dict(kind=names[two[i][0]],id=two[i][1]['id'],lines=[dict(t=l['from'] and l['to'],way=[[round(v,1) for v in w] for w in l['way']]) for l in two[i][1]['lines']]) for i in order]
for a,x in zip('ABCDEFGH',data): print(a,x['kind'],x['id'],len(x['lines']))
html='''<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Can you tell the places apart?</title>
<style>
:root{--bg:#f3f1ec;--ink:#26241f;--soft:#6d685d;--card:#fffdf8;--line:#d9d4c7}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--ink);font:16px/1.5 "Segoe UI",system-ui,sans-serif}
main{max-width:1500px;margin:0 auto;padding:28px 24px 48px}h1{font-size:28px;margin:0 0 6px;text-wrap:balance}
p{margin:0 0 10px;max-width:72ch}.soft{color:var(--soft)}
.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(min(100%,460px),1fr));gap:16px;margin-top:20px}
figure{margin:0;background:var(--card);border:1px solid var(--line);border-radius:8px;overflow:hidden}
canvas{display:block;width:100%;aspect-ratio:4/3;cursor:grab;touch-action:none}canvas:active{cursor:grabbing}
figcaption{display:flex;justify-content:space-between;align-items:center;padding:8px 14px;border-top:1px solid var(--line);min-height:44px}
figcaption b{font-size:20px}.kind{visibility:hidden;font-weight:600}.shown .kind{visibility:visible}
button{font:inherit;padding:8px 16px;border:1px solid var(--ink);background:var(--ink);color:var(--card);border-radius:6px;cursor:pointer;margin-top:18px}
button:focus-visible,canvas:focus-visible{outline:3px solid #2f7fb8;outline-offset:2px}
ul{margin:0 0 10px;padding-left:20px;max-width:72ch}
</style><main>
<h1>Eight places of the new mine</h1>
<p>Each drawing is all the track in one place, about 220 m across. There is no rock yet. Two of the eight are of each kind:</p>
<ul><li><b>Spaghetti cavern:</b> tangled track</li><li><b>Chasm:</b> long sweeps along two walls, with bridges across</li><li><b>Shaft:</b> lines winding down one round hole</li><li><b>Tunnel ground:</b> nearly straight track, side by side</li></ul>
<p>Drag a drawing to turn it. Which is which?</p>
<p class="soft">Nobody picked these: they are the first two of each kind in the test window, 250 m or so down. Thick coloured lines run right through the place; thin grey ones are the links between them, or lines that begin or join here.</p>
<div class="grid" id="g"></div><button id="b">Show the answers</button></main>
<script>
const D=__DATA__,H=['#c8452f','#2f7fb8','#3b8f4e','#c98a12','#7d4fb0','#b8437f'];
const g=document.getElementById('g');
D.forEach((p,n)=>{const f=document.createElement('figure');f.innerHTML='<canvas tabindex="0" aria-label="Drawing '+'ABCDEFGH'[n]+', drag to turn"></canvas><figcaption><b>'+'ABCDEFGH'[n]+'</b><span class="kind">'+p.kind+'</span></figcaption>';g.append(f);
const c=f.querySelector('canvas');let yaw=.6,tilt=1.0;
function draw(){const r=devicePixelRatio||1,W=c.clientWidth,Q=c.clientHeight;c.width=W*r;c.height=Q*r;const x=c.getContext('2d');x.scale(r,r);x.lineCap='round';
const k=Math.min(W/330,Q/250),cy=Math.cos(yaw),sy=Math.sin(yaw),ct=Math.cos(tilt),st=Math.sin(tilt);
const P=(a,y)=>{const u=a[0]*cy-a[2]*sy,v=a[0]*sy+a[2]*cy;return[W/2+u*k,Q/2+(v*st-y*ct)*k,v*ct+y*st]};
let S=[],t=0;p.lines.forEach(l=>{const col=l.t?H[t++%H.length]:'#8c867a';
for(let i=1;i<l.way.length;i++){const a=P(l.way[i-1],l.way[i-1][1]),b=P(l.way[i],l.way[i][1]);S.push([(a[2]+b[2])/2,a,b,col,l.t?3.2:1.9])}});
S.sort((a,b)=>a[0]-b[0]);const z0=S[0][0],z1=S[S.length-1][0];
for(const pass of S){const[z,a,b,col,w]=pass,n=.45+.55*(z-z0)/(z1-z0);x.strokeStyle='#fffdf8';x.lineWidth=w+3;x.lineCap='butt';x.beginPath();x.moveTo(a[0],a[1]);x.lineTo(b[0],b[1]);x.stroke();x.lineCap='round';x.globalAlpha=n;x.strokeStyle=col;x.lineWidth=w;x.beginPath();x.moveTo(a[0],a[1]);x.lineTo(b[0],b[1]);x.stroke();x.globalAlpha=1}
x.strokeStyle='#26241f';x.lineWidth=1.5;x.beginPath();x.moveTo(14,Q-14);x.lineTo(14+50*k,Q-14);x.stroke();x.fillStyle='#6d685d';x.font='13px Segoe UI,sans-serif';x.fillText('50 m',14,Q-20)}
let o=null;c.onpointerdown=e=>{o=[e.clientX,e.clientY];c.setPointerCapture(e.pointerId)};c.onpointerup=c.onpointercancel=()=>o=null;
c.onpointermove=e=>{if(!o)return;yaw-=(e.clientX-o[0])*.01;tilt=Math.max(.02,Math.min(1.55,tilt+(e.clientY-o[1])*.008));o=[e.clientX,e.clientY];draw()};
c.onkeydown=e=>{const m={ArrowLeft:[.15,0],ArrowRight:[-.15,0],ArrowUp:[0,.1],ArrowDown:[0,-.1]}[e.key];if(m){e.preventDefault();yaw+=m[0];tilt=Math.max(.02,Math.min(1.55,tilt+m[1]));draw()}};
new ResizeObserver(draw).observe(c)});
const b=document.getElementById('b');b.onclick=()=>{b.textContent=g.classList.toggle('shown')?'Hide the answers':'Show the answers'};
</script></html>'''.replace('__DATA__',json.dumps(data,separators=(',',':')))
os.makedirs(os.path.dirname(sys.argv[2]) or '.',exist_ok=True)
open(sys.argv[2],'w',encoding='utf-8').write(html)
