extends RefCounted
## Authored OpenPhoria orchestration, adapted from OpenPhoria 98dfed9.
## The native SDK retains all joints, muscles, contacts and physical reactions.
## This policy is not a recovered GTA IV HazardAwareness implementation.
const NODES := ["balance","recovery","hazard","shield","brace","look","freefall","getup","reach","grab","avoidance","landing","locomotion","shield_action"]
var actors:Dictionary = {}
var blend_seconds:float = 0.10
var stable_seconds:float = 0.20
var fallen_seconds:float = 0.35

func erase(id:int)->void:
	actors.erase(id)

func _unit(v:Variant)->float:
	var x:float = float(v)
	return clampf(x,0.0,1.0) if is_finite(x) else 0.0

func _owner(weights:Dictionary,options:Array)->String:
	var best:String = "none"
	var weight:float = 0.01
	for node:String in options:
		if float(weights[node]) > weight:
			best = node
			weight = float(weights[node])
	return best

func tick(id:int,s:Dictionary,dt:float)->Dictionary:
	if not actors.has(id):
		var weights:Dictionary = {}
		for node:String in NODES:weights[node] = 0.0
		actors[id] = {"state":"airborne","weights":weights,"stable":0.0,"down":0.0,"landing":0.0,"seen":false,"rearmed":false}
	var a:Dictionary = actors[id]
	if not is_finite(dt) or dt <= 0.0:return _frame(a,false,false)
	dt = minf(dt,0.1)
	var disturbance:float = _unit(s.get("disturbance",0.0))
	var hazard:float = maxf(_unit(s.get("hazard",0.0)),0.5 if s.get("object_near",false) else 0.0)
	var feet:bool = s.get("foot_contact",false)
	var body:bool = s.get("body_contact",false)
	var supported:bool = feet and s.get("upright",false) and s.get("support_reachable",false)
	var calm:bool = is_finite(float(s.get("angular_speed",INF))) and absf(float(s.get("angular_speed",INF))) < 1.0 and disturbance < 0.20
	var lock:String = str(s.get("lock",""))
	var previous:String = a["state"]
	a["stable"] = float(a["stable"])+dt if supported and calm else 0.0
	a["down"] = float(a["down"])+dt if body and not supported and calm and lock.is_empty() else 0.0
	var rearm:bool = false
	var getup:bool = false
	if not lock.is_empty():a["state"] = "get_up" if lock == "getup" else previous
	elif supported:
		a["state"] = "idle" if float(a["stable"]) >= stable_seconds else "disturbed"
		if s.get("runtime_fallen",false) and not a["rearmed"]:
			rearm = true
			a["rearmed"] = true
	elif not feet and not body:a["state"] = "airborne"
	elif body:
		if float(a["down"]) >= fallen_seconds and s.get("getup_clear",false) and hazard < 0.25:
			a["state"] = "get_up"
			getup = previous != "get_up"
		else:a["state"] = "fallen"
	else:a["state"] = "disturbed"
	if not s.get("runtime_fallen",false) or not supported:a["rearmed"] = false
	if (a["seen"] and previous == "airborne" and feet) or s.get("landing_contact",false):a["landing"] = 0.18
	else:a["landing"] = maxf(0.0,float(a["landing"])-dt)
	a["seen"] = true
	var tti:float = float(s.get("time_to_impact",INF))
	var imminent:bool = is_finite(tti) and tti >= 0.0 and tti < 0.6
	var protect:bool = imminent or s.get("close_object",false)
	var target:Dictionary = {
		"balance":1.0 if supported else (0.45 if a["state"] == "disturbed" else 0.0),
		"recovery":1.0 if s.get("support_reachable",false) and (a["state"] != "idle" or s.get("runtime_fallen",false)) else 0.0,
		"hazard":hazard,"shield":hazard if protect else 0.0,
		"brace":maxf(disturbance,hazard*0.8 if protect else 0.0),
		"look":maxf(hazard*0.7,_unit(s.get("look_interest",0.0))),
		"freefall":1.0 if a["state"] == "airborne" else 0.0,
		"getup":1.0 if a["state"] == "get_up" else 0.0,
		"reach":0.8 if s.get("ledge_reachable",false) and not s.get("holding",false) else 0.0,
		"grab":1.0 if s.get("holding",false) else 0.0,
		"avoidance":0.0, # Requested: no automatic dodge or sidestep controller.
		"landing":1.0 if float(a["landing"]) > 0.0 else 0.0,
		"locomotion":_unit(s.get("locomotion_amount",0.0)) if supported else 0.0,
		"shield_action":hazard if protect else 0.0}
	var alpha:float = minf(1.0,dt/maxf(blend_seconds,0.001))
	for node:String in NODES:
		a["weights"][node] = lerpf(float(a["weights"][node]),float(target[node]),alpha)
	var frame:Dictionary = _frame(a,rearm,getup)
	var w:Dictionary = frame["importance"]
	frame["owner"] = {
		"legs":_owner(w,["balance","recovery"] if supported else ["getup","freefall","recovery","balance"]),
		"arms":_owner(w,["grab","shield","shield_action","brace","reach","getup","freefall"]),
		"spine":_owner(w,["brace","landing","getup","freefall","balance"]),
		"head":_owner(w,["look","shield","brace"])}
	# Ownership is immediate, even while importance fades. Never send cleanup
	# over a new ShotTask, get-up animation, fire task or manual gesture.
	if not lock.is_empty():
		for limb:String in frame["owner"]:frame["owner"][limb] = lock
		frame["rearm_balance"] = false
		frame["request_getup"] = false
	frame["lock"] = lock
	return frame

func _frame(a:Dictionary,rearm:bool,getup:bool)->Dictionary:
	return {"state":a["state"],"importance":a["weights"].duplicate(),"owner":{"legs":"none","arms":"none","spine":"none","head":"none"},"rearm_balance":rearm,"request_getup":getup,"lock":""}
