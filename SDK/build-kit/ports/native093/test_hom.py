import ctypes as C,sys
L=C.CDLL(sys.argv[1]);F=C.c_float;I=C.c_int;P=C.c_void_p;V=C.POINTER(F)
L.nm_hom_create.restype=P;L.nm_hom_create.argtypes=[V,I]
L.nm_hom_step.restype=I;L.nm_hom_step.argtypes=[P,V,I,F,V,I]
L.nm_hom_destroy.argtypes=[P];L.nm_hom_destroy.restype=None
table=[]
for r in range(25):
    table.extend([-1.,0.]*4+[x for k in range(6) for x in (float(k*100),float(k+1))])
h=L.nm_hom_create((F*500)(*table),500);assert h
out=(F*50)();hits=(F*21)();hits[12]=6
assert L.nm_hom_step(h,hits,21,1.2,out,50)==50
assert out[0]==5 and abs(out[25]-7.2)<1e-5
assert out[1]==-1
assert L.nm_hom_step(h,(F*21)(),21,1.2,out,50)==50 and out[0]==5
L.nm_hom_destroy(h)
print("Native HOM injury thresholds, persistent peak, and zero-hit decay PASS")
