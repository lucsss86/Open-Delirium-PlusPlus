#!/usr/bin/env python3
"""Record actual Open Delirium++ SDK output. No rendered/keyframed physics.
Uses the bundled authored no-game rig. The marker is a host-provided target;
this is not a complete collision perception or original ImpactPredictor test.
"""
from pathlib import Path
import argparse,ctypes as C,json,gzip,hashlib
P=C.c_void_p;I=C.c_int;F=C.c_float;S=C.c_char_p;V=C.POINTER(F)
class SDK:
    def __init__(self,path):
        self.lib=C.CDLL(str(Path(path).resolve()))
        self.error=self.fn('nm_last_error',I,[P,I])
        assert self.fn('nm_core_version',I,[])()==903
        self.missing=self.ok(self.fn('nm_unlock_own',I,[S])(None))
        own=self.fn('nm_own_character',I,[P,I]);b=C.create_string_buffer(own(None,0));own(b,len(b))
        self.character=json.loads(b.value);self.text=b.value
        self.ok(self.fn('nm_init_character',I,[S])(b.value))
        self.build=self.fn('nm_build_from_character',P,[S])(b.value);assert self.build
        self.step_fn=self.fn('nm_world_step_agents',I,[P,C.POINTER(P),I,F,I])
        self.read=self.fn('nm_agent_get_part_transforms',I,[P,V,I])
        self.status=self.fn('nm_agent_network_status',I,[P,V,I])
        self.enable=self.fn('nm_agent_network_enable',I,[P,I])
        self.lock=self.fn('nm_agent_network_lock',I,[P,I])
        self.hazard=self.fn('nm_agent_network_hazard',I,[P,I,V,I])
        self.fallen=self.fn('nm_agent_has_fallen',I,[P])
        self.balancing=self.fn('nm_agent_is_balancing',I,[P])
    def fn(self,n,r,args):
        f=getattr(self.lib,n);f.restype=r;f.argtypes=args;return f
    def ok(self,r):
        if r<0:
            b=C.create_string_buffer(2048);self.error(b,len(b));raise RuntimeError(b.value.decode())
        return r
    def begin(self):
        self.world=self.fn('nm_world_create',P,[])();assert self.world
        self.ok(self.fn('nm_world_add_floor',I,[P,F,F,F,F])(self.world,0,0,0,60))
        self.agent=self.fn('nm_agent_create',P,[P,V,F,F])(self.build,None,0,1);assert self.agent
        self.ok(self.fn('nm_agent_task_balance',I,[P,P,S,V])(self.agent,self.world,b'*',None))
        self.ok(self.enable(self.agent,1));self.agents=(P*1)(self.agent)
    def step(self):self.ok(self.step_fn(self.world,self.agents,1,1/60,1))
    def sample(self,t,phase,marker=None):
        f=(F*147)();s=(F*12)();assert self.read(self.agent,f,21)==21;assert self.status(self.agent,s,12)==12
        return dict(time=t,phase=phase,frames=list(f),network=list(s),fallen=self.fallen(self.agent),balancing=self.balancing(self.agent),marker=marker)
    def end(self):
        self.fn('nm_agent_destroy',None,[P])(self.agent);self.fn('nm_world_destroy',None,[P])(self.world)
    def close(self):self.fn('nm_build_destroy',None,[P])(self.build)
