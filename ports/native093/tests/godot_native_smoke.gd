extends SceneTree
var errors:Array[String]=[]
func check(ok:bool,why:String)->void:
	if not ok:errors.append(why)
func _initialize()->void:
	call_deferred("run")
func run()->void:
	check(ClassDB.class_exists("DeliriumRuntime"),"GDExtension class missing")
	if not errors.is_empty():finish();return
	var r=ClassDB.instantiate("DeliriumRuntime")
	check(r.core_version()==903,"wrong physical core version")
	check(r.number_schema()==1107,"wrong number schema")
	check(r.initialize(),"standalone native init failed: "+str(r.last_error()))
	var id:int=r.spawn(Vector3.ZERO,0.0)
	check(id>=0,"native spawn failed")
	if id<0:finish();return
	check(r.network_enable(id,1)==0,"network enable failed")
	for i in range(180):check(r.step()>=0,"physical step failed")
	var frames:PackedFloat32Array=r.part_frames(id)
	check(frames.size()==147,"missing native body")
	check(frames[2]>0.65 and frames[86]>1.35,"native balancer collapsed")
	var hand:=Vector3(frames[112],frames[113],frames[114])
	var target:=Vector3((frames[98]+frames[126])*0.5,(frames[99]+frames[127])*0.5+0.32,(frames[100]+frames[128])*0.5)
	var packet:=PackedFloat32Array([target.x,target.y,target.z,0,-1,0,0,0,0,10,100,0,1,0])
	var greatest:float=0.0
	for i in range(120):
		check(r.network_hazard(id,7,packet)==0,"hazard bridge rejected")
		check(r.step()>=0,"hazard step failed")
		var status:PackedFloat32Array=r.network_status(id)
		check(status.size()==12,"status bridge failed")
		greatest=maxf(greatest,maxf(status[2],status[3]))
	frames=r.part_frames(id)
	var moved:float=hand.distance_to(Vector3(frames[112],frames[113],frames[114]))
	check(greatest>0.05 and moved>0.03,"native protection did not drive muscles")
	check(r.network_lock(id,1)==0,"lock bridge failed")
	r.step()
	var locked:PackedFloat32Array=r.network_status(id)
	check(locked[10]==1.0 and locked[2]==0.0 and locked[3]==0.0,"external ownership did not preempt")
	check(r.network_hazard(id,0,PackedFloat32Array())==0,"clear hazard failed")
	r.remove(id)
	print(JSON.stringify({"core":903,"native_solver_frames":301,"native_placement":greatest,"physical_hand_motion":moved,"external_preemption":true,"errors":errors}))
	r=null
	finish()
func finish()->void:
	for e in errors:push_error(e)
	quit(0 if errors.is_empty() else 1)
