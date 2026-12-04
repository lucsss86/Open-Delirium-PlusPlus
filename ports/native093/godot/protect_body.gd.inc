func _protect_body(id:int,s:Dictionary,f:PackedFloat32Array,_dt:float)->void:
	var node:Variant=s.get("hazard_node",null)
	if not is_instance_valid(node) or not awareness or not host.auto_hazard or not host.hazard_brace or (host.extra_flags&128)==0 or float(s["brace"])<=0.0:
		_release_protection(id,s);return
	var tracked:Dictionary=_track_prop(s,f,node)
	if tracked.is_empty():_release_protection(id,s);return
	var point:Vector3=tracked["point"]
	var normal:Vector3=(_p(f,int(s.get("hazard_part",12)))-point).normalized()
	if normal.length_squared()<0.01:normal=Vector3.UP
	var velocity:Vector3=tracked["velocity"]
	var mass:float=node.mass if node is RigidBody3D else 100000.0
	var importance:float=clampf(float(s.get("hazard_score",1.0)),0.0,1.0)
	var danger:float=clampf(float(s.get("hazard_closing",0.0))/7.0,0.0,1.0)
	var packet:=PackedFloat32Array([point.x,-point.z,point.y,normal.x,-normal.z,normal.y,velocity.x,-velocity.z,velocity.y,mass,maxf(0.0,float(s.get("hazard_tti",100.0))),danger,importance,0.0])
	if runtime.network_hazard(id,int(node.get_instance_id()&0x7fffffff),packet)<0:
		_release_protection(id,s);return
	s["phase"]="native source ArmPlacement / hazard response"
