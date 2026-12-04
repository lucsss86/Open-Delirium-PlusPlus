extends SceneTree
const Network = preload("res://scripts/openphoria_network.gd")
const Awareness = preload("res://scripts/delirium_awareness.gd")
var checks:int = 0
var failures:int = 0

class MockRuntime extends RefCounted:
	var calls:Array[String] = []
	var frames:PackedFloat32Array
	func task(_id:int,name:String)->int:calls.append("task:"+name);return 0
	func message(_id:int,line:String)->int:calls.append(line);return 0
	func wall_react(_id:int,_data:PackedFloat32Array,hands:int,_gain:float)->int:calls.append("wall:"+str(hands));return 0
	func hazard_body(_id:int,_f:PackedFloat32Array,_l:float,_r:float,_s:float)->int:calls.append("compact_pose");return 0
	func is_balancing(_id:int)->bool:return true
	func is_fallen(_id:int)->bool:return false
	func is_severed(_id:int,_part:int)->bool:return false
	func part_frames(_id:int)->PackedFloat32Array:return frames
	func part_motion(_id:int)->PackedFloat32Array:
		var p:=PackedFloat32Array();p.resize(21*6);return p
	func velocity(_id:int)->Vector3:return Vector3.ZERO
	func contact(_id:int,_part:int)->bool:return false
	func is_dead(_id:int)->bool:return false
	func task_running(_id:int)->bool:return false

class MockRecovery extends RefCounted:
	var shot:bool = false
	var frozen:Dictionary = {}
	var action_states:Dictionary = {}
	func _body_heading(_f:PackedFloat32Array)->float:return 0.0
	func _supported_part(_id:int,_f:PackedFloat32Array,_part:int)->bool:return true
	func shot_locked(_id:int)->bool:return shot
	func active(_id:int)->bool:return false

class MockHost extends Node3D:
	var runtime = MockRuntime.new()
	var recovery = MockRecovery.new()
	var auto_hazard:bool = true
	var auto_recovery:bool = true
	var hazard_brace:bool = true
	var extra_flags:int = 447
	var rig:Array = []
	var sandbox = null
	var injuries = null
	var fire_system = null
	var static_boxes:Array = []
	var native_walk_aim:Dictionary = {}
	var native_move_inputs:Dictionary = {}
	var freefall_actors:Dictionary = {}
	var native_following:Dictionary = {}
	var taxi_holds:Dictionary = {}
	var gta_task_holds:Dictionary = {}
	var drag_id:int = -1
	func _set_status(_s:String)->void:pass
	func _native_owns(_id:int)->bool:return false
	func _skate_owns(_id:int)->bool:return false

func _initialize()->void:call_deferred("_run")
func check(ok:bool,label:String)->void:
	checks += 1
	if not ok:failures+=1;printerr("FAIL: "+label)

func _pose()->PackedFloat32Array:
	var f:=PackedFloat32Array();f.resize(21*7)
	for i:int in range(21):
		f[i*7+2] = 1.3;f[i*7+6] = 1.0
	f[2]=0.95;f[3*7+2]=0.08;f[6*7+2]=0.08;f[12*7+2]=1.8
	f[14*7]=-0.2;f[18*7]=0.2
	return f

func _source(node:Node3D,velocity:Vector3)->Dictionary:
	return {"node":node,"half":Vector3.ONE*0.15,"vel":velocity,"spin":Vector3.ZERO,"mass":20.0,"moving":true,"index":2}

