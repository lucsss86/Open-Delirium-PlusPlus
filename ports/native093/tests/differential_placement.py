#!/usr/bin/env python3
"""Compile supplied original ArmPlacement C++ and compare the actual Rust SDK.
Requires the user's EuphoriaRuntime.zip; never downloads proprietary source.
Source includes are replaced by test data adapters, algorithm bodies unchanged.
"""
import argparse,ctypes as C,hashlib,json,math,random,subprocess,zipfile
from pathlib import Path

def main():
    ap=argparse.ArgumentParser();ap.add_argument('archive');ap.add_argument('sdk');ap.add_argument('--output',required=True);a=ap.parse_args()
    out=Path(a.output);out.mkdir(parents=True,exist_ok=True);here=Path(__file__).resolve().parent
    with zipfile.ZipFile(a.archive) as z:
        name=next(n for n in z.namelist() if n.endswith('/Implementation/ArmPlacementImpl.cpp'));source=z.read(name)
        head=z.read(next(n for n in z.namelist() if n.endswith('/Implementation/HeadAvoidImpl.cpp')))
    code='\n'.join(l for l in source.decode().splitlines() if not l.lstrip().startswith('#include'))
    text=head.decode();start=text.index('void HeadAvoidUpdatePackage::update(');brace=text.index('{',start);depth=1;end=brace+1
    while depth:
        if text[end]=='{':depth+=1
        elif text[end]=='}':depth-=1
        end+=1
    code+='\nnamespace Original {\n'+text[start:end]+'\n}\n'
    cpp=out/'original_placement.cpp';cpp.write_text('#include "'+str(here/'placement_fixture.hpp')+'"\n'+code)
    library=out/'original_placement.so'
    subprocess.run(['g++','-std=c++20','-shared','-fPIC','-O2','-ffp-contract=off',str(cpp),'-o',str(library)],check=True)
    ref=C.CDLL(str(library.resolve())).original_placement;ref.argtypes=[C.POINTER(C.c_float)]*2
    native=C.CDLL(str(Path(a.sdk).resolve())).nm_protection_placement_math;native.restype=C.c_int
    native.argtypes=[C.POINTER(C.c_float),C.c_int,C.POINTER(C.c_float),C.c_int]
    rng=random.Random(104093);fixtures=[];worst=0.0
    def norm(v):
        n=math.sqrt(sum(x*x for x in v));return [x/n for x in v] if n else [0,0,0]
    for i in range(512):
        chest=[rng.uniform(-2,2) for _ in range(3)];side=1 if i%2 else -1
        shoulder=[chest[0]+side*.2,chest[1],chest[2]]
        hand=[shoulder[0]+side*.1,shoulder[1]+.05,shoulder[2]-.4]
        target=[chest[j]+rng.uniform(-.8,.8) for j in range(3)]
        normal=norm([rng.uniform(-1,1) for _ in range(3)])
        v=[rng.uniform(-3,3) for _ in range(3)]
        p=target+normal+v+shoulder+chest+[0,1,0]+[0,0,1]+[1,0,0]+hand+v+[0,-1,0]+shoulder
        p += [rng.uniform(.45,.9),rng.uniform(.6,1.2),rng.uniform(.01,1),float(i%17==0),float(i%3==0),rng.uniform(.5,2)]
        inp=(C.c_float*42)(*p);expected=(C.c_float*15)();actual=(C.c_float*15)();ref(inp,expected)
        assert native(inp,42,actual,15)==15
        error=max(abs(x-y) for x,y in zip(expected,actual));worst=max(worst,error)
        assert error<4e-5,(i,error,list(expected),list(actual))
        fixtures.append({'input':list(inp),'expected':list(expected)})
    original_head=C.CDLL(str(library.resolve())).original_head;original_head.argtypes=[C.POINTER(C.c_float)]*2
    native_head=C.CDLL(str(Path(a.sdk).resolve())).nm_protection_head_math;native_head.restype=C.c_int;native_head.argtypes=native.argtypes
    head_fixtures=[];head_error=0.0
    for i in range(512):
        head_pos=[rng.uniform(-2,2) for _ in range(3)];point=[rng.uniform(-2,2) for _ in range(3)];normal=norm([rng.uniform(-1,1) for _ in range(3)])
        data=head_pos+point+normal+[rng.random(),rng.uniform(.1,1),rng.uniform(.001,.1),rng.random()]
        inp=(C.c_float*13)(*data);expected=(C.c_float*4)();actual=(C.c_float*4)();original_head(inp,expected);assert native_head(inp,13,actual,4)==4
        error=max(abs(x-y) for x,y in zip(expected,actual));head_error=max(head_error,error);assert error<4e-5,(i,error)
        head_fixtures.append({'input':list(inp),'expected':list(expected)})
    report={'original_source_sha256':hashlib.sha256(source).hexdigest(),'head_source_sha256':hashlib.sha256(head).hexdigest(),'module':'ArmPlacementImpl.cpp / HeadAvoid update','cases':len(fixtures),'head_cases':len(head_fixtures),'max_absolute_error':worst,'head_max_absolute_error':head_error,'tolerance':4e-5,'method':'compiled supplied original C++ algorithms vs actual compiled Rust SDK; test vector/packet adapters; identity dimensional scaling','not_tested':'Morpheme limb solver or full ImpactPredictor/Shield pipeline'}
    (out/'report.json').write_text(json.dumps(report,indent=2));(out/'fixtures.json').write_text(json.dumps(fixtures,separators=(',',':')))
    (out/'head-fixtures.json').write_text(json.dumps(head_fixtures,separators=(',',':')))
    print(json.dumps(report))
if __name__=='__main__':main()
