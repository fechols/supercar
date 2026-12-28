"""Run with Blender -b --factory-startup -P tools/lod.py."""

import bpy, struct
from pathlib import Path
import numpy as np


def cook(src):
    dest = Path("target") / (src.stem + ".mesh")
    if dest.exists() and dest.stat().st_mtime > max(
        src.stat().st_mtime, Path(__file__).stat().st_mtime
    ):
        return
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(src.absolute()), merge_vertices=True)
    objects = [o for o in bpy.context.scene.objects if o.type == "MESH"]
    obj = max(objects, key=lambda o: len(o.data.polygons))
    bpy.context.view_layer.objects.active = obj
    bpy.ops.object.select_all(action="DESELECT")
    for o in objects:
        o.select_set(True)
    if len(objects) > 1:
        bpy.ops.object.join()
    bpy.ops.object.transform_apply(location=True, scale=True, rotation=True)
    sizes = [len(obj.data.polygons), 820, 208] if int(src.name[1:3]) < 8 else [950, 375, 105]
    with dest.open("wb") as out:
        for size in sizes:
            mod = obj.modifiers.new("Race detail", "DECIMATE")
            mod.ratio = min(1.0, size / max(1, len(obj.data.polygons)))
            mod.use_collapse_triangulate = True
            graph = bpy.context.evaluated_depsgraph_get()
            ev = obj.evaluated_get(graph)
            mesh = ev.to_mesh()
            mesh.calc_loop_triangles()
            rows = []
            uv = mesh.uv_layers.active
            for t in mesh.loop_triangles:
                for i in t.loops:
                    x, y, z = mesh.vertices[mesh.loops[i].vertex_index].co
                    u, v = uv.data[i].uv if uv else (0.5, 0.5)
                    rows.append((x, z, -y, u, 1 - v))
            out.write(struct.pack("<I", len(rows)))
            out.write(np.asarray(rows, dtype="<f4").tobytes())
            ev.to_mesh_clear()
            obj.modifiers.remove(mod)


for src in sorted(Path("art/sources").glob("*.glb")):
    cook(src)
