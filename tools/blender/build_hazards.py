"""Build the Metou hazard props: train, mole, snowman and penguin."""
import bpy
import math
import os

ROOT = "/home/herold/Projects/rust/gokart"
OUT_DIR = os.path.join(ROOT, "assets/models")
COL_NAME = "Metou_Hazards"

scene = bpy.context.scene
scene.unit_settings.system = 'METRIC'
if bpy.context.object and bpy.context.object.mode != 'OBJECT':
    bpy.ops.object.mode_set(mode='OBJECT')
old = bpy.data.collections.get(COL_NAME)
if old:
    for obj in list(old.objects): bpy.data.objects.remove(obj, do_unlink=True)
    bpy.data.collections.remove(old)
col = bpy.data.collections.new(COL_NAME)
scene.collection.children.link(col)

def mat(name, rgba, metallic=0.0, roughness=0.5):
    m = bpy.data.materials.get(name) or bpy.data.materials.new(name)
    m.use_nodes = True; m.diffuse_color = rgba
    bsdf = next((n for n in m.node_tree.nodes if n.type == 'BSDF_PRINCIPLED'), None)
    if bsdf:
        if bsdf.inputs.get("Base Color"): bsdf.inputs["Base Color"].default_value = rgba
        if bsdf.inputs.get("Metallic"): bsdf.inputs["Metallic"].default_value = metallic
        if bsdf.inputs.get("Roughness"): bsdf.inputs["Roughness"].default_value = roughness
    return m

black = mat("Hazard_Black", (0.06, 0.06, 0.07, 1.0), 0.2, 0.4)
green = mat("Hazard_Green", (0.07, 0.45, 0.14, 1.0), 0.1, 0.4)
red = mat("Hazard_Red", (0.68, 0.06, 0.04, 1.0), 0.1, 0.4)
steel = mat("Hazard_Steel", (0.5, 0.52, 0.55, 1.0), 0.7, 0.3)
light = mat("Hazard_Light", (1.0, 0.9, 0.55, 1.0))
brown = mat("Hazard_Brown", (0.32, 0.19, 0.09, 1.0), 0.0, 0.7)
dirt = mat("Hazard_Dirt", (0.28, 0.18, 0.10, 1.0), 0.0, 0.85)
white = mat("Hazard_White", (0.94, 0.94, 0.90, 1.0), 0.0, 0.45)
orange = mat("Hazard_Orange", (0.95, 0.48, 0.06, 1.0), 0.0, 0.45)
pink = mat("Hazard_Pink", (0.9, 0.45, 0.45, 1.0), 0.0, 0.5)
blue = mat("Hazard_Blue", (0.1, 0.25, 0.6, 1.0), 0.1, 0.4)

def link(o):
    for c in list(o.users_collection): c.objects.unlink(o)
    col.objects.link(o)

def cube(name, loc, dims, material, rot=(0, 0, 0)):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc, rotation=rot)
    o = bpy.context.object; o.name = name; o.dimensions = dims
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    o.data.materials.append(material); link(o); return o

def sphere(name, loc, scale, material, segments=16, rings=8, rot=(0, 0, 0)):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=segments, ring_count=rings, radius=1.0, location=loc, rotation=rot)
    o = bpy.context.object; o.name = name; o.scale = scale
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    o.data.materials.append(material); link(o); return o

def cyl(name, loc, radius, depth, material, vertices=16, rot=(0, 0, 0)):
    bpy.ops.mesh.primitive_cylinder_add(vertices=vertices, radius=radius, depth=depth, location=loc, rotation=rot)
    o = bpy.context.object; o.name = name
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    o.data.materials.append(material); link(o); return o

def cone(name, loc, r1, r2, depth, material, vertices=10, rot=(0, 0, 0)):
    bpy.ops.mesh.primitive_cone_add(vertices=vertices, radius1=r1, radius2=r2, depth=depth, location=loc, rotation=rot)
    o = bpy.context.object; o.name = name
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    o.data.materials.append(material); link(o); return o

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

# Steam locomotive: boiler + cab + chimney, front toward -Y.
objs = [
    cyl("Train_Boiler", (0, -0.9, 1.55), 0.82, 3.4, black, 16, (1.5708, 0, 0)),
    cyl("Train_Boiler_Band", (0, -0.9, 1.55), 0.86, 0.18, green, 16, (1.5708, 0, 0)),
    cube("Train_Cab", (0, 1.35, 1.60), (2.0, 2.0, 2.0), green),
    cube("Train_Cab_Roof", (0, 1.35, 2.66), (2.25, 2.2, 0.14), black),
    cube("Train_Window_F", (0, 0.34, 1.95), (1.2, 0.06, 0.55), light),
    cube("Train_Window_SL", (-1.01, 1.35, 1.95), (0.06, 0.9, 0.55), light),
    cube("Train_Window_SR", (1.01, 1.35, 1.95), (0.06, 0.9, 0.55), light),
    cyl("Train_Chimney", (0, -2.15, 2.85), 0.30, 0.9, black, 12),
    cyl("Train_Chimney_Top", (0, -2.15, 3.34), 0.40, 0.18, black, 12),
    cyl("Train_Dome", (0, -0.35, 2.45), 0.28, 0.35, green, 12),
    sphere("Train_Headlight", (0, -2.62, 1.9), (0.20, 0.10, 0.20), light, 12, 6),
    cube("Train_Buffer", (0, -2.72, 0.85), (1.9, 0.24, 0.28), red),
    cube("Train_Cowcatcher", (0, -2.62, 0.34), (1.7, 0.5, 0.3), red, (0.5, 0, 0)),
]
for x in (-1.02, 1.02):
    for y in (-1.9, -0.6, 0.7, 1.7):
        objs.append(cyl("Train_Wheel", (x, y, 0.52), 0.42, 0.16, black, 12, (0, 1.5708, 0)))
