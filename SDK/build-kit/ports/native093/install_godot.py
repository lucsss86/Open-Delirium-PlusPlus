#!/usr/bin/env python3
"""Migrate the supplied Godot hybrid to the actual Delirium 0.9.3 SDK.
Target: restored 0.92-Modes + Homer/SandboxPlayer patches. Assets stay private.
"""
from pathlib import Path
import argparse, re, shutil, subprocess, json, struct, hashlib

def replace(s,old,new):
    if old not in s:raise ValueError('Host differs: missing '+old[:100])
    return s.replace(old,new)
def function(s,name,body):
    start=s.index('func '+name+'(');end=s.find('\nfunc ',start+5)
    return s[:start]+body.rstrip()+'\n'+(s[end:] if end>=0 else '')

def install(p,linux,android=None,ndk=None):
    data=Path(__file__).resolve().parents[2]/'data/arena'
    assets=p/'assets';(assets/'gtaiv/number_profiles').mkdir(parents=True,exist_ok=True)
    shutil.copy2(data/'numbers-1096.txt',assets/'gtaiv/number_profiles/gta1040-expanded.txt')
    shutil.copy2(data/'character.json',assets/'homer-gta1040.json')
    shutil.copy2(data/'character.json',assets/'homer-original.json')
    idle=json.loads((data/'idle.json').read_text())['idle']
    for name in ['clips-gta1040','clips']:
        base=assets/'animations'/name
        text=base.with_suffix('.json');index=Path(str(base)+'.index.json');bank=Path(str(base)+'.packed.dat')
        if text.exists():
            clips=json.loads(text.read_text());clips['idle']=idle;text.write_text(json.dumps(clips,separators=(',',':')))
        if index.exists() and bank.exists():
            info=json.loads(index.read_text());raw=bank.read_bytes();words=[x for frame in idle['frames'] for x in frame]
            payload=struct.pack('<'+'f'*len(words),*words)
            info['clips']['idle']={k:v for k,v in idle.items() if k!='frames'}
            info['clips']['idle'].update(offset=len(raw),frame_count=len(idle['frames']))
            bank.write_bytes(raw+payload);info['byte_count']=bank.stat().st_size
            if text.exists():info['source_sha256']=hashlib.sha256(text.read_bytes()).hexdigest()
            index.write_text(json.dumps(info,separators=(',',':')))
    kit=Path(__file__).parent/'godot'
    bridge=p/'bridge/bridge.c';s=bridge.read_text()
    if 'NETWORK_HAZARD' in s:raise ValueError('Project is already migrated')
    s=replace(s,'/* Delirium SDK exports. */',(kit/'bridge_declarations.inc').read_text()+'\n/* Delirium SDK exports. */')
    s=replace(s,'SK_CLOSE,PART_POSE};','SK_CLOSE,PART_POSE,CORE_VERSION,NUMBER_SCHEMA,NETWORK_ENABLE,NETWORK_LOCK,NETWORK_HAZARD,NETWORK_STATUS,NETWORK_SHIELD_POSE};')
    s=replace(s,'{"part_pose",3}};','{"part_pose",3},{"core_version",0},{"number_schema",0},{"network_enable",2},{"network_lock",2},{"network_hazard",3},{"network_status",1},{"network_shield_pose",2}};')
    s=replace(s,' switch(m){',' switch(m){\n'+(kit/'bridge_cases.inc').read_text())
    s=replace(s,'r->flags[id]=k&511;','r->flags[id]=k&511&~64;')
    s=replace(s,'r->original_numbers=exe&&exe[0]&&nm_unlock(exe)==0;','r->original_numbers=0;')
    s=re.sub(r"\bfinite\(","bridge_finite(",s)
    s=s.replace("typedef unsigned long size_t;","typedef __SIZE_TYPE__ size_t;")
    bridge.write_text(s)
    awareness=p/'scripts/delirium_awareness.gd';s=awareness.read_text()
    s=replace(s,'var hazard_avoidance:=true','var hazard_avoidance:=false')
    s=function(s,'_avoid_tick','''func _avoid_tick(id:int,s:Dictionary,_f:PackedFloat32Array,_threat:Dictionary,_feet:bool,_scan:bool)->void:
	# Automatic dodge removed; native balance keeps corrective steps.
	_release_avoidance(id,s)
''')
    s=function(s,'_fresh_idle','''func _fresh_idle(id:int,_f:PackedFloat32Array)->bool:
	# Native governor restores balance on the same body on confirmed support.
	return runtime.is_balancing(id) and not runtime.is_fallen(id)
''')
    s=replace(s,'func _release_protection(id:int,s:Dictionary,release_pose:bool=true)->void:','func _release_protection(id:int,s:Dictionary,release_pose:bool=true)->void:\n\truntime.network_hazard(id,0,PackedFloat32Array())')
    s=function(s,'_protect_body',(kit/'protect_body.gd.inc').read_text())
    marker='\t\t\tif closing<0.35 or gap>prediction*rel.length()+1.0:continue'
    s=replace(s,marker,(kit/'passive_threat.gd.inc').read_text()+marker)
    old='var imminent:bool=(float(threat["time"])<0.45 or float(threat["gap"])<brace_range or (hazard_avoidance and threat["moving"] and float(threat["speed"])>0.65)) and float(threat["closing"])>minf(protect_speed,0.55)'
    s=replace(s,old,'var imminent:bool=float(threat["gap"])<0.72 or (float(threat["time"])<0.45 and float(threat["closing"])>minf(protect_speed,0.55))')
    s=replace(s,'s["hazard_node"]=threat["node"];s["hazard_score"]=threat["score"];s["hazard_part"]=threat["part"]','s["hazard_node"]=threat["node"];s["hazard_score"]=threat["score"];s["hazard_part"]=threat["part"];s["hazard_tti"]=threat["time"];s["hazard_closing"]=threat["closing"]')
    s+='\n'+(kit/'network_sync.gd.inc').read_text();awareness.write_text(s)
    studio=p/'scripts/studio.gd';s=studio.read_text()
    s=re.sub(r'\tvar executable :=.*','\tvar executable := "" # Explicit stand-in build.',s,count=1)
    s=replace(s,'"hazard_avoidance":true','"hazard_avoidance":false')
    s=replace(s,'var flags:int=extra_flags','var flags:int=extra_flags & ~64')
    s=replace(s,'\t\tvar result: int = runtime.step()','\t\tif awareness_controller!=null:awareness_controller.before_native_step()\n\t\tvar result: int = runtime.step()')
    s=s.replace('\t_check(react,"Legacy dodge (only outside enhanced Delirium)",hazard_dodge,func(on):hazard_dodge=on)\n','')
    s=replace(s,'for i in range(9):\n\t\tvar labels','for i in range(9):\n\t\tif i==6:continue # Automatic dodge removed.\n\t\tvar labels')
    s=replace(s,'\t\t\tif hazard_dodge:runtime.hazard(id,prop.global_position,prop.linear_velocity,1)\n\t\t\telif hazard_brace:runtime.look_at(id,prop.global_position)','\t\t\tif hazard_brace:runtime.look_at(id,prop.global_position)')
    s=s.replace('runtime.task(id,"brace");hazard_cooldowns[id]=now+0.65','runtime.look_at(id,morpheme.gaze_points.get(id,runtime.center(id)));hazard_cooldowns[id]=now+0.65')
    s=s.replace('_check(react,"Predictive hazard detection / avoidance",true,func(on):_awareness_option("hazard_avoidance",on))','_info(react,"Automatic dodge removed. Native balance keeps corrective stepping.")')
    stale=['compact_reach','compact_spacing','low_curl','arm_response_weight','torso_response_weight','arm_response_blend','protect_head']
    s='\n'.join(line for line in s.split('\n') if not any('"'+key+'"' in line and ('_slider(panel,' in line or '_check(panel,' in line) for key in stale))
    s=s.replace('Extended wall protection','Native source object protection')
    s=s.replace('Full Delirium is the default. Extended native wall-style protection predicts nearby surfaces and uses justbrace contacts, rather than full-body braceForImpact. Native gaze resumes after attention. Original brace tasks remain available manually.','Actual Delirium 0.9.3 core with stand-in numbers. Nearby surfaces feed source-based ArmPlacement. Full Shield requires an explicit shield pose; missing poses are reported. Native gaze and balance continue; manual impact brace remains available.')
    s=s.replace('Reading executable profile…','Explicit stand-in profile')
    s=s.replace('skate.join_asset_worker();skate.invalidate_session()','if skate.has_method("join_asset_worker"):skate.join_asset_worker()\n\t\tif skate.has_method("invalidate_session"):skate.invalidate_session()')
    s=s.replace('"Delirium SDK %s | %s | %s" % [runtime.sdk_version(),','"Delirium core 0.9.3 | ABI %s | %s | %s" % [runtime.sdk_version(),')
    s=function(s,'_number_profile_status','func _number_profile_status()->String:\n\treturn "Explicit stand-ins, migrated 1107-slot schema / " + number_profile + " / original numerical parity unverified"')
    s=s.replace('\t_heading(panel,"BALANCE RE-ENGAGEMENT")',(kit/'network_inspector.gd.inc').read_text()+'\t_heading(panel,"BALANCE RE-ENGAGEMENT")')
    studio.write_text(s)
    preset=p/'export_presets.cfg';preset.write_text(preset.read_text().replace('version/code=37','version/code=39').replace('version/name="0.92"','version/name="0.93-native"'))
    desc=p/'bin/delirium_studio.gdextension';s=desc.read_text()
    s=replace(s,'[libraries]','[libraries]\nlinux.x86_64 = "res://bin/linux/libdelirium_studio.so"')
    s=replace(s,'[dependencies]','[dependencies]\nlinux.x86_64 = {"res://bin/linux/libdelirium_room.so": ""}');desc.write_text(s)
    project=p/'project.godot';project.write_text(project.read_text().replace('anti_aliasing/quality/msaa_3d=0','anti_aliasing/quality/msaa_3d=0\ntextures/vram_compression/import_etc2_astc=true'))
    (p/'tests').mkdir(exist_ok=True)
    for source,dest in [('godot_native_smoke.gd','native093_smoke.gd'),('godot_host_smoke.gd','native093_host_smoke.gd')]:shutil.copy2(kit.parent/'tests'/source,p/'tests'/dest)
    target=p/'bin/linux';target.mkdir(exist_ok=True);shutil.copy2(linux,target/'libdelirium_room.so')
    subprocess.run(['gcc','-fPIC','-O2','-fvisibility=hidden','-shared','-Wall','-Wextra','-Werror','-o',str(target/'libdelirium_studio.so'),str(bridge),'-L'+str(target),'-Wl,-rpath,$ORIGIN','-Wl,--no-as-needed','-l:libdelirium_room.so','-ldl'],check=True)
    if android:
        shutil.copy2(android,p/'bin/libdelirium_room.so')
        subprocess.run([str(Path(ndk)/'clang'),'--target=aarch64-linux-android26','-fPIC','-O2','-fno-stack-protector','-fvisibility=hidden','-ffreestanding','-Wall','-Wextra','-Werror','-shared','-nostdlib','-fuse-ld=lld','-Wl,-soname,libdelirium_studio.so','-Wl,-rpath,$ORIGIN','-Wl,--no-as-needed','-Wl,--allow-shlib-undefined','-L'+str(p/'bin'),'-o',str(p/'bin/libdelirium_studio.so'),str(bridge),'-l:libdelirium_room.so'],check=True)

if __name__=='__main__':
    ap=argparse.ArgumentParser();ap.add_argument('project');ap.add_argument('--linux-sdk',required=True);ap.add_argument('--android-sdk');ap.add_argument('--ndk-bin');a=ap.parse_args()
    install(Path(a.project).resolve(),Path(a.linux_sdk).resolve(),Path(a.android_sdk).resolve() if a.android_sdk else None,a.ndk_bin)
