#!/usr/bin/env python3
"""Knock down a native body, then test supported same-agent balance restoration.
Pose placement represents external pickup test setup, not a get-up algorithm.
No actor recreation, synthetic fallen flag, or get-up/restore task is used.
"""
from pathlib import Path
import argparse, ctypes as C, json, math

def run(path, character=None, profile=None):
    lib=C.CDLL(str(Path(path).resolve()));P=C.c_void_p;I=C.c_int;F=C.c_float;S=C.c_char_p;V=C.POINTER(F)
    def fn(name,restype,args):
        f=getattr(lib,name);f.restype=restype;f.argtypes=args;return f
    error=fn('nm_last_error',I,[P,I])
    def ok(v):
        if v<0:
            b=C.create_string_buffer(4096);error(b,4096);raise AssertionError(b.value.decode())
        return v
    assert fn('nm_core_version',I,[])()==903
    assert fn('nm_number_schema',I,[])()==1107
    missing=ok(fn('nm_unlock_own',I,[S])(Path(profile).read_bytes() if profile else None))
    assert fn('nm_numbers_are_provisional',I,[])()==1
    own=fn('nm_own_character',I,[P,I]);n=own(None,0);buf=C.create_string_buffer(n);own(buf,n)
    text=Path(character).read_bytes() if character else buf.value
    ok(fn('nm_init_character',I,[S])(text))
    build=fn('nm_build_from_character',P,[S])(text);assert build
    world=fn('nm_world_create',P,[])();assert world
    ok(fn('nm_world_add_floor',I,[P,F,F,F,F])(world,0,0,0,60))
    agent=fn('nm_agent_create',P,[P,V,F,F])(build,None,0,1);assert agent
    count=fn('nm_agent_part_count',I,[P])(agent);assert count==21,count
    ok(fn('nm_agent_task_balance',I,[P,P,S,V])(agent,world,b'*',None))
    frames=(F*(count*7))();read=fn('nm_agent_get_part_transforms',I,[P,V,I])
    step=fn('nm_world_step_agents',I,[P,C.POINTER(P),I,F,I]);agents=(P*1)(agent)
    trace=[]
    try:
        for i in range(180):
            ok(step(world,agents,1,1/60,1));assert read(agent,frames,count)==count
            assert all(math.isfinite(x) for x in frames),f'nonfinite frame {i}'
            assert max(abs(x) for j,x in enumerate(frames) if j%7<3)<50,f'escaped frame {i}'
            if i in [0,59,119,179]:trace.append({'frame':i+1,'pelvis':list(frames[:3]),'head':list(frames[84:87])})
        assert frames[2]>0.65 and frames[86]>1.35, "balancer did not remain upright"
        upright=list(frames)
        enable=fn('nm_agent_network_enable',I,[P,I]);ok(enable(agent,0))
        fallen=fn('nm_agent_has_fallen',I,[P]);balancing=fn('nm_agent_is_balancing',I,[P])
        p=(F*3)(*frames[12*7:12*7+3]);v=(F*3)(180,0,0)
        ok(fn('nm_agent_apply_impulse',I,[P,I,V,V])(agent,12,p,v))
        for i in range(480):
            ok(step(world,agents,1,1/60,1))
            if fallen(agent):break
        knock_frames=i+1
        assert read(agent,frames,count)==count
        was_fallen=fallen(agent)
        assert was_fallen==1,'fixture never physically knocked the character down'
        ok(enable(agent,1))
        # Simulate externally lifting the SAME body upright: supplied part states,
        # zero velocities, same native agent, no task or get-up request.
        rows=[]
        for j in range(count):rows+=upright[j*7:j*7+7]+[0.0]*6
        data=(F*len(rows))(*rows)
        ok(fn('nm_agent_set_part_states',I,[P,V,I])(agent,data,count))
        support=fn('nm_agent_support_status',I,[P,V,I]);v=(F*8)();first_support=None;first_recovery=None
        for i in range(180):
            ok(step(world,agents,1,1/60,1));ok(support(agent,v,8))
            if v[0]>0.5 and first_support is None:first_support=i
            if fallen(agent)==0 and balancing(agent)==1 and first_recovery is None:first_recovery=i
        assert first_support is not None and first_recovery is not None
        assert first_recovery<=first_support+1,(first_support,first_recovery)
        assert read(agent,frames,count)==count
        assert fallen(agent)==0 and balancing(agent)==1 and frames[2]>.65,'same-body supported recovery failed'
        return {'same_agent_support_recovery':True,'first_eligible_frame':first_support,'first_recovery_frame':first_recovery,'fixed_wait_frames':0,'physically_fallen_before':was_fallen,'fallen_after':fallen(agent),'balancing_after':balancing(agent),'pelvis_after':list(frames[:3]),'physics_frames':360+knock_frames}
    finally:
        fn('nm_agent_destroy',None,[P])(agent);fn('nm_world_destroy',None,[P])(world);fn('nm_build_destroy',None,[P])(build)

if __name__=='__main__':
    ap=argparse.ArgumentParser();ap.add_argument('sdk');ap.add_argument('--character');ap.add_argument('--profile');a=ap.parse_args()
    print(json.dumps(run(a.sdk,a.character,a.profile),indent=2))

