# Metou 3D assets

Source assets produced with Blender and exported as GLB for macroquad.

## Kart

- `kart_medium.glb` — 176 vertices / 108 polygons, three materials.
- `kart_medium.blend` — editable Blender source.
- `reference/kart_concept.png` — concept sheet generated with the FreeLLMAPI image
  gateway; used as the design reference for the Blender model.

Rebuild the kart headlessly:

```bash
blender --background --python tools/blender/build_kart.py
```

or from the Blender MCP:

```python
exec(open('/home/herold/Projects/rust/gokart/tools/blender/build_kart.py').read())
```

The model faces **-Z** at heading 0, uses meters, and is loaded by `src/model.rs`.

## Items (v1)

- `item_boost.glb` — red turbo pod.
- `item_banana.glb` — yellow banana.
- `item_shell.glb` — green armored disc.
- `item_star.glb` — gold star.
- `item_crate.glb` — orange energy crate (also used for item boxes).
- `items.blend` — editable source containing all five.
- `reference/items_concept.png` — generated reference sheet.

`item_crate.glb` is drawn for item boxes, `item_banana.glb` for bananas,
`item_shell.glb` for green shells and `item_crate.glb` for fake boxes.
None of the models use textures; materials become vertex colours in `src/model.rs`.


## Props (v1)

- `prop_tree.glb`, `prop_rock.glb`, `prop_barn.glb`, `prop_cactus.glb`, `prop_lamp.glb`.
- `props.blend` — editable source.
- `reference/props_concept.png` — generated reference sheet.

The race places 24 deterministic props per track outside the walls (trees/barns/rocks
on Green Hills, lamps/barns/rocks on Sunset, trees/rocks on Frosty, cacti/rocks/barns
on Dusty).
