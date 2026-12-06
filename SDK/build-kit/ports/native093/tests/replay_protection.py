#!/usr/bin/env python3
"""Replay sampled results from the separately compiled supplied original C++."""
import ctypes as C,json,sys
from pathlib import Path
lib=C.CDLL(str(Path(sys.argv[1]).resolve()));root=Path(__file__).parent
report={}
for name,filename,nout in [('placement','placement-vectors.json',15),('head','head-vectors.json',4),('brace','brace-vectors.json',5)]:
    fn=getattr(lib,'nm_protection_'+name+'_math');fn.restype=C.c_int
    fn.argtypes=[C.POINTER(C.c_float),C.c_int,C.POINTER(C.c_float),C.c_int]
    cases=json.loads((root/filename).read_text());max_error=0.0
    for i,c in enumerate(cases):
        inp=(C.c_float*len(c['input']))(*c['input']);out=(C.c_float*nout)()
        assert fn(inp,len(inp),out,nout)==nout
        error=max(abs(a-b) for a,b in zip(out,c['expected']));max_error=max(error,max_error)
        assert error<1e-4,(name,i,error)
    report[name]={'cases':len(cases),'max_absolute_error':max_error}
print(json.dumps(report))

