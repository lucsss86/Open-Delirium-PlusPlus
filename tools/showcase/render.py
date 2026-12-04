#!/usr/bin/env python3
"""Diagnostic renderer of recorded SDK frames; never generates physical motion.
Procedural capsules/boxes visualize the bundled no-game rig, not GTA assets.
"""
from pathlib import Path
import argparse,gzip,json,math
import numpy as np
from PIL import Image,ImageDraw,ImageFont
W,H=800,500
FONT='/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf'
def font(n,bold=False):return ImageFont.truetype(FONT.replace('.ttf','-Bold.ttf') if bold else FONT,n)
def quat(q):
    x,y,z,w=q
    return np.array([[1-2*(y*y+z*z),2*(x*y-z*w),2*(x*z+y*w)],[2*(x*y+z*w),1-2*(x*x+z*z),2*(y*z-x*w)],[2*(x*z-y*w),2*(y*z+x*w),1-2*(x*x+y*y)]])
CAM=np.array([3.3,4.5,2.5]);LOOK=np.array([0,0,.85]);Z=(CAM-LOOK);Z/=np.linalg.norm(Z);X=np.cross([0,0,1],Z);X/=np.linalg.norm(X);Y=np.cross(Z,X)
def project(p):
    p=np.array(p)-LOOK
    return (int(354+np.dot(p,X)*190),int(283-np.dot(p,Y)*190))
def shade(c,k):return tuple(max(0,min(255,int(x*k))) for x in c)
def draw_scene(row,rig,title):
    im=Image.new('RGB',(W,H),'#101923');d=ImageDraw.Draw(im)
    d.rectangle((0,74,W,408),fill='#182633')
    for t in np.linspace(-1.5,1.5,13):
        d.line([project([t,-1.5,0]),project([t,1.5,0])],fill='#314451')
        d.line([project([-1.5,t,0]),project([1.5,t,0])],fill='#314451')
    d.text((24,15),'OPEN DELIRIUM++',font=font(18,True),fill='#b6e2ed')
    d.text((24,42),title,font=font(16),fill='white')
    d.text((655,18),f"{row['time']:05.2f} s",font=font(21,True),fill='white')
    body=np.array(row['frames']).reshape(21,7);net=row['network'];shapes=[]
    # Simple orthographic capsule/box depiction, driven only by physical frames.
    for i,(v,part) in enumerate(zip(body,rig)):
        p=v[:3];r=quat(v[3:]);col=(87,166,188) if i<13 else (106,183,199)
        if i==12:col=(239,189,116)
        if i in [14,15,16,18,19,20]:
            importance=net[2 if i<18 else 3];col=tuple(int(a*(1-importance)+b*importance) for a,b in zip(col,(110,239,165)))
        if 'boxed' in part:
            half=np.array(part['boxed']);verts=[p+r@(half*np.array([a,b,c])) for a in [-1,1] for b in [-1,1] for c in [-1,1]]
            for face in [[0,1,3,2],[4,6,7,5],[0,4,5,1],[2,3,7,6],[0,2,6,4],[1,5,7,3]]:
                points=[verts[j] for j in face];normal=np.cross(points[1]-points[0],points[2]-points[0]);normal/=max(np.linalg.norm(normal),1e-8)
                brightness=.55+.35*abs(np.dot(normal,np.array([.3,.6,.74])))
                shapes.append((np.dot(np.mean(points,axis=0),Z),'poly',[project(x) for x in points],shade(col,brightness),0))
        else:
            axis=r@np.array([0,part.get('half',0),0]);rad=max(2,int(part['radius']*190))
            shapes.append((np.dot(p,Z),'capsule',[project(p-axis),project(p+axis)],col,rad))
    for _,kind,points,col,rad in sorted(shapes,key=lambda s:s[0]):
        if kind=='poly':d.polygon(points,fill=col,outline=shade(col,1.12))
        else:
            d.line(points,fill=shade(col,.62),width=rad*2+2)
            for x,y in points:d.ellipse((x-rad-1,y-rad-1,x+rad+1,y+rad+1),fill=shade(col,.62))
            d.line(points,fill=col,width=max(1,int(rad*1.65)))
            for x,y in points:d.ellipse((x-rad*.82,y-rad*.82,x+rad*.82,y+rad*.82),fill=col)
    if row['marker']:
        x,y=project(row['marker']);c='#f1ce7b';d.ellipse((x-9,y-9,x+9,y+9),outline=c,width=2);d.line((x-14,y,x+14,y),fill=c);d.line((x,y-14,x,y+14),fill=c)
        d.text((24,382),'Crosshair = supplied target; not a colliding prop',font=font(12),fill=c)
    d.rounded_rectangle((566,100,780,296),radius=10,fill='#0e1922',outline='#344d5d')
    labels=['Idle','Disturbed','Airborne','Fallen','Get-up request']
    d.text((583,113),'LIVE NATIVE STATUS',font=font(12,True),fill='#91b9ca')
    d.text((583,139),labels[int(net[0])],font=font(18,True),fill='#ffffff')
    for j,(label,value) in enumerate([('Left arm',net[2]),('Right arm',net[3])]):
        y=180+j*36;d.text((583,y-6),label,font=font(12),fill='white');d.rectangle((651,y,761,y+7),fill='#34414a');d.rectangle((651,y,651+110*min(1,max(0,value)),y+7),fill='#6eefa5')
    d.text((583,252),f"Support {int(net[1])}   Lock {int(net[10])}",font=font(13),fill='#f2ca81')
    d.text((583,274),f"Balance {row['balancing']}  Fallen {row['fallen']}",font=font(12),fill='#b6cbd6')
    d.rectangle((0,408,W,H),fill='#101923')
    d.text((24,420),row['phase'],font=font(16,True),fill='#f2ca81' if 'PICKUP' in row['phase'] else '#c7e6ee')
    d.text((24,451),'Actual SDK trace | provisional data | 21 physical parts | 60 Hz solver',font=font(12),fill='#9bb1bf')
    d.text((24,474),'Diagnostic rendering; not captured game footage or an original-game parity test.',font=font(11),fill='#8299a8')
    return im

