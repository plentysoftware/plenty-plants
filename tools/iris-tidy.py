"""Tidies the ONNX file tf2onnx makes from Iris 9 so every conversion comes out byte for byte the same (so the build
can pin it by SHA-256), and half the size:

  - every name inside the graph (nodes, values, weights) is renumbered in the graph's own order, and the tool's
    own notes (producer, doc strings, metadata) are cleared: tf2onnx's names carry temporary numbers that change
    from run to run;
  - weights that came from the model's float16 file (each value exactly a float16) are kept as float16 again, each
    with a Cast to float32 in front, so the file is about 9 MB like the TensorFlow Lite one and every value is the same.

  python iris-tidy.py <in.onnx> <out.onnx>
"""
import sys

import numpy as np
import onnx
from onnx import helper, numpy_helper, TensorProto


def tidy(src, dst):
    m = onnx.load(src)
    g = m.graph
    keep = {v.name for v in list(g.input) + list(g.output)}
    names = {}

    def rename(old, prefix):
        if not old or old in keep:
            return old
        if old not in names:
            names[old] = f"{prefix}{len(names)}"
        return names[old]

    # weights first, in the order they appear, then every value in node order
    for t in g.initializer:
        t.name = rename(t.name, "w")
    for i, n in enumerate(g.node):
        n.name = f"n{i}"
        n.doc_string = ""
        for j, x in enumerate(n.input):
            n.input[j] = rename(x, "v")
        for j, x in enumerate(n.output):
            n.output[j] = rename(x, "v")
    for v in g.value_info:
        v.name = rename(v.name, "v")
    del g.value_info[:]

    # float16 again where every value is exactly a float16
    casts = []
    for t in g.initializer:
        if t.data_type != TensorProto.FLOAT:
            continue
        a = numpy_helper.to_array(t)
        if a.size < 64:
            continue
        h = a.astype(np.float16)
        if not np.array_equal(h.astype(np.float32), a):
            continue
        name = t.name
        t.CopyFrom(numpy_helper.from_array(h, name + "h"))
        casts.append(helper.make_node("Cast", [name + "h"], [name], name=f"c{len(casts)}", to=TensorProto.FLOAT))
    nodes = casts + list(g.node)
    del g.node[:]
    g.node.extend(nodes)

    g.name = "iris9"
    g.doc_string = ""
    m.producer_name = "plenty-plants iris-tidy"
    m.producer_version = "1"
    m.doc_string = ""
    del m.metadata_props[:]
    onnx.checker.check_model(m)
    with open(dst, "wb") as f:
        f.write(m.SerializeToString(deterministic=True))
    print(f"{len(casts)} weights kept as float16")


if __name__ == "__main__":
    tidy(sys.argv[1], sys.argv[2])
