	_button(panel,"Inspect native network / missing inputs",func():
		if runtime!=null and selected>=0:
			var n:PackedFloat32Array=runtime.network_status(selected)
			if n.size()==12:_set_status("Native core %d | state %d | arms %.2f / %.2f | shield %.2f / %.2f | missing pose %s | locked %s"%[runtime.core_version(),int(n[0]),n[2],n[3],n[4],n[5],str(n[9]>0.0),str(n[10]>0.0)]))
