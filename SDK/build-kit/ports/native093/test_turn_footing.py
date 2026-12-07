#!/usr/bin/env python3
"""Real body/DBM regression for authored procedural turning."""
import ctypes as C,json,math,sys
from pathlib import Path
l=C.CDLL(str(Path(sys.argv[1]).resolve()));P=C.c_void_p;I=C.c_int;F=C.c_float;V=C.POINTER(F);S=C.c_char_p
def fn(n,r,args):
 f=getattr(l,n);f.restype=r;f.argtypes=args;return f
error=fn('nm_last_error',I,[P,I])
def ok(v):
 if v<0:
  b=C.create_string_buffer(4096);error(b,len(b));raise AssertionError(b.value.decode())
 return v
ok(fn('nm_unlock_own',I,[S])(None));own=fn('nm_own_character',I,[P,I]);b=C.create_string_buffer(own(None,0));own(b,len(b));ok(fn('nm_init_character',I,[S])(b.value));build=fn('nm_build_from_character',P,[S])(b.value)
cfg=fn('nm_agent_bodyturn_configure',I,[P,I,V,I]);direction=fn('nm_agent_bodyturn_direction',I,[P,V]);velocity=fn('nm_agent_bodyturn_velocity',I,[P,V]);status=fn('nm_agent_bodyturn_status',I,[P,V,I]);lock=fn('nm_agent_bodyturn_lock',I,[P,I]);stop=fn('nm_agent_bodyturn_stop',I,[P])
stepfn=fn('nm_world_step_agents',I,[P,C.POINTER(P),I,F,I]);read=fn('nm_agent_get_part_transforms',I,[P,V,I]);bal=fn('nm_agent_is_balancing',I,[P]);fallen=fn('nm_agent_has_fallen',I,[P])
def wrap(x):return math.atan2(math.sin(x),math.cos(x))
def head_change(a,b):
 ax,ay,az,aw=-a[0],-a[1],-a[2],a[3];bx,by,bz,bw=b
 x=bw*ax+bx*aw+by*az-bz*ay;y=bw*ay-bx*az+by*aw+bz*ax;z=bw*az+bx*ay-by*ax+bz*aw;w=bw*aw-bx*ax-by*ay-bz*az
 return math.atan2(2*(w*z+x*y),1-2*(y*y+z*z))
def relative_torso_up(fr):
 v=[fr[84+j]-fr[j] for j in range(3)];q=[-fr[3],-fr[4],-fr[5]];w=fr[6]
 cross=lambda a,b:[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]
 t=[2*x for x in cross(q,v)];u=cross(q,t);r=[v[i]+w*t[i]+u[i] for i in range(3)];n=math.sqrt(sum(x*x for x in r));return [x/n for x in r]

w=fn('nm_world_create',P,[])();ok(fn('nm_world_add_floor',I,[P,F,F,F,F])(w,0,0,0,60))
a=fn('nm_agent_create',P,[P,V,F,F])(build,None,0,1);actors=(P*1)(a);fr=(F*147)();st=(F*8)();support=(F*8)()
sup=fn('nm_agent_support_status',I,[P,V,I])
def tick():
 ok(stepfn(w,actors,1,1/60,1));ok(read(a,fr,21));ok(status(a,st,8));ok(sup(a,support,8))
try:
 ok(fn('nm_agent_task_balance',I,[P,P,S,V])(a,w,b'*',None))
 for _ in range(180):tick()
 initial=list(fr);base=[fr[23],fr[44]];peaks=[0.,0.];one=0;both=0;air=0
 ok(cfg(a,0,None,0))
 for i in range(900):
  ok(direction(a,(F*3)(-1,0,0)));tick()
  assert bal(a)==1 and fallen(a)==0 and fr[2]>.60,('lost balance',i,list(st))
  for j,k in enumerate([3,6]):peaks[j]=max(peaks[j],fr[k*7+2]-base[j])
  if int(support[1]) in (1,2):one+=1
  elif int(support[1])==3:both+=1
  else:air+=1
 assert max(peaks)>.025,peaks
 assert one>10,(one,both,air)
 assert abs(st[3])<.23,list(st)
 print(json.dumps(dict(physics_frames=1080,peak_foot_lift_m=peaks,single_foot_support_frames=one,double_foot_support_frames=both,no_foot_contact_frames=air,heading_error_rad=abs(st[3]),balanced=True),indent=2))
finally:
 fn('nm_agent_destroy',None,[P])(a);fn('nm_world_destroy',None,[P])(w);fn('nm_build_destroy',None,[P])(build)
