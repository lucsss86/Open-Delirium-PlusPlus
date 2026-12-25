import ctypes as C, sys, math, json
L=C.CDLL(sys.argv[1]); P=C.c_void_p; I=C.c_int; F=C.c_float; V=C.POINTER(F); S=C.c_char_p
def fn(n,r,a):
    f=getattr(L,n); f.restype=r; f.argtypes=a; return f
def ok(r):
    assert r>=0,r
    return r
ok(fn('nm_unlock_own',I,[S])(None))
own=fn('nm_own_character',I,[P,I]); b=C.create_string_buffer(own(None,0)); own(b,len(b))
ok(fn('nm_init_character',I,[S])(b.value))
build=fn('nm_build_from_character',P,[S])(b.value)
world=fn('nm_world_create',P,[])()
ok(fn('nm_world_add_floor',I,[P,F,F,F,F])(world,0,0,0,60))
agent=fn('nm_agent_create',P,[P,V,F,F])(build,None,0,1)
assert agent
count=fn('nm_agent_part_count',I,[P])(agent)
read=fn('nm_agent_get_part_transforms',I,[P,V,I]); frames=(F*(count*7))()
hull=fn('nm_agent_set_collider_hull',I,[P,I,V,I])
move=fn('nm_agent_set_collider_transform',I,[P,I,V,V])
reset=fn('nm_agent_reset_collider',I,[P,I])
step=fn('nm_world_step_agents',I,[P,C.POINTER(P),I,F,I]); agents=(P*1)(agent)
ok(fn('nm_agent_task_balance',I,[P,P,S,V])(agent,world,b'*',None))
verts=(F*24)(*[v for x in (-.06,.06) for y in (-.08,.08) for z in (-.06,.06) for v in (x,y,z)])
read(agent,frames,count); before=list(frames)
ok(hull(agent,16,verts,8))
ok(move(agent,16,(F*3)(.03,0,0),(F*4)(0,0,0,1)))
read(agent,frames,count); assert max(abs(a-b) for a,b in zip(before,frames))<1e-6,'collider teleported body'
assert hull(agent,16,verts,3)<0
trace=[]
for t in range(180):
    angle=.2*math.sin(t/20)
    ok(move(agent,16,(F*3)(.03*math.sin(t/20),0,0),(F*4)(0,0,math.sin(angle/2),math.cos(angle/2))))
    if t==90:
        ok(fn('nm_agent_apply_impulse',I,[P,I,V,V])(agent,0,(F*3)(*frames[:3]),(F*3)(12,0,0)))
    ok(step(world,agents,1,1/60,1)); assert read(agent,frames,count)==count
    assert all(math.isfinite(v) for v in frames)
    assert max(abs(v) for j,v in enumerate(frames) if j%7<3)<50
    if t%30==0: trace.append({'tick':t,'pelvis':list(frames[:3]),'hand':list(frames[112:115])})
ok(reset(agent,16))
for t in range(30): ok(step(world,agents,1,1/60,1))
print(json.dumps({'frames':210,'no_body_teleport':True,'trace':trace,'reset':True},indent=2))
fn('nm_agent_destroy',None,[P])(agent);fn('nm_world_destroy',None,[P])(world);fn('nm_build_destroy',None,[P])(build)
