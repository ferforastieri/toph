"""Re-export individual Toph meshes with Blender 4.3, without saving the scenes."""

from argparse import ArgumentParser
from pathlib import Path
import sys
from tempfile import TemporaryDirectory

import bpy

ART = Path(__file__).resolve().parent
sys.path.insert(0, str(ART))
from share_textures import convert


def prepare_materials():
    # In Blender, Patina is multiplied in the shader. glTF applies COLOR_0 itself.
    for material in bpy.data.materials:
        if not material.use_nodes:
            continue
        tree = material.node_tree
        for mix in list(tree.nodes):
            if mix.type != "MIX_RGB" or mix.blend_type != "MULTIPLY":
                continue
            mask = mix.inputs[2].links
            if not mask or getattr(mask[0].from_node, "layer_name", "") != "Patina":
                continue
            for link in list(mix.outputs[0].links):
                if mix.inputs[1].is_linked:
                    tree.links.new(mix.inputs[1].links[0].from_socket, link.to_socket)
                else:
                    link.to_socket.default_value = mix.inputs[1].default_value
            tree.nodes.remove(mix)


def export(obj, destination):
    bpy.ops.object.select_all(action="DESELECT")
    obj.location = (0, 0, 0)
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    path = destination / (obj.name + ".glb")
    result = bpy.ops.export_scene.gltf(
        filepath=str(path), use_selection=True, export_vertex_color="ACTIVE",
        export_all_vertex_colors=True,
    )
    if result != {"FINISHED"}:
        raise RuntimeError(f"Failed to export {obj.name}")
    convert(path, destination.parent / "solmar/materiais")


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("modules", nargs="+", help="Object names without .glb")
    parser.add_argument("--output", type=Path, default=ART.parent / "client")
    options = parser.parse_args(sys.argv[sys.argv.index("--") + 1:])
    target = options.output.resolve()
    target.mkdir(parents=True, exist_ok=True)
    pending = set(options.modules)
    with TemporaryDirectory(dir=target) as work:
        stage = Path(work)
        regional = ("Regioes", "Oficios", "Marcos", "Botanica", "Relevo", "Abetos")
        for source in ("Oficina", "Distancia", "Solmar", "Horizonte", *regional):
            bpy.ops.wm.open_mainfile(filepath=str(ART / (source + ".blend")), load_ui=False)
            prepare_materials()
            folder = stage / ("atlas" if source in regional else "solmar")
            folder.mkdir(exist_ok=True)
            for obj in bpy.context.scene.objects:
                if obj.name in pending and obj.type == "MESH":
                    export(obj, folder)
                    pending.remove(obj.name)
            if not pending:
                break
        if pending:
            parser.error(f"Unknown modules: {sorted(pending)}")
        # A local edit must never replace a shared texture used by other modules.
        images = list((stage / "solmar/materiais").glob("*"))
        for image in images:
            current = target / image.relative_to(stage)
            if current.exists() and current.read_bytes() != image.read_bytes():
                raise ValueError(f"Rename the modified texture in Blender: {image.name}")
        for asset in images + list(stage.glob("*/*.glb")):
            final = target / asset.relative_to(stage)
            final.parent.mkdir(parents=True, exist_ok=True)
            if not final.exists() or final.read_bytes() != asset.read_bytes():
                asset.replace(final)


if __name__ == "__main__":
    main()
