#!/usr/bin/env python3
"""Real SDK physics smoke tests for native perception, bracing and quadrupeds."""
import ctypes as C, json, math
from pathlib import Path
l=C.CDLL(str(Path(__import__('sys').argv[1]).resolve()));P=C.c_void_p;F=C.c_float;I=C.c_int;V=C.POINTER(F);S=C.c_char_p

def f(n,r,args):
 x=getattr(l,n);x.restype=r;x.argtypes=args;return x
err=f('nm_last_error',I,[P,I])
def ok(x):
 if x<0:
  b=C.create_string_buffer(2048);err(b,2048);raise AssertionError(b.value)
 return x
ok(f('nm_unlock_own',I,[S])(None))
own=f('nm_own_character',I,[P,I]);b=C.create_string_buffer(own(None,0));own(b,len(b));ok(f('nm_init_character',I,[S])(b.value))
w=f('nm_world_create',P,[])();ok(f('nm_world_add_floor',I,[P,F,F,F,F])(w,0,0,0,60))
create=f('nm_animal_create',P,[P,I,V,F,I]);step=f('nm_animal_step',I,[P,P,F]);read=f('nm_animal_frames',I,[P,V,I]);destroy=f('nm_animal_destroy',None,[P]);state=f('nm_animal_state',I,[P,P,I]);hit=f('nm_animal_hit',I,[P,I,V,V,F])
report=[]
for mode in [0,1]:
 for i in range(f('nm_animal_count',I,[])()):
  a=create(w,i,(F*3)(0,0,0),0,mode)
  if not a:ok(-1)
  n=read(a,None,0);out=(F*n)();samples=[]
  for frame in range(180):
   if frame==60:ok(hit(a,11,(F*3)(0,0,1),(F*3)(35,0,0),15))
   ok(step(a,w,1/60));assert read(a,out,n)==n
   assert all(math.isfinite(x) for x in out),(i,mode,frame)
   if frame in [59,179]:samples.append(list(out[:3]))
  text=C.create_string_buffer(2048);state(a,text,2048)
  report.append(dict(index=i,mode=mode,parts=n//7,trace=samples,state=text.value.decode()))
  destroy(a)

build=f('nm_build_from_character',P,[S])(b.value)
a=f('nm_agent_create',P,[P,V,F,F])(build,None,0,1)
ok(f('nm_agent_task_balance',I,[P,P,S,V])(a,w,b'*',None))
step=f('nm_world_step_agents',I,[P,C.POINTER(P),I,F,I]);agents=(P*1)(a)
read=f('nm_agent_get_part_transforms',I,[P,V,I]);frames=(F*147)()
for i in range(120):ok(step(w,agents,1,1/60,1))
read(a,frames,21);chest=[(frames[14*7+j]+frames[18*7+j])/2 for j in range(3)]
left=[frames[16*7+j] for j in range(3)]
ok(f('nm_agent_hazard_awareness',I,[P,I,I])(a,1,1))
boxes=f('nm_world_set_boxes',I,[P,V,I]);stat=f('nm_agent_hazard_status',I,[P,V,I]);netstat=f('nm_agent_network_status',I,[P,V,I]);hs=(F*8)();ns=(F*12)();trace=[]
for i in range(65):
 pos=[chest[0],chest[1]+2-i*2/60,chest[2]]
 ok(boxes(w,(F*13)(*pos,0,0,0,1,.3,.15,.35,0,-2,0),1))
 ok(step(w,agents,1,1/60,1));ok(stat(a,hs,8));ok(netstat(a,ns,12));read(a,frames,21)
 assert all(math.isfinite(x) for x in frames)
 trace.append(dict(frame=i,hazard=list(hs),network=list(ns),hand=list(frames[16*7:16*7+3])))
assert any(t['hazard'][3]>0 for t in trace),'no autonomous impact'
assert any(max(t['hazard'][5:7])>0 for t in trace),'no dynamic brace'
assert any(max(t['network'][2:4])>.02 for t in trace),'no muscle ownership'


# A higher-priority owner preempts both native hazard arm phases.
ok(f('nm_agent_network_lock',I,[P,I])(a,1));ok(step(w,agents,1,1/60,1));ok(stat(a,hs,8));ok(netstat(a,ns,12))
assert list(hs)[5:7]==[0.0,0.0] and ns[10]==1 and ns[2]==0 and ns[3]==0
# All upstream extra messages remain available, including partial-parameter flags.
extras=['electrocute','hardConstraint','injury','teeter','stumble','staggerFall','smartFall','balancerCollisionsReaction','injuredOnGround','learnedCrawl','yanked','dragged','dangle','carried','buoyancy','animPose','armsWindmill','spineTwist','wave','breathe','softKeyframe','splitBody','shootDodge','armHang','crushReaction']
lookup=f('nm_message_find',I,[S])
assert all(lookup(n.encode())>=0 for n in extras)
f('nm_agent_destroy',None,[P])(a);f('nm_build_destroy',None,[P])(build);f('nm_world_destroy',None,[P])(w)
print(json.dumps({'animals':report,'animal_frames':14*180,'registered_extras':len(extras),'hazard_frames':len(trace),'autonomous_impact':True,'dynamic_brace_frames':sum(max(t['hazard'][5:7])>0 for t in trace),'max_arm_weight':max(max(t['network'][2:4]) for t in trace),'ownership_preemption':True},indent=2))
