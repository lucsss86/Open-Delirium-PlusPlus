extends SceneTree
var checked:int = 0
var failed:int = 0
func _initialize()->void:
	_walk("res://")
	print("SCRIPT_CHECKS=",checked," FAILURES=",failed)
	quit(1 if failed else 0)
func _walk(path:String)->void:
	for file:String in DirAccess.get_files_at(path):
		if file.ends_with(".gd"):
			var script:Script=load(path.path_join(file))
			checked+=1
			if script==null or not script.can_instantiate():
				failed+=1;printerr("SCRIPT_LOAD_FAILED "+path.path_join(file))
	for dir:String in DirAccess.get_directories_at(path):
		if dir.begins_with("."):continue
		var sub:String=path.path_join(dir)
		if not FileAccess.file_exists(sub.path_join(".gdignore")):_walk(sub)
