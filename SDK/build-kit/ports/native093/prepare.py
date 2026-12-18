#!/usr/bin/env python3
"""Prepare the verified upstream 0.9.3 source plus the explicit hybrid overlay.
No game program is read. Run from a checkout of lucsss86/Open-Delirium-PlusPlus:
  python ports/native093/prepare.py --output /tmp/delirium093
The data/arena directory supplies the current hybrid profile, map and character.
"""
from pathlib import Path
import argparse, hashlib, json, re, shutil, tarfile, urllib.request

SHA = 'ed1daba4839da68f5d5f8c6e93ceb313d6e2b5e306540966bd0ae8acc2b7c7c6'
URL = 'https://github.com/PVCPC/delirium-physics/releases/download/v0.9.3/src-0.9.3.tar.gz'

def prepare(root, legacy, overlay):
    old=(legacy/'kv.map').read_bytes(); new=(root/'crates/delirium-data/src/kv.map').read_bytes()
    assert len(old)==44+1096*13 and old[:44]==new[:44], 'Legacy map identity differs'
    previous=[old[i:i+13] for i in range(44,len(old),13)]
    mapping=[next((j for j,r in enumerate(previous) if r==new[i:i+13]),-1) for i in range(44,len(new),13)]
    assert len(mapping)==1107 and sum(i>=0 for i in mapping)==1096
    for p in overlay.rglob('*'):
        if p.is_file():
            dst=root/p.relative_to(overlay);dst.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(p,dst)
    d=root/'crates/delirium-data/src'
    (d/'kv-legacy-slots.rs').write_text('const LEGACY_SLOTS: [i16;1107] = '+str(mapping)+';\n')
    shutil.copy2(legacy/'kv.map',d/'kv-legacy.map');shutil.copy2(legacy/'kv-own.txt',d/'kv-own-legacy.txt')
    shutil.copy2(legacy/'homer-own.json',root/'crates/delirium-sdk/src/homer-own.json')
    kv=d/'kv.rs';s=kv.read_text();s+='\n#[cfg(feature="provisional")]\ninclude!("kv_hybrid.inc.rs");\n';kv.write_text(s)
    p=root/'crates/delirium-data/Cargo.toml';p.write_text(p.read_text()+'\n[features]\nprovisional = []\n')
    p=root/'crates/delirium-sdk/Cargo.toml';p.write_text(p.read_text()+'\n[features]\nhybrid = ["delirium-data/provisional"]\n')
    p=root/'crates/delirium-sdk/src/lib.rs';s=p.read_text()+'\n#[cfg(feature="hybrid")]\nmod hybrid;\n#[cfg(feature="hybrid")]\npub use hybrid::{nm_agent_network_layers,nm_agent_network_enable};\n';p.write_text(s)
    p=root/'crates/delirium/src/nm.rs';s=p.read_text()
    s=s.replace('mod locomotion_drive;','mod locomotion_drive;\nmod protection_control;\npub use protection_control::ProtectionTarget;')
    s=s.replace('pub struct Agent {','pub struct Agent {\n    protection_targets: [Option<ProtectionTarget>;2],')
    s=s.replace('let mut a = Agent {','let mut a = Agent { protection_targets: [None;2],')
    marker='        let dt = phys_dt;'
    assert s.count(marker)==1
    s=s.replace(marker,'        self.apply_protection_targets(build, &frames);\n'+marker);p.write_text(s)
    p=root/'crates/delirium-sdk/src/lib.rs';s=p.read_text()
    s=s.replace('struct More {','struct More {\n    #[cfg(feature="hybrid")]\n    network: hybrid::NativeNetwork,')
    marker='    more_step(a, w, dt);'
    assert s.count(marker)==1
    s=s.replace(marker,marker+'\n    #[cfg(feature="hybrid")]\n    hybrid::network_step(a,w,dt);');p.write_text(s)
    # Recovery uses upward-facing world/prop contact manifolds, independent of
    # the general collision helper's exclusive self/world contact bit mask.
    p=root/'crates/delirium/src/ragdoll.rs';s=p.read_text()
    marker='    pub fn collided(&self, parts: &[usize]) -> bool {'
    assert s.count(marker)==1
    s=s.replace(marker,'''    pub fn recovery_foot_contact(&self, k: usize, position: Vec3) -> bool {
        if k>=self.held.len() || self.gone&(1u32<<k)!=0{return false}
        let support=|r:&Held|r.n.z>0.40 && r.gap<=0.035 && position.distance_squared(r.world)<0.16;
        self.held[k].iter().any(|r|support(r)) ||
            self.held_car.iter().any(|h|h.0==k && h.3.iter().any(|r|support(r)))
    }

'''+marker)
    p.write_text(s)
    # Current hybrid overlay already contains Recovery's manifold calls.
    p=root/'crates/delirium/src/lib.rs';p.write_text(p.read_text()+'\npub mod hazard;\npub mod animals;\n')
    p=root/'crates/delirium/src/ragdoll.rs';s=p.read_text()
    marker='    pub fn recovery_foot_contact(&self, k: usize, position: Vec3) -> bool {'
    assert s.count(marker)==1
    s=s.replace(marker,'''    /// Actual solver manifold for a specific obstacle; world triangles use MIN.
    pub fn hazard_contact(&self,k:usize,id:i32)->bool {
        if k>=self.held.len()||self.gone&(1u32<<k)!=0{return false}
        if id==i32::MIN{return self.held[k].iter().any(|h|h.gap<=0.035)}
        self.held_car.iter().any(|h|h.0==k&&h.1==id&&h.3.iter().any(|r|r.gap<=0.035))
    }

'''+marker);p.write_text(s)

    # PSAnimateStable is an authored outgoing-drive layer. It does not overwrite
    # native Character targets or introduce another physical body.
    p=root/'crates/delirium/src/nm.rs';s=p.read_text()
    s=s.replace('mod protection_control;','mod protection_control;\nmod psanimate_control;\npub use psanimate_control::{PsAnimateStableConfig,PsBalanceMode,ps_blend};')
    s=s.replace('    protection_targets: [Option<ProtectionTarget>;2],','    psanimate: psanimate_control::PsAnimateStable,\n    protection_targets: [Option<ProtectionTarget>;2],')
    s=s.replace('let mut a = Agent { protection_targets:','let mut a = Agent { psanimate: Default::default(), protection_targets:')
    marker='        Some(held)\n    }\n\n    fn physics_done'
    assert s.count(marker)==1
    s=s.replace(marker,'        self.apply_psanimate(&mut held,dt);\n'+marker);p.write_text(s)
    p=root/'crates/delirium/src/ragdoll.rs';s=p.read_text()
    marker='    pub fn pin(&mut self, k: usize, to: Transform) {'
    assert s.count(marker)==1
    s=s.replace(marker,'''    pub fn part_constrained(&self,k:usize)->bool {
        self.pins.get(k).is_none_or(Option::is_some)
            ||self.cons.get(k).is_some_and(|c|c.0.is_some()||c.1.is_some())
            ||self.grips.iter().any(|g|g.0==k)
    }

'''+marker);p.write_text(s)


    # BodyTurn is authored; keep the existing balancer/task initialization intact.
    p=root/'crates/delirium/src/nm.rs';s=p.read_text()
    s=s.replace('mod psanimate_control;','mod psanimate_control;\nmod bodyturn_control;\npub use bodyturn_control::{BodyTurnConfig,bodyturn_wrap};')
    s=s.replace('    psanimate: psanimate_control::PsAnimateStable,','    bodyturn: bodyturn_control::BodyTurn,\n    psanimate: psanimate_control::PsAnimateStable,')
    s=s.replace('let mut a = Agent { psanimate:','let mut a = Agent { bodyturn: Default::default(), psanimate:')
    marker='        if let (Some(b), Some(ch), true) = (self.balance.as_mut(), self.ch.as_mut(), nm_tick) {'
    assert s.count(marker)==1
    s=s.replace(marker,'        self.bodyturn_prepare(build,phys_dt);\n'+marker)
    marker='        let mut bb_walked = 0u32;'
    assert s.count(marker)==1
    s=s.replace(marker,'        self.bodyturn_finish();\n'+marker)
    marker='        self.apply_psanimate(&mut held,dt);'
    assert s.count(marker)==1
    s=s.replace(marker,marker+'\n        self.apply_bodyturn(&mut held,build,dt);');p.write_text(s)
    p=root/'crates/delirium/src/ragdoll.rs';s=p.read_text()
    assert s.count('    fn wake(&mut self) {')==1
    p.write_text(s.replace('    fn wake(&mut self) {','    pub(crate) fn wake(&mut self) {'))

    # Native support/heading integration fields. The actuator modules live in overlay.
    p=root/'crates/delirium/src/nm.rs';s=p.read_text()
    s=s.replace('pub use protection_control::ProtectionTarget;', 'pub use protection_control::{ProtectionTarget,ProtectionHead};')
    s=s.replace('    protection_targets: [Option<ProtectionTarget>;2],', '    protection_head: Option<ProtectionHead>,\n    protection_targets: [Option<ProtectionTarget>;2],')
    s=s.replace('psanimate: Default::default(), protection_targets:', 'psanimate: Default::default(), protection_head:None,protection_targets:')
    p.write_text(s)

    # Match the airborne-only policy when reconstructing the upstream source.
    p=root/'crates/delirium/src/nm.rs';s=p.read_text()
    marker='    pub fn arms_windmill(&mut self, w: ArmsWindmill) {'
    assert s.count(marker)==1
    s=s.replace(marker, """    pub fn airborne_for_windmill(&self) -> bool {
        let mut frames = self.doll.frames().enumerate();
        !frames.any(|(i, f)| self.doll.collided(&[i]) ||
            ((i == 3 || i == 6) && self.doll.recovery_foot_contact(i, f.translation)))
    }
"""+marker+'\n        if !self.airborne_for_windmill() { return; }')
    marker='        self.feedback.clear();'
    assert s.count(marker)>=1
    s=s.replace(marker,marker+'\n        if !self.airborne_for_windmill() { self.stop_arms_windmill(); self.nm_aw.deactivate(); }',1)
    p.write_text(s)
    core_slots=sorted({int(i) for f in (root/'crates/delirium/src').rglob('*.rs') for i in re.findall(r'kv!\((\d+)',f.read_text())})
    (d/'kv-core-slots.txt').write_text(' '.join(map(str,core_slots)))
    inventory={str(p.relative_to(root)):hashlib.sha256(p.read_bytes()).hexdigest() for p in (root/'crates/delirium/src').rglob('*.rs')}
    (root/'NATIVE093-PROVENANCE.json').write_text(json.dumps({'upstream':'v0.9.3','archive_sha256':SHA,'number_mode':'provisional','record_matches':1096,'new_records':11,'core_sources':inventory},indent=2))

if __name__=='__main__':
    ap=argparse.ArgumentParser();ap.add_argument('--output',required=True);ap.add_argument('--legacy');args=ap.parse_args()
    here=Path(__file__).resolve().parent;repo=here.parents[1];root=Path(args.output).resolve()
    if root.exists():raise SystemExit('Output already exists; choose a new directory')
    root.parent.mkdir(parents=True,exist_ok=True)
    archive=root.with_suffix('.tar.gz');urllib.request.urlretrieve(URL,archive)
    assert hashlib.sha256(archive.read_bytes()).hexdigest()==SHA
    with tarfile.open(archive) as z:z.extractall(root,filter='data')
    legacy=Path(args.legacy) if args.legacy else root.parent/(root.name+'-legacy')
    if not args.legacy:
        legacy.mkdir();shutil.copy2(repo/'data/arena/kv.map',legacy/'kv.map')
        shutil.copy2(repo/'data/arena/numbers-1096.txt',legacy/'kv-own.txt')
        shutil.copy2(repo/'data/arena/character.json',legacy/'homer-own.json')
    prepare(root,legacy,here/'overlay');print(root)


