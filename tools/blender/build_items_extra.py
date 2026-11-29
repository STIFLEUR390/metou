"""Build the remaining Metou item meshes (red shell, blue shell, lightning, Boo)."""
import bpy
import math
import os

ROOT = "/home/herold/Projects/rust/gokart"
OUT_DIR = os.path.join(ROOT, "assets/models")
COL_NAME = "Metou_Items_Extra"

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
blue = mat("Item_Blue", (0.06, 0.22, 0.85, 1.0), 0.1, 0.35)
white = mat("Item_White", (0.92, 0.92, 0.86, 1.0), 0.0, 0.5)
yellow = mat("Item_Yellow", (0.95, 0.72, 0.05, 1.0), 0.05, 0.4)
dark = mat("Item_Dark", (0.07, 0.08, 0.09, 1.0), 0.2, 0.45)

def link(obj):
    for c in list(obj.users_collection): c.objects.unlink(obj)
    col.objects.link(obj)

def cube(name, loc, dims, material):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc)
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

# Red shell: glossy red dome on a white rim with dark tread.
objs = [sphere("RedShell_Dome", (0, 0, 0.16), (0.36, 0.36, 0.24), red),
        cyl("RedShell_Rim", (0, 0, 0.08), 0.40, 0.08, white, 20),
        cyl("RedShell_Tread", (0, 0, 0.03), 0.37, 0.05, dark, 20)]
for i in range(6):
    a = i * math.pi / 3
    objs.append(cube("RedShell_Plate", (math.cos(a) * 0.20, math.sin(a) * 0.20, 0.34), (0.10, 0.10, 0.04), white))
s = join(objs, "Item_RedShell"); export(s, "item_redshell.glb")

# Blue shell: blue spiked dome on a white rim.
objs = [sphere("BlueShell_Dome", (0, 0, 0.16), (0.36, 0.36, 0.24), blue),
        cyl("BlueShell_Rim", (0, 0, 0.08), 0.40, 0.08, white, 20),
        cyl("BlueShell_Tread", (0, 0, 0.03), 0.37, 0.05, dark, 20)]
for i in range(8):
    a = i * math.pi / 4
    tilt = 0.9
    objs.append(cone("BlueShell_Spike", (math.cos(a) * 0.34, math.sin(a) * 0.34, 0.26), 0.07, 0.0, 0.16, white, 8, (tilt * math.sin(a), -tilt * math.cos(a), 0)))
    objs.append(cone("BlueShell_Top", (math.cos(a) * 0.16, math.sin(a) * 0.16, 0.42), 0.06, 0.0, 0.14, white, 8, (0.5 * math.sin(a), -0.5 * math.cos(a), 0)))
s = join(objs, "Item_BlueShell"); export(s, "item_blueshell.glb")

# Lightning: extruded zig-zag bolt standing in the XY plane, facing -Z.
pts = [(-0.10, 0.42), (0.20, 0.42), (0.02, 0.10), (0.26, 0.10), (-0.12, -0.44), (-0.02, -0.06), (-0.28, -0.06)]
verts = []
for z in (-0.07, 0.07):
    for x, y in pts: verts.append((x, y, z))
faces = [tuple(range(len(pts))), tuple(reversed(range(len(pts), 2 * len(pts))))]
for i in range(len(pts)):
    j = (i + 1) % len(pts)
    faces.append((i, j, j + len(pts), i + len(pts)))
mesh = bpy.data.meshes.new("Item_Lightning_Mesh")
mesh.from_pydata(verts, [], faces); mesh.update()
bolt = bpy.data.objects.new("Item_Lightning", mesh); col.objects.link(bolt)
bolt.data.materials.append(yellow)
bolt.location = (0, 0, 0.07)
bpy.ops.object.select_all(action='DESELECT'); bolt.select_set(True); bpy.context.view_layer.objects.active = bolt
bpy.ops.object.transform_apply(location=True, rotation=False, scale=False)
export(bolt, "item_lightning.glb")

# Boo: rounded white ghost, black eyes, small arms and tail lobes.
objs = [sphere("Boo_Body", (0, 0, 0.58), (0.40, 0.34, 0.46), white),
        sphere("Boo_Skirt", (0, 0.02, 0.28), (0.42, 0.30, 0.22), white)]
for sx in (-1, 1):
    objs.append(sphere("Boo_Arm", (sx * 0.42, 0, 0.58), (0.16, 0.10, 0.12), white, 10, 6))
    objs.append(sphere("Boo_Tail", (sx * 0.18, 0.06, 0.10), (0.18, 0.14, 0.12), white, 10, 6))
    objs.append(sphere("Boo_Eye", (sx * 0.14, 0.33, 0.74), (0.055, 0.03, 0.085), dark, 10, 6))
objs.append(sphere("Boo_Mouth", (0, 0.355, 0.52), (0.05, 0.02, 0.035), dark, 8, 4))
s = join(objs, "Item_Boo"); export(s, "item_boo.glb")

bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT_DIR, "items_extra.blend"), copy=True)
print({"exported": ["item_redshell.glb", "item_blueshell.glb", "item_lightning.glb", "item_boo.glb"]})
