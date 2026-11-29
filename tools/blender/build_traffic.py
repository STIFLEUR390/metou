"""Build the four Sunset Speedway traffic vehicles and export one GLB each."""
import bpy
import math
import os

ROOT = "/home/herold/Projects/rust/gokart"
OUT_DIR = os.path.join(ROOT, "assets/models")
COL_NAME = "Metou_Traffic"

scene = bpy.context.scene; scene.unit_settings.system = 'METRIC'
if bpy.context.object and bpy.context.object.mode != 'OBJECT': bpy.ops.object.mode_set(mode='OBJECT')
old = bpy.data.collections.get(COL_NAME)
if old:
    for o in list(old.objects): bpy.data.objects.remove(o, do_unlink=True)
    bpy.data.collections.remove(old)
col = bpy.data.collections.new(COL_NAME); scene.collection.children.link(col)

def mat(name, rgba, metallic=0.0, roughness=0.5):
    m = bpy.data.materials.get(name) or bpy.data.materials.new(name)
    m.use_nodes = True; m.diffuse_color = rgba
    b = next((n for n in m.node_tree.nodes if n.type == 'BSDF_PRINCIPLED'), None)
    if b:
        if b.inputs.get("Base Color"): b.inputs["Base Color"].default_value = rgba
        if b.inputs.get("Metallic"): b.inputs["Metallic"].default_value = metallic
        if b.inputs.get("Roughness"): b.inputs["Roughness"].default_value = roughness
    return m

white = mat("Traffic_White", (0.9,0.9,0.86,1.0)); yellow = mat("Traffic_Yellow", (0.95,0.7,0.08,1.0))
red = mat("Traffic_Red", (0.62,0.07,0.05,1.0)); cyan = mat("Traffic_Cyan", (0.15,0.65,0.72,1.0))
glass = mat("Traffic_Glass", (0.08,0.13,0.18,1.0), 0.4, 0.15); black = mat("Traffic_Black", (0.06,0.06,0.07,1.0))
light = mat("Traffic_Light", (1.0,0.9,0.55,1.0))

def link(o):
    for c in list(o.users_collection): c.objects.unlink(o)
    col.objects.link(o)

def cube(name, loc, dims, material):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc)
    o = bpy.context.object; o.name = name; o.dimensions = dims
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    o.data.materials.append(material); link(o); return o

def cyl(name, loc, radius, depth, material, vertices=12, rot=(0,0,0)):
    bpy.ops.mesh.primitive_cylinder_add(vertices=vertices, radius=radius, depth=depth, location=loc, rotation=rot)
    o = bpy.context.object; o.name = name
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    o.data.materials.append(material); link(o); return o

def wheel(name, x, y, r=0.34):
    return cyl(name, (x, y, r), r, 0.22, black, 10, (0,1.5708,0))

def join_export(objs, name, filename):
    bpy.ops.object.select_all(action='DESELECT')
    for o in objs: o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    bpy.ops.object.join(); o = bpy.context.object; o.name = name; o.data.name = name + "_Mesh"
    # Nose is built toward -Y; rotate so the exported model faces -Z.
    o.rotation_euler[2] = math.pi
    bpy.ops.object.select_all(action='DESELECT'); o.select_set(True); bpy.context.view_layer.objects.active = o
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=False)
    bpy.ops.export_scene.gltf(filepath=os.path.join(OUT_DIR, filename), export_format='GLB', use_selection=True, export_apply=True)

# Car
objs = [cube("Car_Body",(0,0,0.55),(1.8,4.0,0.65),white), cube("Car_Cabin",(0,0.2,1.05),(1.5,2.0,0.5),glass), cube("Car_LightL",(-0.6,-2.02,0.65),(0.35,0.05,0.15),light), cube("Car_LightR",(0.6,-2.02,0.65),(0.35,0.05,0.15),light)]
for x in (-0.85,0.85):
    for y in (-1.25,1.25): objs.append(wheel("Car_Wheel",x,y))
join_export(objs,"Traffic_Car","traffic_car.glb")

# Bus
objs = [cube("Bus_Body",(0,0,1.15),(2.2,7.5,1.5),yellow), cube("Bus_Window",(0,-0.2,1.55),(2.24,5.8,0.55),glass), cube("Bus_LightL",(-0.7,-3.76,0.8),(0.35,0.05,0.2),light), cube("Bus_LightR",(0.7,-3.76,0.8),(0.35,0.05,0.2),light)]
for x in (-1.0,1.0):
    for y in (-2.6,2.6): objs.append(wheel("Bus_Wheel",x,y,0.42))
join_export(objs,"Traffic_Bus","traffic_bus.glb")

# Box truck
objs = [cube("Truck_Cab",(0,-2.0,1.0),(2.0,2.0,1.5),red), cube("Truck_Window",(0,-2.85,1.35),(1.6,0.08,0.5),glass), cube("Truck_Box",(0,1.1,1.2),(2.1,4.2,1.9),white), cube("Truck_LightL",(-0.65,-3.02,0.7),(0.35,0.05,0.18),light), cube("Truck_LightR",(0.65,-3.02,0.7),(0.35,0.05,0.18),light)]
for x in (-0.95,0.95):
    for y in (-2.4,0.2,2.6): objs.append(wheel("Truck_Wheel",x,y,0.4))
join_export(objs,"Traffic_Truck","traffic_truck.glb")

# Tanker
objs = [cube("Tanker_Cab",(0,-2.2,1.0),(2.0,1.9,1.5),cyan), cube("Tanker_Window",(0,-3.0,1.35),(1.6,0.08,0.5),glass), cyl("Tanker_Tank",(0,0.8,1.35),0.95,4.6,cyan,16,(1.5708,0,0)), cyl("Tanker_Cap",(0,-1.35,1.35),0.5,0.2,black,12,(1.5708,0,0)), cube("Tanker_LightL",(-0.65,-3.12,0.7),(0.35,0.05,0.18),light), cube("Tanker_LightR",(0.65,-3.12,0.7),(0.35,0.05,0.18),light)]
for x in (-0.95,0.95):
    for y in (-2.5,1.0,2.6): objs.append(wheel("Tanker_Wheel",x,y,0.4))
join_export(objs,"Traffic_Tanker","traffic_tanker.glb")

bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT_DIR, "traffic.blend"), copy=True)
print({"exported": ["traffic_car.glb", "traffic_bus.glb", "traffic_truck.glb", "traffic_tanker.glb"]})
