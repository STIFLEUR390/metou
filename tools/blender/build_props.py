"""Build the first Metou scenery props and export one GLB per prop."""
import bpy
import math
import os

ROOT = "/home/herold/Projects/rust/gokart"
OUT_DIR = os.path.join(ROOT, "assets/models")
COL_NAME = "Metou_Props"

scene = bpy.context.scene
scene.unit_settings.system = 'METRIC'
if bpy.context.object and bpy.context.object.mode != 'OBJECT': bpy.ops.object.mode_set(mode='OBJECT')
old = bpy.data.collections.get(COL_NAME)
if old:
    for o in list(old.objects): bpy.data.objects.remove(o, do_unlink=True)
    bpy.data.collections.remove(old)
col = bpy.data.collections.new(COL_NAME); scene.collection.children.link(col)

def mat(name, rgba, metallic=0.0, roughness=0.6):
    m = bpy.data.materials.get(name) or bpy.data.materials.new(name)
    m.use_nodes = True; m.diffuse_color = rgba
    b = next((n for n in m.node_tree.nodes if n.type == 'BSDF_PRINCIPLED'), None)
    if b:
        if b.inputs.get("Base Color"): b.inputs["Base Color"].default_value = rgba
        if b.inputs.get("Metallic"): b.inputs["Metallic"].default_value = metallic
        if b.inputs.get("Roughness"): b.inputs["Roughness"].default_value = roughness
    return m

leaf = mat("Prop_Leaf", (0.18, 0.58, 0.12, 1.0)); leaf2 = mat("Prop_Leaf2", (0.25, 0.72, 0.16, 1.0))
bark = mat("Prop_Bark", (0.32, 0.18, 0.07, 1.0)); rockm = mat("Prop_Rock", (0.42, 0.44, 0.45, 1.0))
red = mat("Prop_Red", (0.62, 0.06, 0.05, 1.0)); roof = mat("Prop_Roof", (0.14, 0.14, 0.16, 1.0))
white = mat("Prop_White", (0.9, 0.9, 0.82, 1.0)); dark = mat("Prop_Dark", (0.12, 0.12, 0.13, 1.0))
cactus = mat("Prop_Cactus", (0.22, 0.55, 0.12, 1.0)); lamp = mat("Prop_Lamp", (0.18, 0.2, 0.22, 1.0))
glow = mat("Prop_Glow", (1.0, 0.9, 0.5, 1.0))

def link(o):
    for c in list(o.users_collection): c.objects.unlink(o)
    col.objects.link(o)

def cube(name, loc, dims, material, rot=(0,0,0)):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc, rotation=rot)
    o = bpy.context.object; o.name = name; o.dimensions = dims
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    o.data.materials.append(material); link(o); return o

def cyl(name, loc, radius, depth, material, vertices=10, rot=(0,0,0)):
    bpy.ops.mesh.primitive_cylinder_add(vertices=vertices, radius=radius, depth=depth, location=loc, rotation=rot)
    o = bpy.context.object; o.name = name
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    o.data.materials.append(material); link(o); return o

def sphere(name, loc, scale, material, seg=12, rings=6):
    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=2, radius=1.0, location=loc)
    o = bpy.context.object; o.name = name; o.scale = scale
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    o.data.materials.append(material); link(o); return o

def join(objs, name):
    bpy.ops.object.select_all(action='DESELECT')
    for o in objs: o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    bpy.ops.object.join(); o = bpy.context.object; o.name = name; o.data.name = name + "_Mesh"; return o

def export(o, filename):
    bpy.ops.object.select_all(action='DESELECT'); o.select_set(True); bpy.context.view_layer.objects.active = o
    bpy.ops.export_scene.gltf(filepath=os.path.join(OUT_DIR, filename), export_format='GLB', use_selection=True, export_apply=True)

# Round tree.
objs = [cyl("Tree_Trunk", (0,0,0.65), 0.16, 1.3, bark, 8), sphere("Tree_CrownA", (0,0,1.55), (0.72,0.72,0.62), leaf), sphere("Tree_CrownB", (0,0,2.1), (0.45,0.45,0.42), leaf2)]
tree = join(objs, "Prop_Tree"); export(tree, "prop_tree.glb")

# Rock cluster.
objs = [sphere("Rock_A", (0,0,0.36), (0.55,0.42,0.36), rockm), sphere("Rock_B", (0.42,0.12,0.22), (0.3,0.25,0.22), rockm), sphere("Rock_C", (-0.38,-0.1,0.18), (0.26,0.22,0.18), rockm)]
rock = join(objs, "Prop_Rock"); export(rock, "prop_rock.glb")

# Barn: body + gable roof + white door.
objs = [cube("Barn_Body", (0,0,1.1), (2.6,1.7,2.2), red), cube("Barn_Roof_L", (-0.62,0,2.55), (1.55,1.9,0.22), roof, (0,0.55,0)), cube("Barn_Roof_R", (0.62,0,2.55), (1.55,1.9,0.22), roof, (0,-0.55,0)), cube("Barn_Door", (0,-0.86,0.8), (0.9,0.04,1.1), white), cube("Barn_DoorX1", (0,-0.89,0.8), (0.08,0.02,1.05), red, (0,0.6,0)), cube("Barn_DoorX2", (0,-0.89,0.8), (0.08,0.02,1.05), red, (0,-0.6,0))]
barn = join(objs, "Prop_Barn"); export(barn, "prop_barn.glb")

# Cactus: trunk + two arms + base.
objs = [cyl("Cactus_Trunk", (0,0,1.0), 0.18, 2.0, cactus, 8), cyl("Cactus_ArmL", (-0.34,0,1.15), 0.12, 0.55, cactus, 8, (0,1.2,0)), cyl("Cactus_ArmL2", (-0.45,0,1.42), 0.12, 0.5, cactus, 8), cyl("Cactus_ArmR", (0.32,0,0.9), 0.11, 0.48, cactus, 8, (0,-1.2,0)), cyl("Cactus_ArmR2", (0.42,0,1.12), 0.11, 0.42, cactus, 8), cyl("Cactus_Base", (0,0,0.08), 0.42, 0.12, bark, 12)]
cactus_obj = join(objs, "Prop_Cactus"); export(cactus_obj, "prop_cactus.glb")

# Roadside lamp.
objs = [cyl("Lamp_Pole", (0,0,1.7), 0.08, 3.4, lamp, 8), cyl("Lamp_Base", (0,0,0.08), 0.24, 0.16, lamp, 10), sphere("Lamp_Head", (0,0,3.45), (0.22,0.22,0.16), glow), cyl("Lamp_Cap", (0,0,3.62), 0.16, 0.12, lamp, 8)]
lamp_obj = join(objs, "Prop_Lamp"); export(lamp_obj, "prop_lamp.glb")

bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT_DIR, "props.blend"), copy=True)
print({"exported": ["prop_tree.glb", "prop_rock.glb", "prop_barn.glb", "prop_cactus.glb", "prop_lamp.glb"]})
