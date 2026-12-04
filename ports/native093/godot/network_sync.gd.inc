func _network_locked(id:int)->bool:
	if not host._delirium_awareness_active():return true
	if host._skate_owns(id) or host._native_owns(id) or host.drag_id==id or host.taxi_holds.has(id) or host.gta_task_holds.has(id) or runtime.is_dead(id):return true
	if host.recovery.shot_locked(id) or host.recovery.frozen.has(id) or host.recovery.active(id) or host.recovery.action_states.has(id) or host.recovery.aim_states.has(id):return true
	if host.native_walk_aim.has(id) or host.native_following.has(id) or (host.injuries!=null and host.injuries.owns(id)) or (host.fire_system!=null and host.fire_system.active(id)):return true
	if states.has(id):
		var s:Dictionary=states[id]
		if not s["ledge"].is_empty() or s["air_pose"] or s.get("upright_drive",false):return true
	if host.sandbox!=null:
		var b=host.sandbox.brain
		if b.player_aiming.has(id) or b.actions.has(id) or b.restrained.has(id) or b.manual_active.has(id) or b.emotions.owns(id) or host.sandbox.player_tools.owns(id):return true
	return false

func before_native_step()->void:
	# After all host controllers, immediately before the single native solver.
	# This also covers actors replaced by existing animation handoffs.
	for id in host.agents:
		runtime.network_enable(id,1)
		runtime.network_lock(id,1 if _network_locked(id) else 0)
