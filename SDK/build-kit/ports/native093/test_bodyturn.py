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
def case(target,upper=False,moving=False,ownership=False):
 w=fn('nm_world_create',P,[])();ok(fn('nm_world_add_floor',I,[P,F,F,F,F])(w,0,0,0,60));a=fn('nm_agent_create',P,[P,V,F,F])(build,None,0,1);assert a
 agents=(P*1)(a);fr=(F*147)();st=(F*8)();ticks=0
 def step():
  nonlocal ticks
  ok(stepfn(w,agents,1,1/60,1));assert read(a,fr,21)==21 and all(math.isfinite(x) for x in fr);assert status(a,st,8)==8;ticks+=1
 def submit():ok((velocity if moving else direction)(a,(F*3)(-math.sin(target),math.cos(target),0)))
 try:
  ok(fn('nm_agent_task_balance',I,[P,P,S,V])(a,w,b'*',None))
  for _ in range(180):step()
  start=list(fr);head=start[87:91]
  ok(cfg(a,int(upper),(F*7)(.6,1.2,1,.5,12,1.5,.5),7));submit();read(a,fr,21);assert list(fr)==start,'turn input teleported the body'
  peak_motion=0;peak_rate=0
  if moving:ok(fn('nm_agent_set_stick',I,[P,I,F,F,F])(a,1,-math.sin(target)*.03,math.cos(target)*.03,0))
  for i in range(600):
   submit()
   if moving and i==150:ok(fn('nm_agent_apply_impulse',I,[P,I,V,V])(a,0,(F*3)(*fr[:3]),(F*3)(-math.sin(target)*6,math.cos(target)*6,0)))
   step();assert bal(a)==1 and fallen(a)==0 and fr[2]>.6,('balance lost',target,upper,i,list(st))
   peak_motion=max(peak_motion,math.dist(start[:2],list(fr[:2])));peak_rate=max(peak_rate,abs(st[4]));assert abs(st[4])<=.6001
  measured=head_change(head,list(fr[87:91]));err=abs(st[3])
  if upper:assert abs(st[2])<.18 and measured>.25,(list(st),measured)
  else:assert err<.23,(target,list(st))
  if moving:assert peak_motion>.01,peak_motion
  result=dict(target_yaw=target,upper_only=upper,moving=moving,final_pelvis_yaw=st[2],final_error=err,head_yaw_change=measured,max_translation_m=peak_motion,max_requested_rate=peak_rate)
  if ownership:
   # With no requested torso twist, BodyTurn must leave PSAnimateStable's
   # spine layer available instead of claiming unused joints.
   ok(cfg(a,0,(F*7)(.6,1.2,1,0,12,1.5,.5),7))
   ps=fn('nm_agent_psanimate_configure',I,[P,I,V,I]);pc=fn('nm_agent_psanimate_joint_count',I,[P])(a)
   pp=fn('nm_agent_psanimate_joint_part',I,[P,I]);sp=[i for i in range(pc) if 7<=pp(a,i)<=10]
   ok(ps(a,2,(F*8)(.6,0,1,.1,.15,3,.5,0),8))
   ok(fn('nm_agent_psanimate_weights',I,[P,V,I])(a,(F*pc)(*[int(i in sp) for i in range(pc)]),pc));aa=[0.]*(pc*3)
   for i in sp:aa[i*3]=.02
   pa=fn('nm_agent_psanimate_angles',I,[P,V,I,I]);pe=fn('nm_agent_psanimate_effective_weights',I,[P,V,I]);pw=(F*pc)()
   before_spine=relative_torso_up(fr)
   for _ in range(60):
    submit();ok(pa(a,(F*len(aa))(*aa),pc,1));step();assert bal(a)==1 and fallen(a)==0
   ok(pe(a,pw,pc));assert all(pw[i]>.1 for i in sp)
   spine_motion=math.dist(before_spine,relative_torso_up(fr));assert spine_motion>.015,spine_motion
   result['psanimate_spine_motion']=spine_motion
   ok(fn('nm_agent_psanimate_stop',I,[P,I])(a,1));ok(cfg(a,0,(F*7)(.6,1.2,1,.5,12,1.5,.5),7));submit();step()
   result['psanimate_spine_coexistence']=True
   assert direction(a,(F*3)(0,0,1))<0 and direction(a,(F*3)(float('nan'),1,0))<0
   assert cfg(a,3,None,0)<0 and cfg(a,0,(F*7)(-1,1,1,.5,12,1,.5),7)<0
   ok(lock(a,1));step();assert st[5]==0 and st[7]==1
   ok(lock(a,0));submit();step();assert st[5]>.01
   # Default streaming input expires; the stopped yaw owner releases safely.
   for _ in range(60):step()
   assert st[5]==0 and st[7]==8
   submit();step();assert st[5]>.01
   ok(fn('nm_agent_task_shot_force',I,[P,P,S,I,V,V,F,F])(a,w,b'*',9,(F*3)(*fr[63:66]),(F*3)(0,-1,0),30,.1));step();assert st[5]==0
   ok(stop(a));step();assert st[0]==0 and st[5]==0
   result.update(lock_preemption=True,timeout_release=True,reaction_preemption=True,invalid_input_rejected=True)
  result['physics_frames']=ticks;return result
 finally:
  fn('nm_agent_destroy',None,[P])(a);fn('nm_world_destroy',None,[P])(w)
try:
 cases=[case(math.pi/2,ownership=True),case(-math.pi/4),case(math.pi/4,upper=True),case(math.pi/4,moving=True)]
 print(json.dumps(dict(behaviour='BodyTurn',cases=cases,physics_frames=sum(c['physics_frames'] for c in cases),no_transform_teleport=True,balanced_during_requested_turns=True),indent=2))
finally:fn('nm_build_destroy',None,[P])(build)
