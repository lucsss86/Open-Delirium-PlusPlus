#!/usr/bin/env python3
"""Actual native physics/ABI regression, not a pose mock."""
import ctypes as C,json,math,sys
from pathlib import Path
l=C.CDLL(str(Path(sys.argv[1]).resolve()));P=C.c_void_p;F=C.c_float;I=C.c_int;V=C.POINTER(F);S=C.c_char_p
def fn(n,r,args):
    f=getattr(l,n);f.restype=r;f.argtypes=args;return f
error=fn('nm_last_error',I,[P,I])
def ok(r):
    if r<0:
        b=C.create_string_buffer(4096);error(b,4096);raise AssertionError(b.value.decode())
    return r
ok(fn('nm_unlock_own',I,[S])(None));own=fn('nm_own_character',I,[P,I]);buf=C.create_string_buffer(own(None,0));own(buf,len(buf));ok(fn('nm_init_character',I,[S])(buf.value))
build=fn('nm_build_from_character',P,[S])(buf.value);w=fn('nm_world_create',P,[])();ok(fn('nm_world_add_floor',I,[P,F,F,F,F])(w,0,0,0,60))
a=fn('nm_agent_create',P,[P,V,F,F])(build,None,0,1);assert a
ok(fn('nm_agent_task_balance',I,[P,P,S,V])(a,w,b'*',None));agents=(P*1)(a)
stepfn=fn('nm_world_step_agents',I,[P,C.POINTER(P),I,F,I]);read=fn('nm_agent_get_part_transforms',I,[P,V,I]);fr=(F*147)()
cfg=fn('nm_agent_psanimate_configure',I,[P,I,V,I]);angles=fn('nm_agent_psanimate_angles',I,[P,V,I,I]);weights=fn('nm_agent_psanimate_weights',I,[P,V,I])
status=fn('nm_agent_psanimate_status',I,[P,V,I]);effective=fn('nm_agent_psanimate_effective_weights',I,[P,V,I]);base=fn('nm_agent_psanimate_base_angles',I,[P,V,I])
pose=fn('nm_agent_psanimate_pose',I,[P,V,I]);lock=fn('nm_agent_psanimate_lock',I,[P,I]);stop=fn('nm_agent_psanimate_stop',I,[P,I]);override=fn('nm_agent_psanimate_override_reactions',I,[P,I])
bal=fn('nm_agent_is_balancing',I,[P]);fallen=fn('nm_agent_has_fallen',I,[P]);n=fn('nm_agent_psanimate_joint_count',I,[P])(a);assert n==20
part=fn('nm_agent_psanimate_joint_part',I,[P,I]);parts=[part(a,i) for i in range(n)];upper=[i for i,p in enumerate(parts) if p in [14,15,18,19]];lower=[i for i,p in enumerate(parts) if 1<=p<=10]
st=(F*8)();ew=(F*n)();bv=(F*(n*3))();ticks=0
params=lambda timeout=.5,share=1:(F*8)(.8,12,1,.1,.15,3,timeout,share)
def step():
    global ticks
    ok(stepfn(w,agents,1,1/60,1));assert read(a,fr,21)==21;assert all(math.isfinite(x) for x in fr)
    assert status(a,st,8)==8 and effective(a,ew,n)==n;ticks+=1
def submit(t=0):
    v=[0.0]*(n*3)
    for i in upper:v[i*3]=.4+.15*math.sin(3*t)
    ok(angles(a,(F*len(v))(*v),n,1))