def render(root):
    with gzip.open(root/'native-traces.json.gz','rt') as f:data=json.load(f)
    titles={'placement':'01 / Source ArmPlacement through native muscles','ownership':'02 / Ownership, expiry and fresh requests','recovery':'03 / Assisted pickup and same-body balance'}
    posters=[]
    for name in ['placement','ownership','recovery']:
        rows=data['traces'][name];frames=[]
        for row in rows[::6]:frames.append(draw_scene(row,data['character']['build'],titles[name]))
        frames[0].save(root/(name+'.webp'),save_all=True,append_images=frames[1:],duration=100,loop=0,quality=75,method=4)
        idx={'placement':300,'ownership':240,'recovery':220}[name]
        poster=draw_scene(rows[idx],data['character']['build'],titles[name]);poster.save(root/(name+'.png'));posters.append(poster)
    # Quantitative trace plot uses the full 60 Hz samples, not rendered interpolation.
    import matplotlib;matplotlib.use('Agg')
    import matplotlib.pyplot as plt
    plt.style.use('dark_background');fig,axes=plt.subplots(3,1,figsize=(10,7),layout='constrained')
    for ax,name in zip(axes,['placement','ownership','recovery']):
        rows=data['traces'][name];t=[r['time'] for r in rows]
        if name!='recovery':
            ax.plot(t,[r['network'][2] for r in rows],label='left arm request',color='#6eefa5');ax.plot(t,[r['network'][3] for r in rows],label='right arm request',color='#7dbce8')
            if name=='ownership':ax.step(t,[r['network'][10] for r in rows],label='external lock',color='#eeba7a',where='post')
            ax.set_ylabel('Importance / lock');ax.set_ylim(-.04,1.08)
        else:
            ax.plot(t,[r['frames'][2] for r in rows],label='pelvis height (m)',color='#7dbce8');ax.step(t,[r['balancing'] for r in rows],label='native balance active',color='#6eefa5',where='post')
            ax.axvline(3.25,color='#eeba7a',linestyle='--',label='external pickup setup');ax.set_ylabel('Metres / flag')
        ax.set_title(titles[name],loc='left',fontsize=11);ax.grid(alpha=.15);ax.legend(loc='upper right',fontsize=8,ncol=3)
    axes[-1].set_xlabel('Native simulation time (seconds)');fig.savefig(root/'measurements.png',dpi=130);plt.close(fig)
if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('directory',nargs='?',default='docs/showcase');a=p.parse_args();render(Path(a.directory))
