extends SceneTree
var host
func _initialize()->void:call_deferred("run")
func run()->void:
	host=load("res://main.tscn").instantiate()
	root.add_child(host)
	for i in range(120):await physics_frame
	var id:int=host.selected
	var r=host.runtime
	assert(r.core_version()==903)
	var f:PackedFloat32Array=r.part_frames(id)
	var target:=Vector3((f[98]+f[126])*0.5,(f[100]+f[128])*0.5,-(f[99]+f[127])*0.5)
	var right:=Vector3(f[126]-f[98],f[128]-f[100],-f[127]+f[99]).normalized()
	var ahead:=Vector3.UP.cross(right).normalized()
	host._spawn_prop("Small ball",target+ahead*0.40-Vector3.UP*0.14)
	var prop=host.props.back();prop.freeze=true
	var peak:float=0.0
	var status:PackedFloat32Array
	for i in range(180):
		await physics_frame
		status=r.network_status(id)
		peak=maxf(peak,maxf(status[2],status[3]))
	assert(peak>0.01,"full host perception never drove native protection")
	print(JSON.stringify({"full_godot_host":true,"native_core":r.core_version(),"peak_protection":peak,"phase":host.awareness_controller.state(id)["phase"],"status":Array(status),"physics_seconds":host.sim_elapsed}))
	quit()
