"""Build a low-poly Metou kart in Blender and export GLB + .blend copy.

Run inside Blender (MCP): exec(open('/home/herold/Projects/rust/gokart/tools/blender/build_kart.py').read())
Or headless: blender --background --python tools/blender/build_kart.py
"""
import bpy
import os
import math

ROOT = "/home/herold/Projects/rust/gokart"
OUT_GLB = os.path.join(ROOT, "assets/models/kart_medium.glb")
OUT_BLEND = os.path.join(ROOT, "assets/models/kart_medium.blend")
COL_NAME = "Metou_Kart"

scene = bpy.context.scene
scene.unit_settings.system = 'METRIC'
bpy.context.view_layer.objects.active = None
if bpy.context.object and bpy.context.object.mode != 'OBJECT':
    bpy.ops.object.mode_set(mode='OBJECT')

# Rebuild only our own collection; leave the default scene objects alone.
old = bpy.data.collections.get(COL_NAME)
if old:
    for obj in list(old.objects):
        bpy.data.objects.remove(obj, do_unlink=True)
    bpy.data.collections.remove(old)
col = bpy.data.collections.new(COL_NAME)
scene.collection.children.link(col)

def move_to_col(obj):
    for c in list(obj.users_collection):
        c.objects.unlink(obj)
    col.objects.link(obj)

def mat(name, rgba, metallic=0.0, roughness=0.6):
    m = bpy.data.materials.get(name) or bpy.data.materials.new(name)
    m.use_nodes = True
    m.diffuse_color = rgba
    bsdf = next((n for n in m.node_tree.nodes if n.type == 'BSDF_PRINCIPLED'), None)
    if bsdf:
        if bsdf.inputs.get("Base Color"): bsdf.inputs["Base Color"].default_value = rgba
        if bsdf.inputs.get("Metallic"): bsdf.inputs["Metallic"].default_value = metallic
        if bsdf.inputs.get("Roughness"): bsdf.inputs["Roughness"].default_value = roughness
    return m

body_mat = mat("Kart_Red", (0.72, 0.05, 0.04, 1.0), 0.1, 0.45)
dark_mat = mat("Kart_Dark", (0.08, 0.08, 0.09, 1.0), 0.2, 0.5)
metal_mat = mat("Kart_Metal", (0.55, 0.56, 0.6, 1.0), 0.8, 0.3)

created = []
wheels = []

def cube(name, loc, dims, material):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc)
    o = bpy.context.object
    o.name = name
    o.dimensions = dims
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    o.data.materials.append(material)
    move_to_col(o)
    created.append(o)
    return o

def wheel(name, loc):
    bpy.ops.mesh.primitive_cylinder_add(vertices=16, radius=0.3, depth=0.32, location=loc, rotation=(0.0, 1.57079632679, 0.0))
    o = bpy.context.object
    o.name = name
    # Keep the object origin at the hub so the glTF node pivot can spin the wheel.
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    o.data.materials.append(dark_mat)
    move_to_col(o)
    created.append(o)
    wheels.append(o)
    return o

# Blender: X = width, Y = length, Z = up. Body points toward -Y.
cube("Kart_Body", (0.0, 0.0, 0.36), (1.30, 2.20, 0.30), body_mat)
cube("Kart_Cabin", (0.0, 0.10, 0.58), (0.86, 1.15, 0.24), dark_mat)
cube("Kart_Nose", (0.0, -1.02, 0.26), (1.15, 0.38, 0.18), body_mat)
cube("Kart_Spoiler_Bar", (0.0, 0.98, 0.70), (1.30, 0.10, 0.08), dark_mat)
cube("Kart_Spoiler_L", (-0.48, 0.93, 0.56), (0.08, 0.08, 0.30), metal_mat)
cube("Kart_Spoiler_R", (0.48, 0.93, 0.56), (0.08, 0.08, 0.30), metal_mat)
for name, x, y in [("Wheel_FL", -0.72, -0.74), ("Wheel_FR", 0.72, -0.74), ("Wheel_RL", -0.72, 0.78), ("Wheel_RR", 0.72, 0.78)]:
    wheel(name, (x, y, 0.30))

# Join the body into one object; wheels stay separate nodes for spin/steer.
body = [o for o in created if o not in wheels]
bpy.ops.object.select_all(action='DESELECT')
for o in body:
    o.select_set(True)
bpy.context.view_layer.objects.active = body[0]
bpy.ops.object.join()
kart = bpy.context.object
kart.name = "Kart_Body"
kart.data.name = "Kart_Body_Mesh"
move_to_col(kart)
# Export with the nose toward -Z (the game's heading 0 forward).
for o in [kart] + wheels:
    o.rotation_euler[2] = math.pi
    if o in wheels:
        # Rotate the hub around the kart origin too; the mesh rotation alone would keep it misplaced.
        o.location = (-o.location.x, -o.location.y, o.location.z)
    bpy.ops.object.select_all(action='DESELECT')
    o.select_set(True)
    bpy.context.view_layer.objects.active = o
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=False)

# Export the body and the four wheel nodes.
bpy.ops.object.select_all(action='DESELECT')
kart.select_set(True)
for o in wheels:
    o.select_set(True)
bpy.context.view_layer.objects.active = kart
os.makedirs(os.path.dirname(OUT_GLB), exist_ok=True)
bpy.ops.export_scene.gltf(filepath=OUT_GLB, export_format='GLB', use_selection=True, export_apply=True)
bpy.ops.wm.save_as_mainfile(filepath=OUT_BLEND, copy=True)

result = {"glb": OUT_GLB, "blend": OUT_BLEND, "objects": len(created), "wheels": [o.name for o in wheels], "vertices": len(kart.data.vertices), "polygons": len(kart.data.polygons)}
print(result)