join_export(objs, "Hazard_Train", "hazard_train.glb")

# Monty Mole popping out of a dirt mound.
objs = [
    sphere("Mole_Mound", (0, 0, 0.35), (1.05, 1.05, 0.35), dirt, 14, 7),
    sphere("Mole_Body", (0, 0.05, 0.82), (0.62, 0.55, 0.72), brown),
    sphere("Mole_Belly", (0, -0.22, 0.74), (0.38, 0.28, 0.45), pink, 12, 6),
    sphere("Mole_Nose", (0, -0.52, 0.98), (0.12, 0.10, 0.09), pink, 10, 5),
    cube("Mole_Tooth", (0, -0.50, 0.82), (0.12, 0.06, 0.16), white),
]
for sx in (-1, 1):
    objs.append(sphere("Mole_Eye", (sx * 0.17, -0.44, 1.14), (0.06, 0.04, 0.07), black, 8, 4))
    objs.append(sphere("Mole_Paw", (sx * 0.55, -0.25, 0.42), (0.18, 0.16, 0.10), brown, 10, 5))
join_export(objs, "Hazard_Mole", "hazard_mole.glb")

# Snowman: three snowballs, carrot nose, top hat, twig arms.
objs = [
    sphere("Snowman_Base", (0, 0, 0.62), (0.62, 0.60, 0.62), white),
    sphere("Snowman_Mid", (0, 0, 1.34), (0.44, 0.42, 0.44), white),
    sphere("Snowman_Head", (0, 0, 1.92), (0.32, 0.31, 0.32), white),
    cone("Snowman_Nose", (0, -0.40, 1.94), 0.07, 0.0, 0.34, orange, 8, (-1.5708, 0, 0)),
    cyl("Snowman_Hat_Brim", (0, 0, 2.20), 0.36, 0.05, black, 16),
    cyl("Snowman_Hat_Top", (0, 0, 2.44), 0.24, 0.42, black, 16),
    cube("Snowman_Scarf", (0, 0, 1.66), (0.62, 0.56, 0.10), red),
    cube("Snowman_Belly", (0, -0.58, 0.74), (0.24, 0.06, 0.24), red),
]
for sx in (-1, 1):
    objs.append(sphere("Snowman_Eye", (sx * 0.12, -0.27, 2.02), (0.04, 0.03, 0.04), black, 8, 4))
    objs.append(cyl("Snowman_Arm", (sx * 0.72, 0, 1.44), 0.04, 0.8, brown, 6, (0, 0.9 * sx, 0)))
join_export(objs, "Hazard_Snowman", "hazard_snowman.glb")

# Penguin: black body, white belly, orange beak and feet.
objs = [
    sphere("Penguin_Body", (0, 0, 0.62), (0.36, 0.32, 0.55), black),
    sphere("Penguin_Belly", (0, -0.16, 0.60), (0.26, 0.20, 0.42), white),
    sphere("Penguin_Head", (0, -0.02, 1.12), (0.28, 0.26, 0.26), black),
    cone("Penguin_Beak", (0, -0.32, 1.10), 0.09, 0.0, 0.22, orange, 8, (-1.5708, 0, 0)),
    cube("Penguin_Foot_L", (-0.16, -0.10, 0.06), (0.20, 0.28, 0.08), orange),
    cube("Penguin_Foot_R", (0.16, -0.10, 0.06), (0.20, 0.28, 0.08), orange),
]
for sx in (-1, 1):
    objs.append(sphere("Penguin_Wing", (sx * 0.34, 0.02, 0.66), (0.09, 0.20, 0.36), black, 10, 5, (0, 0.25 * sx, 0)))
    objs.append(sphere("Penguin_Eye_White", (sx * 0.11, -0.25, 1.18), (0.07, 0.03, 0.07), white, 8, 4))
    objs.append(sphere("Penguin_Eye", (sx * 0.11, -0.27, 1.18), (0.035, 0.02, 0.035), black, 8, 4))
join_export(objs, "Hazard_Penguin", "hazard_penguin.glb")

bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT_DIR, "hazards.blend"), copy=True)
print({"exported": ["hazard_train.glb", "hazard_mole.glb", "hazard_snowman.glb", "hazard_penguin.glb"]})