func _run()->void:
	var net=Network.new()
	var sensors:Dictionary={"foot_contact":true,"body_contact":false,"upright":true,"support_reachable":true,"runtime_fallen":true,"angular_speed":0.0}
	var frame:Dictionary=net.tick(0,sensors,1.0/60.0)
	check(frame["rearm_balance"] and not frame["request_getup"],"upright support rearms without get-up")
	check(not net.tick(0,sensors,1.0/60.0)["rearm_balance"],"rearm is latched")
	for i:int in range(20):frame=net.tick(0,sensors,1.0/60.0)
	check(frame["state"]=="idle" and frame["owner"]["legs"]=="balance","settled balance wins legs")
	sensors["lock"]="shot";sensors["hazard"]=1.0;sensors["time_to_impact"]=0.1
	frame=net.tick(0,sensors,0.1)
	for limb:String in frame["owner"]:check(frame["owner"][limb]=="shot","shot immediately owns "+limb)
	check(not frame["rearm_balance"] and not frame["request_getup"],"shot excludes recovery commands")
	sensors["lock"]="";sensors["foot_contact"]=false;sensors["support_reachable"]=false;sensors["runtime_fallen"]=true;sensors["body_contact"]=false;sensors["hazard"]=0.0;sensors["time_to_impact"]=INF
	frame=net.tick(0,sensors,0.1)
	check(frame["state"]=="airborne" and frame["owner"]["legs"]=="freefall","unsupported body owns freefall")
	sensors["body_contact"]=true;sensors["getup_clear"]=true
	var requests:int=0
	for i:int in range(10):
		frame=net.tick(0,sensors,0.1)
		if frame["request_getup"]:requests+=1
	check(frame["state"]=="get_up" and requests==1,"resting fallen body requests get-up once")
	sensors["body_contact"]=false;sensors["foot_contact"]=true;sensors["support_reachable"]=true
	frame=net.tick(0,sensors,0.1)
	check(frame["rearm_balance"] and frame["state"]!="get_up","restored support skips get-up")
	var n=Network.new()
	var close:Dictionary={"foot_contact":true,"upright":true,"support_reachable":true,"angular_speed":0.0,"object_near":true,"close_object":true,"hazard":0.6}
	frame=n.tick(1,close,0.1)
	check(frame["owner"]["arms"]=="shield","stationary nearby prop can own protective arms")
	check(frame["importance"]["avoidance"]==0.0,"no dodge importance")
	for i:int in range(250):
		close["hazard"] = float(i%11)/10.0;close["angular_speed"]=float(i%7)
		frame=n.tick(1,close,1.0/60.0)
		for node:String in frame["importance"]:
			var value:float=frame["importance"][node]
			check(is_finite(value) and value>=0.0 and value<=1.0,"bounded importance")
	check(n.tick(1,close,NAN)["importance"]==frame["importance"],"invalid dt leaves state unchanged")
	var host=MockHost.new();root.add_child(host);host.rig.resize(21);host.runtime.frames=_pose()
	var aw=Awareness.new(host)
	var prop=Node3D.new();host.add_child(prop);prop.position=Vector3(0,1.3,-0.48)
	aw.hazard_sources=[_source(prop,Vector3.ZERO)]
	var state:Dictionary=aw.state(0)
	var threat:Dictionary=aw._threat(host.runtime.frames,host.runtime.part_motion(0),Vector3.ZERO,state)
	check(not threat.is_empty() and threat.get("close_object",false),"stationary nearby object detected")
	check(not threat.get("native_brace",true),"stationary prop uses compact contact response")
	aw.brace_range=0.2
	check(aw._threat(host.runtime.frames,host.runtime.part_motion(0),Vector3.ZERO,state).is_empty(),"activation-range setting changes close-object detection")
	aw.brace_range=0.65
	prop.position=Vector3(0,1.3,-4.0)
	check(aw._threat(host.runtime.frames,host.runtime.part_motion(0),Vector3.ZERO,state).is_empty(),"distant stationary prop ignored")
	prop.position=Vector3(0,1.3,-2.0);aw.hazard_sources=[_source(prop,Vector3(0,0,5))]
	threat=aw._threat(host.runtime.frames,host.runtime.part_motion(0),Vector3.ZERO,state)
	check(not threat.is_empty() and threat.get("native_brace",false),"incoming object selects native NMBrace")
	check(float(threat.get("time",INF))<0.45,"swept collision arrives before activation threshold")
	aw.protect_speed=6.0
	check(not aw._threat(host.runtime.frames,host.runtime.part_motion(0),Vector3.ZERO,state).get("native_brace",true),"minimum closing-speed setting controls original-task entry")
	aw.protect_speed=1.2
	aw.hazard_sources=[_source(prop,Vector3(0,0,-5))]
	check(aw._threat(host.runtime.frames,host.runtime.part_motion(0),Vector3.ZERO,state).is_empty(),"receding object ignored")
	prop.position=Vector3(3,1.3,-2.0);aw.hazard_sources=[_source(prop,Vector3(0,0,5))]
	check(aw._threat(host.runtime.frames,host.runtime.part_motion(0),Vector3.ZERO,state).is_empty(),"lateral miss ignored")
	prop.position=Vector3(0,1.3,-0.48);aw.hazard_sources=[_source(prop,Vector3.ZERO)]
	aw._network_update(0,state,0.1,true)
	check(state["network"]["owner"]["arms"]=="shield","live sensor snapshot reaches network")
	state["hazard_node"]=prop;state["brace"]=0.22;state["brace_owned"]=true;state["use_native_brace"]=true
	aw._protect_body(0,state,host.runtime.frames,1.0/60.0)
	aw._protect_body(0,state,host.runtime.frames,1.0/60.0)
	check(host.runtime.calls.count("task:brace")==1,"native task starts once per episode")
	check(host.runtime.calls.filter(func(line:String)->bool:return line.begins_with("braceForImpact pos=") and line.ends_with("instanceIndex=-1")).size()==2,"moving world-space target updated without box-zero alias")
	var before:int=host.runtime.calls.size()
	aw._release_protection(0,state,false)
	check(host.runtime.calls.size()==before,"foreign task takeover sends no native brace stop")
	state["native_brace"]=true
	aw._release_protection(0,state)
	check(host.runtime.calls.has("braceForImpact start=false") and not host.runtime.calls.has("stopAllBehaviours"),"owned cleanup stops only its native behavior")
	state["hazard_node"]=prop;state["brace"]=0.22;state["use_native_brace"]=false
	aw._protect_body(0,state,host.runtime.frames,1.0/60.0)
	check(host.runtime.calls.has("wall:3") and host.runtime.calls.has("compact_pose"),"close object dispatches native wall contacts and compact muscle targets")
	host.recovery.shot=true
	aw._network_update(0,state,1.0/60.0,true)
	check(state["network"]["owner"]["arms"]=="shot" and state["network_threat"].is_empty(),"actual shot sensor yields object ownership")
	check(not aw.allows_getup(0) and not aw.allows_freefall(0),"shot excludes automatic get-up and freefall entry")
	for call:String in host.runtime.calls:check(not call.begins_with("walk") and not call.contains("upperBodyFlinch"),"no dodge or generic flinch dispatch")
	aw.erase(0);check(not aw.network.actors.has(0),"actor removal clears network state")
	host.queue_free()
	print("OPENPHORIA_CHECKS=",checks," FAILURES=",failures)
	quit(1 if failures else 0)
