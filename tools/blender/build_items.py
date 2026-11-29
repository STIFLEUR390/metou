"""Build the first Metou item meshes and export one GLB per item."""
import bpy
import math
import os

ROOT = "/home/herold/Projects/rust/gokart"
OUT_DIR = os.path.join(ROOT, "assets/models")
COL_NAME = "Metou_Items"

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
    m.use_nodes = True
    m.diffuse_color = rgba
    bsdf = next((n for n in m.node_tree.nodes if n.type == 'BSDF_PRINCIPLED'), None)
    if bsdf:
        if bsdf.inputs.get("Base Color"): bsdf.inputs["Base Color"].default_value = rgba
        if bsdf.inputs.get("Metallic"): bsdf.inputs["Metallic"].default_value = metallic
        if bsdf.inputs.get("Roughness"): bsdf.inputs["Roughness"].default_value = roughness
    return m

red = mat("Item_Red", (0.78, 0.05, 0.04, 1.0), 0.1, 0.35)
white = mat("Item_White", (0.92, 0.92, 0.86, 1.0), 0.0, 0.5)
yellow = mat("Item_Yellow", (0.95, 0.72, 0.05, 1.0), 0.05, 0.4)
green = mat("Item_Green", (0.08, 0.55, 0.18, 1.0), 0.1, 0.4)
dark = mat("Item_Dark", (0.07, 0.08, 0.09, 1.0), 0.2, 0.45)
orange = mat("Item_Orange", (0.9, 0.38, 0.04, 1.0), 0.0, 0.45)
brown = mat("Item_Brown", (0.25, 0.12, 0.04, 1.0), 0.0, 0.7)

def link(obj):
    for c in list(obj.users_collection): c.objects.unlink(obj)
    col.objects.link(obj)

def cube(name, loc, dims, material):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc)
    o = bpy.context.object; o.name = name; o.dimensions = dims
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    o.data.materials.append(material); link(o); return o

def sphere(name, loc, scale, material, segments=16, rings=8):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=segments, ring_count=rings, radius=1.0, location=loc)
    o = bpy.context.object; o.name = name; o.scale = scale
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    o.data.materials.append(material); link(o); return o

def cyl(name, loc, radius, depth, material, vertices=16, rot=(0,0,0)):
    bpy.ops.mesh.primitive_cylinder_add(vertices=vertices, radius=radius, depth=depth, location=loc, rotation=rot)
    o = bpy.context.object; o.name = name
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    o.data.materials.append(material); link(o); return o

def join(objs, name):
    bpy.ops.object.select_all(action='DESELECT')
    for o in objs: o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    bpy.ops.object.join()
    o = bpy.context.object; o.name = name; o.data.name = name + "_Mesh"
    return o

def export(o, filename):
    bpy.ops.object.select_all(action='DESELECT')
    o.select_set(True); bpy.context.view_layer.objects.active = o
    bpy.ops.export_scene.gltf(filepath=os.path.join(OUT_DIR, filename), export_format='GLB', use_selection=True, export_apply=True)

# Boost pod: red sphere with two white chevron plates.
objs = [sphere("Boost_Body", (0,0,0.33), (0.33,0.33,0.30), red)]
for side in (-1, 1):
    objs.append(cube("Boost_Chevron", (side*0.27, 0, 0.36), (0.05, 0.18, 0.18), white))
boost = join(objs, "Item_Boost"); export(boost, "item_boost.glb")

# Banana: overlapping yellow spheres along an arc, brown tips.
objs = []
for i in range(7):
    t = -0.8 + i * 0.27
    x = math.sin(t) * 0.42
    z = 0.28 - math.cos(t) * 0.18
    r = 0.11 + 0.03 * (1.0 - abs(i - 3) / 3.0)
    objs.append(sphere(f"Banana_{i}", (x, 0, z), (r, r*0.9, r), yellow, segments=12, rings=6))
objs.append(cyl("Banana_Tip_A", (-0.32, 0, 0.20), 0.035, 0.10, brown, 6, (0,1.2,0)))
objs.append(cyl("Banana_Tip_B", (0.32, 0, 0.38), 0.035, 0.10, brown, 6, (0,1.2,0)))
banana = join(objs, "Item_Banana"); export(banana, "item_banana.glb")

# Armored disc drone: green disc, dark hub, white ring.
objs = [
    cyl("Shell_Body", (0,0,0.18), 0.38, 0.16, green, 20),
    cyl("Shell_Rim", (0,0,0.09), 0.40, 0.06, white, 20),
    cyl("Shell_Hub", (0,0,0.30), 0.13, 0.08, dark, 12),
]
for side in (-1, 1):
    objs.append(cube("Shell_Arm", (side*0.34, 0, 0.25), (0.22, 0.08, 0.05), dark))
shell = join(objs, "Item_Shell"); export(shell, "item_shell.glb")

# Star: extruded 5-point star.
verts = []
faces = []
for i in range(10):
    a = math.pi / 2 + i * math.pi / 5
    r = 0.42 if i % 2 == 0 else 0.18
    verts.append((math.cos(a)*r, math.sin(a)*r, 0.0))
    verts.append((math.cos(a)*r, math.sin(a)*r, 0.14))
for i in range(10):
    a = i*2; b = ((i+1) % 10)*2
    faces.append((a, b, b+1, a+1))
faces.append(tuple(range(0, 20, 2)))
faces.append(tuple(reversed(range(1, 20, 2))))
mesh = bpy.data.meshes.new("Item_Star_Mesh")
mesh.from_pydata(verts, [], faces); mesh.update()
star = bpy.data.objects.new("Item_Star", mesh); col.objects.link(star)
star.data.materials.append(yellow)
export(star, "item_star.glb")

# Energy crate: orange cube with frame bars and a dark side panel.
objs = [cube("Crate_Body", (0,0,0.33), (0.56,0.56,0.56), orange)]
for axis in ('x','y'):
    for side in (-1,1):
        dims = (0.62,0.08,0.62) if axis == 'y' else (0.08,0.62,0.62)
        loc = (0, side*0.28, 0.33) if axis == 'y' else (side*0.28, 0, 0.33)
        objs.append(cube("Crate_Frame", loc, dims, orange))
objs.append(cube("Crate_Panel", (0,0.285,0.33), (0.34,0.02,0.34), dark))
crate = join(objs, "Item_Crate"); export(crate, "item_crate.glb")

bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT_DIR, "items.blend"), copy=True)
print({"exported": ["item_boost.glb", "item_banana.glb", "item_shell.glb", "item_star.glb", "item_crate.glb"]})
