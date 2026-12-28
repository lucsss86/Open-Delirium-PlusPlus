import ctypes as C, math, json, sys
from pathlib import Path
lib=C.CDLL(str(Path(sys.argv[1]).resolve()));P=C.c_void_p;I=C.c_int;F=C.c_float;S=C.c_char_p;V=C.POINTER(F)
def fn(n,ret,args):
 f=getattr(lib,n);f.restype=ret;f.argtypes=args;return f
err=fn('nm_last_error',I,[P,I])
def ok(v):
 if v<0:
  b=C.create_string_buffer(2048);err(b,2048);raise RuntimeError(b.value.decode())
 return v
ok(fn('nm_unlock_own',I,[S])(None))
own=fn('nm_own_character',I,[P,I]);buf=C.create_string_buffer(own(None,0));own(buf,len(buf));g=buf.value
ok(fn('nm_init_character',I,[S])(g)); build=fn('nm_build_from_character',P,[S])(g)
world=fn('nm_world_create',P,[])()
ok(fn('nm_world_add_floor',I,[P,F,F,F,F])(world,0,0,0,60))
create=fn('nm_agent_create',P,[P,V,F,F])
step=fn('nm_world_step_agents',I,[P,C.POINTER(P),I,F,I])
read=fn('nm_agent_get_part_transforms',I,[P,V,I])
policy=fn('nm_agent_social_policy',I,[P,I])
mask=fn('nm_agent_social_grip_mask',I,[P])
enable=fn('nm_agent_network_enable',I,[P,I])
hazard=fn('nm_agent_hazard_awareness',I,[P,I,I])
setstate=fn('nm_agent_set_part_states',I,[P,V,I])
destroy=fn('nm_agent_destroy',None,[P])
def pose(a):
 f=(F*147)();ok(read(a,f,21));return [list(f[k*7:k*7+7]) for k in range(21)]
def place(a,frames,delta,velocity):
 packed=[]
 for f in frames:
  packed.extend([f[i]+delta[i] for i in range(3)]+f[3:]+list(velocity)+[0,0,0])
 ok(setstate(a,(F*273)(*packed),21))
def scenario(group,contact,axis=1,amount=.13):
 a=create(build,None,0,1);b=create(build,(F*3)(4,0,0),0,2)
 agents=(P*2)(a,b)
 try:
  for x in [a,b]:
   ok(enable(x,1));ok(hazard(x,1,2))
  ok(policy(a,1));ok(policy(b,group))
  pa,pb=pose(a),pose(b)
  # Shift the second Fred as a whole to overlap a palm with the pelvis.
  offset=tuple(amount if i==axis else 0 for i in range(3)) if contact else (3,0,0)
  delta=[pa[16][i]-pb[0][i]+offset[i] for i in range(3)]
  place(a,pa,(0,0,0),(0,1.3,0));place(b,pb,delta,(0,0,0))
  ok(step(world,agents,2,1/60,1))
  result=mask(a)
  ok(policy(b,0));ok(step(world,agents,2,1/60,1))
  assert mask(a)==0,'grip retained across policy change'
  return result
 finally:
  destroy(a);destroy(b)
assert scenario(2,True)==0,'enemy grip'
assert scenario(1,False)==0,'remote grip'
# Contact geometry is fixture-dependent; a positive same-group grip is required.
assert any(scenario(1,True,axis,amount)&1 for axis in (1,0,2) for amount in (.09,.13,.17,.21)), 'no same-group palm grip'
print('social grip: enemy and remote rejected; same-group palm grip established; policy change releases')
