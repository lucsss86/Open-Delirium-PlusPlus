extends "res://scripts/studio.gd"
var failures:=0
func check(ok:bool,label:String)->void:
	print("CHECK ",label," ",ok)
	if not ok:failures+=1
func _ready()->void:
	super._ready();frontend_active=false;call_deferred("begin")
func begin()->void:
	_set_stage("Room");_set_session(5);frontend_active=false
	if is_instance_valid(frontend):frontend.root.hide()
	dock_visible=false;ui_hidden=true;_update_layout()
	check(session_mode==5 and sandbox.player_tools.active(),"player sandbox active")
	var point:Vector2=render_image.get_global_rect().get_center()
	var e:=InputEventMouseMotion.new();e.position=point;e.relative=Vector2(12,0);e.device=0
	var before:float=yaw
	mouse_down=false;orbit_mouse=false
	check(_desktop_owned_input(e) and yaw!=before,"look without right mouse button")
	before=yaw;mouse_down=true
	check(_desktop_owned_input(e) and yaw!=before and mouse_down,"look while left tool button held")
	mouse_down=false
	var id:int=sandbox.hero
	runtime.bodyturn(id,Vector3(-1,0,0));_sync_native_network();runtime.step()
	check(runtime.bodyturn_status(id).size()==8,"player native BodyTurn ABI")
	Input.mouse_mode=Input.MOUSE_MODE_CAPTURED
	_open_tab(tab_index.get("Spawn",0))
	check(Input.mouse_mode==Input.MOUSE_MODE_VISIBLE,"UI releases mouse capture")
	print("PLAYER FREELOOK FAILURES ",failures)
	get_tree().quit(failures)