try:
    for _ in range(180):step()
    assert bal(a)==1 and fallen(a)==0
    ok(base(a,bv,n));old_base=bytes(bv);old_frames=list(fr)
    ok(cfg(a,0,params(),8));ok(weights(a,(F*n)(*[int(i in upper) for i in range(n)]),n));submit()
    ok(base(a,bv,n));assert bytes(bv)==old_base;read(a,fr,21);assert list(fr)==old_frames
    before=[list(fr[16*7:16*7+3]),list(fr[20*7:20*7+3])];motion=0;weight=0
    for j in range(240):
        submit(j/60);step();assert bal(a)==1 and fallen(a)==0 and fr[2]>.6
        assert all(ew[i]==0 for i in lower);weight=max(weight,max(ew))
        motion=max(motion,*[math.dist(before[k],list(fr[p*7:p*7+3])) for k,p in enumerate([16,20])])
    assert motion>.03 and weight>.1
    # Pose translations never teleport body parts.
    v=list(fr)
    for k in range(21):
        for axis in range(3):v[k*7+axis]+=10000
    old=list(fr);ok(pose(a,(F*147)(*v),21));read(a,fr,21);assert list(fr)==old
    bad=list(v);bad[3:7]=[0]*4;assert pose(a,(F*147)(*bad),21)<0
    invalid=list(params());invalid[0]=float('nan');assert cfg(a,0,(F*8)(*invalid),8)<0
    assert cfg(a,7,None,0)<0 and override(a,1)<0 and part(a,-1)<0 and angles(a,(F*3)(0,0,0),1,1)<0
    ok(cfg(a,1,params(0),8));ok(weights(a,(F*n)(*([1]*n)),n));ok(angles(a,(F*(n*3))(),n,1))
    for _ in range(45):step()
    assert all(ew[i]==0 for i in lower) and bal(a)==1
    ok(cfg(a,2,params(0,0),8));ok(angles(a,(F*(n*3))(),n,1))
    for _ in range(30):step()
    assert any(ew[i]>.1 for i in lower) and bal(a)==1;ok(override(a,1));ok(override(a,0))
    ok(cfg(a,2,params(0,1),8));step();assert all(ew[i]==0 for i in lower)
    ok(cfg(a,0,params(.08),8));submit()
    for _ in range(180):step()
    assert int(st[7])&4 and max(ew)==0
    ok(cfg(a,0,params(),8));submit()
    for _ in range(15):step()
    assert max(ew)>.01;ok(lock(a,1));step();assert int(st[7])&1 and max(ew)==0
    ok(lock(a,0));submit();step()
    ok(fn('nm_agent_network_enable',I,[P,I])(a,1));hazard=fn('nm_agent_network_hazard',I,[P,I,V,I]);ns=(F*12)()
    for _ in range(60):
        chest=[(fr[14*7+j]+fr[18*7+j])/2 for j in range(3)];chest[1]+=.32
        ok(hazard(a,7,(F*14)(*chest,0,-1,0,0,0,0,10,100,0,1,0),14));submit();step()
    ok(fn('nm_agent_network_status',I,[P,V,I])(a,ns,12));assert max(ns[2:4])>.05 and all(ew[i]==0 for i in upper)
    ok(hazard(a,0,None,0));ok(fn('nm_agent_network_enable',I,[P,I])(a,0));submit()
    ok(fn('nm_agent_task_shot_force',I,[P,P,S,I,V,V,F,F])(a,w,b'*',9,(F*3)(*fr[9*7:9*7+3]),(F*3)(0,-1,0),30,.1));step()
    assert int(st[7])&2 and max(ew)==0;ok(stop(a,1));step();assert st[0]==0 and max(ew)==0
    # Existing FOLLOW contract: host supplies state and applies returned forces.
    w2=fn('nm_world_create',P,[])();b=fn('nm_agent_create',P,[P,V,F,F])(build,None,0,1)
    try:
        ok(fn('nm_world_add_floor',I,[P,F,F,F,F])(w2,0,0,0,60));ok(fn('nm_agent_set_mode',I,[P,I])(b,1));read(b,fr,21);fixed=list(fr)
        rows=[]
        for k in range(21):rows+=fixed[k*7:k*7+7]+[0]*6
        states=(F*len(rows))(*rows);setstates=fn('nm_agent_set_part_states',I,[P,V,I]);drives=fn('nm_agent_get_part_drives',I,[P,V,I]);dr=(F*126)();bs=(P*1)(b)
        ok(setstates(b,states,21));ok(stepfn(w2,bs,1,1/60,1));assert drives(b,dr,21)==21;prior=list(dr)
        ok(cfg(b,2,params(0,0),8));ok(weights(b,(F*n)(*[int(i in upper) for i in range(n)]),n));v=[0.]*(n*3)
        for i in upper:v[i*3]=.4
        read(b,fr,21);old=list(fr);ok(angles(b,(F*len(v))(*v),n,1));read(b,fr,21);assert list(fr)==old
        for _ in range(30):
            ok(setstates(b,states,21));ok(stepfn(w2,bs,1,1/60,1));assert drives(b,dr,21)==21 and all(math.isfinite(x) for x in dr)
        drive_delta=max(abs(x-y) for x,y in zip(prior,dr));assert drive_delta>1e-4
    finally:
        fn('nm_agent_destroy',None,[P])(b);fn('nm_world_destroy',None,[P])(w2)
    print(json.dumps(dict(behaviour='PSAnimateStable',physics_frames=ticks+31,balanced_animation_frames=240,maximum_hand_motion_m=motion,maximum_animation_weight=weight,
        follow_mode_drive_difference=drive_delta,three_balance_modes=True,no_pose_teleport=True,native_target_input_isolation=True,
        stale_input_fade=True,hazard_arm_priority=True,native_shot_priority=True,lock_preemption=True,invalid_input_rejected=True),indent=2))
finally:
    fn('nm_agent_destroy',None,[P])(a);fn('nm_world_destroy',None,[P])(w);fn('nm_build_destroy',None,[P])(build)
