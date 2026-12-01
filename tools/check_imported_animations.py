"""Check embedded original animation resources using only Python standard library."""
import pathlib, struct, zlib, math
root=pathlib.Path(__file__).resolve().parents[1]
assets=root/'crates/delirium-room/src/imported'
kv=(root/'crates/delirium-data/src/kv.map').read_bytes()
def val(i):
 r=kv[44+13*i:44+13*(i+1)]
 assert r[0]==0, (i,r[0])
 return struct.unpack_from('<Q',r,1)[0]
def u32(d,p):return struct.unpack_from('<I',d,p)[0]
def u16(d,p):return struct.unpack_from('<H',d,p)[0]
def ptr(x):
 assert x>>28==5,hex(x)
 return x&0xfffffff
def string(d,p):return d[p:d.index(0,p)].decode('ascii')
def resource(p):
 raw=p.read_bytes();assert raw[:4]==b'RSC\x05',p
 return zlib.decompress(raw[12:])
wanted={'get_up':['get_up_fast'],'get_up_back':['get_up_fast'],'move_player':['idle','walk','run','sprint'],'swimming':['idle','walk','run','sprint']}
for n in ['handgun','deagle','mp5k','ak47','rifle','shotgun','rocket']:wanted['gun@'+n]=['fire','reload']
n=0
for dictionary,names in wanted.items():
 d=resource(assets/(dictionary+'.wad'))
 count=u16(d,val(85));lst=ptr(u32(d,val(107))); found={}
 for i in range(count):
  a=ptr(u32(d,lst+4*i));name=string(d,ptr(u32(d,a+val(85)))).removeprefix('pack:/').removesuffix('.anim')
  if name in names:
   frames=u16(d,a+val(23));duration=struct.unpack_from('<f',d,a+val(55))[0]
   assert frames>=2 and math.isfinite(duration) and duration>0,(name,frames,duration)
   found[name]=(frames,duration)
 for name in names:
  assert name in found,(dictionary,name)
  frames,duration=found[name];print(f'{dictionary}/{name}: {frames} frames, {duration:.3f}s');n+=1
resource(assets/'player.wft')
print(f'PASS: {n} original clips and the source skeleton resource. This checks assets, not runtime retargeting.')
