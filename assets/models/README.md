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
