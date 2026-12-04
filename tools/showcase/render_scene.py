"""Blender Workbench: render physical SDK frames, not authored motion."""
import bpy,json,gzip,sys,math
from pathlib import Path
from mathutils import Vector,Quaternion
root=Path(sys.argv[sys.argv.index('--')+1]);bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
with gzip.open(root/'native-traces.json.gz','rt') as f:data=json.load(f)
scene=bpy.context.scene;scene.render.engine='BLENDER_WORKBENCH';scene.render.resolution_x=1280;scene.render.resolution_y=720;scene.render.resolution_percentage=100
scene.render.image_settings.file_format='PNG';scene.world.color=(.025,.035,.05)
sh=scene.display.shading;sh.light='STUDIO';sh.color_type='OBJECT';sh.show_shadows=True;sh.show_cavity=True;sh.cavity_type='BOTH';sh.show_specular_highlight=True;sh.background_type='WORLD'
scene.view_settings.view_transform='Standard'
for i in range(-8,9):
 for j in range(-8,9):
  bpy.ops.mesh.primitive_cube_add(size=1,location=(i,j,-.025));o=bpy.context.object;o.scale=(.499,.499,.025);o.color=(.15,.19,.23,1) if (i+j)%2 else (.18,.22,.26,1)
nodes=[];meshes=[]
for i,p in enumerate(data['character']['build']):
 node=bpy.data.objects.new(p['name'],None);scene.collection.objects.link(node);node.rotation_mode='QUATERNION';nodes.append(node);parts=[]
 def adopt():
  o=bpy.context.object;o.parent=node;o.color=(.18,.49,.65,1) if i!=12 else (.83,.63,.35,1);parts.append(o)
 if p.get('boxed'):
  bpy.ops.mesh.primitive_cube_add(size=2);bpy.context.object.scale=p['boxed'];adopt()
 else:
  r=p['radius'];h=p.get('half',0)
  for y in ([0] if h==0 else [-h,h]):
   bpy.ops.mesh.primitive_uv_sphere_add(segments=16,ring_count=8,radius=r,location=(0,y,0));adopt()
  if h>0:
   bpy.ops.mesh.primitive_cylinder_add(vertices=16,radius=r,depth=h*2,rotation=(math.pi/2,0,0));adopt()
  for o in parts:
   for poly in o.data.polygons:poly.use_smooth=True
 meshes.append(parts)
bpy.ops.mesh.primitive_cube_add(size=2);box=bpy.context.object;box.color=(.85,.40,.16,1)
bpy.ops.object.camera_add();camera=bpy.context.object;scene.camera=camera;camera.data.type='ORTHO';camera.data.ortho_scale=3.4
for name,rows in data['traces'].items():
 out=root/'frames'/name;out.mkdir(parents=True,exist_ok=True)
 for number,row in enumerate(rows[::6]):
  f=row['frames'];n=row['network']
  for i,node in enumerate(nodes):
   v=f[i*7:i*7+7];node.location=v[:3];node.rotation_quaternion=Quaternion((v[6],v[3],v[4],v[5]))
   if i in [14,15,16,18,19,20]:
    a=n[2 if i<18 else 3]
    for o in meshes[i]:o.color=(.18+.18*a,.49+.35*a,.65-.2*a,1)
  obstacle=row.get('obstacle');box.hide_render=not bool(obstacle)
  if obstacle:box.location=obstacle[:3];box.scale=obstacle[7:10];box.rotation_mode='QUATERNION';box.rotation_quaternion=Quaternion((obstacle[6],*obstacle[3:6]))
  centre=Vector((f[0],f[1],.85));camera.location=centre+Vector((3.8,4.8,2.1));camera.rotation_euler=(centre-camera.location).to_track_quat('-Z','Y').to_euler()
  scene.render.filepath=str(out/f'{number:04d}.png');bpy.ops.render.render(write_still=True)
