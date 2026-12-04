from pathlib import Path
import gzip,json,sys,subprocess
from PIL import Image,ImageDraw,ImageFont
root=Path(sys.argv[1]);font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',22)
with gzip.open(root/'native-traces.json.gz','rt') as f:data=json.load(f)
for name,rows in data['traces'].items():
 frames=[]
 for i,row in enumerate(rows[::6]):
  p=root/'frames'/name/f'{i:04d}.png';im=Image.open(p).convert('RGB');d=ImageDraw.Draw(im);d.rectangle((0,0,1280,93),fill='#111b27');d.rectangle((0,645,1280,720),fill='#111b27')
  d.text((25,12),'OPEN DELIRIUM++ / Arena hybrid / actual native 0.9.3',font=font,fill='#d4eef5')
  d.text((25,48),f"{row['time']:05.2f}s | {row['phase']}",font=font,fill='#f0cc85')
  s=row['network'];d.text((25,654),f"Arms {s[2]:.2f} / {s[3]:.2f}   Lock {int(s[10])}   Native balance {row['balancing']}   Fallen {row['fallen']}",font=font,fill='#a1e2ba')
  d.text((25,686),'SDK solver frames; provisional/hybrid data. Pickup pose jump is explicit test setup.',font=font,fill='#a7b9c8');im.save(p);frames.append(im)
 frames[0].save(root/(name+'.webp'),save_all=True,append_images=frames[1:],duration=100,loop=0,quality=65,method=4)
 frames[len(frames)//2].save(root/(name+'.png'))
 subprocess.run(['ffmpeg','-y','-loglevel','error','-framerate','10','-i',str(root/'frames'/name/'%04d.png'),'-c:v','libx264','-crf','24','-pix_fmt','yuv420p',str(root/(name+'.mp4'))],check=True)
print('Rendered four 18-second native-physics showcases at 1280x720.')
