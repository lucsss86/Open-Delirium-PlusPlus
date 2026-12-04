#!/usr/bin/env python3
"""Execute the actual compiled SDK and ragdoll solver; no Godot mock runtime."""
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
        network_enable=fn('nm_agent_network_enable',I,[P,I])
        hazard=fn('nm_agent_network_hazard',I,[P,I,V,I])
        status=fn('nm_agent_network_status',I,[P,V,I]);state=(F*12)()
        lock=fn('nm_agent_network_lock',I,[P,I])
        ok(network_enable(agent,1))
        hand_before=[list(frames[16*7:16*7+3]),list(frames[20*7:20*7+3])]
        target=[(frames[14*7+j]+frames[18*7+j])/2 for j in range(3)]
        target[1]+=.32
        packet=(F*14)(*target,0,-1,0,0,0,0,10,100,0,1,0)
        max_placement=0.0
        for j in range(120):
            ok(hazard(agent,7,packet,14));ok(step(world,agents,1,1/60,1))
            assert status(agent,state,12)==12
            max_placement=max(max_placement,state[2],state[3])
        assert read(agent,frames,count)==count and all(math.isfinite(x) for x in frames)
        hand_after=[list(frames[16*7:16*7+3]),list(frames[20*7:20*7+3])]
        hand_delta=max(math.dist(x,y) for x,y in zip(hand_before,hand_after))
        assert max_placement>.05, 'native ArmPlacement never took ownership'
        assert hand_delta>.03, f'no actual muscular hand response: {hand_delta}'
        assert frames[2]>.6, 'protection collapsed the native balancer'
        ok(lock(agent,1));ok(step(world,agents,1,1/60,1));status(agent,state,12)
        assert state[10]==1 and state[2]==0 and state[3]==0, 'external task did not preempt protection'
        for _ in range(20):ok(step(world,agents,1,1/60,1))
        ok(lock(agent,0));ok(step(world,agents,1,1/60,1));status(agent,state,12)
        assert state[2]==0 and state[3]==0,'stale hazard survived a long ownership lock'
        ok(hazard(agent,0,None,0));ok(network_enable(agent,0))
        before=list(frames)
        point=(F*3)(*frames[:3]);impulse=(F*3)(12,0,0)
        ok(fn('nm_agent_apply_impulse',I,[P,I,V,V])(agent,0,point,impulse))
        for i in range(30):ok(step(world,agents,1,1/60,1))
        assert read(agent,frames,count)==count and all(math.isfinite(x) for x in frames)
        assert max(abs(x-y) for x,y in zip(before,frames))>1e-4,'no physical response'
        # Actual native ShotTask must preempt the network without a host lock.
        ok(network_enable(agent,1));ok(hazard(agent,7,packet,14))
        point=(F*3)(*frames[9*7:9*7+3]);direction=(F*3)(0,-1,0)
        ok(fn('nm_agent_task_shot_force',I,[P,P,S,I,V,V,F,F])(agent,world,b'*',9,point,direction,100,1))
        ok(step(world,agents,1,1/60,1));status(agent,state,12)
        assert state[10]==1 and state[2]==0 and state[3]==0,'native ShotTask did not preempt network'
        return {'stale_hazard_expiry':True,'native_shot_preemption':True,'core':903,'schema':1107,'provisional':True,'unresolved_nonphysics_slots':missing,'body_parts':count,'physics_frames':353,'native_arm_placement_max':max_placement,'hand_motion_metres':hand_delta,'external_preemption':True,'trace':trace,'impulse_response':True}
    finally:
        fn('nm_agent_destroy',None,[P])(agent);fn('nm_world_destroy',None,[P])(world);fn('nm_build_destroy',None,[P])(build)

if __name__=='__main__':
    ap=argparse.ArgumentParser();ap.add_argument('sdk');ap.add_argument('--character');ap.add_argument('--profile');a=ap.parse_args()
    print(json.dumps(run(a.sdk,a.character,a.profile),indent=2))