def collect(path,out):
    out.mkdir(parents=True,exist_ok=True);sdk=SDK(path);reports={};traces={}
    for name in ['recovery','placement','ownership','reactions']:
        sdk.begin()
        if name=='recovery':sdk.ok(sdk.enable(sdk.agent,0))
        rows=[];target=None;packet=None;upright=None;before=None;pickup=None;was_fallen=False;box=None
        for tick in range(1080):
            phase='Native physical idle';marker=None
            if tick==180:
                f=sdk.sample(tick/60,phase)['frames'];upright=f[:];before=[f[112:115],f[140:143]]
                target=[(f[98+j]+f[126+j])/2 for j in range(3)];target[1]+=.32
                packet=(F*14)(*target,0,-1,0,0,0,0,10,100,0,1,0)
                if name in ['placement','ownership']:
                    box=[target[0],target[1]+.12,target[2],0,0,0,1,.12,.12,.12,0,0,0]
                    sdk.ok(sdk.fn('nm_world_set_boxes',I,[P,V,I])(sdk.world,(F*13)(*box),1))
                if name=='recovery':
                    sdk.ok(sdk.enable(sdk.agent,0))
                    sdk.ok(sdk.fn('nm_agent_apply_impulse',I,[P,I,V,V])(sdk.agent,12,(F*3)(*f[84:87]),(F*3)(180,0,0)))
            if name=='placement':
                if 180<=tick<900:
                    sdk.ok(sdk.hazard(sdk.agent,7,packet,14));phase='Object protection through native muscles';marker=target
                elif tick>=900:
                    if tick==900:
                        sdk.ok(sdk.hazard(sdk.agent,0,None,0));sdk.ok(sdk.fn('nm_world_set_boxes',I,[P,V,I])(sdk.world,None,0));box=None
                    phase='Object removed / native balance'
            elif name=='ownership':
                if tick==420:sdk.ok(sdk.lock(sdk.agent,1))
                if tick==600:sdk.ok(sdk.lock(sdk.agent,0))
                if 180<=tick<420 or tick>=780:
                    sdk.ok(sdk.hazard(sdk.agent,7,packet,14));phase='Protection owns arm requests';marker=target
                elif 420<=tick<600:phase='External task lock / protection yields';marker=target
                elif 600<=tick<780:phase='Unlocked / stale request has expired'
            elif name=='recovery':
                if tick>=180 and pickup is None:
                    phase='Physical impulse / native fallen state';was_fallen=was_fallen or bool(sdk.fallen(sdk.agent))
                    if was_fallen:pickup=tick
                if tick==pickup:
                    data=[]
                    for j in range(21):data+=upright[j*7:j*7+7]+[0.0]*6
                    sdk.ok(sdk.fn('nm_agent_set_part_states',I,[P,V,I])(sdk.agent,(F*len(data))(*data),21));sdk.ok(sdk.enable(sdk.agent,1))
                if pickup is not None:phase='EXTERNAL upright placement (test setup)' if tick<pickup+60 else 'Same actor / native balance resumes'
            else:
                phase='Native balance after a light push' if 180<=tick<480 else ('Heavy physical impulse / native fall' if 480<=tick<780 else ('Native ShotTask priority' if tick>=780 else phase))
                if tick in [180,480]:
                    f=sdk.sample(tick/60,phase)['frames'];power=15 if tick==180 else 100
                    sdk.ok(sdk.fn('nm_agent_apply_impulse',I,[P,I,V,V])(sdk.agent,9,(F*3)(*f[63:66]),(F*3)(power,0,0)))
                if tick==780:
                    f=sdk.sample(tick/60,phase)['frames']
                    sdk.ok(sdk.fn('nm_agent_task_shot_force',I,[P,P,S,I,V,V,F,F])(sdk.agent,sdk.world,b'*',9,(F*3)(*f[63:66]),(F*3)(0,-1,0),100,1))
            sdk.step();row=sdk.sample((tick+1)/60,phase,marker);row['obstacle']=box
            assert all(__import__('math').isfinite(v) for v in row['frames'])
            rows.append(row)
        if name=='placement':
            peak=max(max(r['network'][2:4]) for r in rows);assert peak>.05
            after=rows[600]['frames'];motion=max(sum((a-b)**2 for a,b in zip(old,after[i:i+3]))**.5 for old,i in zip(before,[112,140]));assert motion>.03
            reports[name]={'peak_arm_importance':peak,'hand_motion_m':motion,'physics_frames':1080,'native_collision_box':True}
        elif name=='ownership':
            assert all(r['network'][10]==1 and r['network'][2]==0 and r['network'][3]==0 for r in rows[421:599])
            assert all(r['network'][2]==0 and r['network'][3]==0 for r in rows[601:779])
            reports[name]={'external_lock_preempts':True,'stale_hazard_expires':True,'physics_frames':1080}
        elif name=='recovery':
            assert was_fallen and rows[-1]['fallen']==0 and rows[-1]['balancing']==1 and rows[-1]['frames'][2]>.65
            reports[name]={'physical_knockdown':True,'external_pose_placement_at_s':pickup/60,'same_actor_balance_restored':True,'physics_frames':1080,'not_autonomous_getup':True}
        else:reports[name]={'physical_impulses_Ns':[15,100],'native_shot_task':True,'finite_states':True,'physics_frames':1080}
        traces[name]=rows;sdk.end()
    sdk.close()
    bundle={'sdk_commit':__import__('os').environ.get('GITHUB_SHA','current-main'),'sdk_sha256':hashlib.sha256(Path(path).read_bytes()).hexdigest(),'dt':1/60,'rig':'Arena hybrid 21-part numeric reference','character':sdk.character,'traces':traces}
    with gzip.open(out/'native-traces.json.gz','wt') as f:json.dump(bundle,f,separators=(',',':'))
    (out/'results.json').write_text(json.dumps({'core':903,'data':'Arena hybrid','unresolved_nonphysics_slots':sdk.missing,'tests':reports,'trace_sha256':hashlib.sha256((out/'native-traces.json.gz').read_bytes()).hexdigest()},indent=2)+'\n')
    print(json.dumps(reports))
if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('sdk');p.add_argument('--output',default='docs/showcase');a=p.parse_args();collect(Path(a.sdk),Path(a.output))
