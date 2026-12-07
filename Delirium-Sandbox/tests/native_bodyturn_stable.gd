extends SceneTree
var failures:=0
func check(ok:bool,label:String)->void:
	print("CHECK ",label," ",ok)
	if not ok:failures+=1
func _initialize()->void:
	call_deferred("run")
func run()->void:
	var rt=ClassDB.instantiate("DeliriumRuntime")
	check(rt.initialize(),"initialize native SDK")
	var id:int=rt.spawn(Vector3.ZERO,0.0)
	check(id>=0,"native Fred spawn")
	for i in range(180):rt.step()
	check(rt.support_status(id).size()==8 and rt.support_status(id)[0]>0.5,"native instant support predicate")
	var pose:PackedFloat32Array=rt.part_frames(id)
	check(rt.stable_arms(id,pose,.7)>=0,"PSAnimateStable arm pose bridge")
	check(rt.bodyturn(id,Vector3(-1,0,0))>=0,"BodyTurn bridge")
	var lift:=0.0;var single:=0
	var heights:=Vector2(pose[23],pose[44])
	for i in range(600):
		rt.stable_arms(id,pose,.7)
		rt.bodyturn(id,Vector3(-1,0,0))
		rt.step()
		var frames:PackedFloat32Array=rt.part_frames(id)
		lift=maxf(lift,maxf(frames[23]-heights.x,frames[44]-heights.y))
		var support:PackedFloat32Array=rt.support_status(id)
		if int(support[1]) in [1,2]:single+=1
		if rt.is_fallen(id):check(false,"balanced throughout turn");break
	var status:PackedFloat32Array=rt.bodyturn_status(id)
	check(status.size()==8 and absf(status[3])<0.23,"physical 90 degree turn completed")
	check(lift>.025 and single>10,"foot lifts and supported replants through bridge")
	check(rt.stable_status(id).size()==8,"PSAnimateStable diagnostics")
	check(rt.bodyturn_stop(id)>=0 and rt.stable_stop(id)>=0,"release voluntary controls")
	check(rt.bodyturn(id,Vector3.ZERO)<0,"reject invalid direction")
	rt.remove(id);rt=null
	quit(failures)
