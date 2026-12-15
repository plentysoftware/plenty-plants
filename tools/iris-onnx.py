"""Turns the Iris 9 TensorFlow Lite file into ONNX for Plenty Core's plenty-ml (rten): our own small converter for the
nine kinds of step the model uses (DEQUANTIZE, CONV_2D, DEPTHWISE_CONV_2D, HARD_SWISH, ADD, MUL, MEAN,
FULLY_CONNECTED, SOFTMAX), written so the same input always gives the same bytes (tf2onnx's file changed from run to
run, so it couldn't be pinned). Inside, pictures are kept channels-first (ONNX's way); the input stays as TensorFlow
Lite takes it (1 x 320 x 320 x 3, values 0-255) with one transpose at the start. Weights that were float16 in the file
stay float16, each with a cast to float32, so every value is exactly as in the original and the file stays about 9 MB.
Anything the converter doesn't know stops it with its name: it never guesses.

  python iris-onnx.py <plants.tflite> <iris9.onnx>
"""
import sys

import numpy as np
import onnx
import tflite
from onnx import TensorProto, helper, numpy_helper

OPS = {v: k for k, v in tflite.BuiltinOperator.__dict__.items() if not k.startswith("_")}
NHWC_TO_NCHW = (0, 3, 1, 2)
AXIS = {0: 0, 1: 2, 2: 3, 3: 1}  # an NHWC axis in NCHW


class Convert:
    def __init__(self, buf):
        self.m = tflite.Model.GetRootAsModel(buf, 0)
        self.g = self.m.Subgraphs(0)
        self.nodes, self.inits = [], []
        self.n = 0
        self.consts = {}  # tensor index -> (array as float32, was float16)
        self.layout = {}  # tensor index -> "nchw" or "plain"

    def name(self, i):
        return f"t{i}"

    def fresh(self, base):
        self.n += 1
        return f"{base}_{self.n}"

    def tensor(self, i):
        return self.g.Tensors(i)

    def shape(self, i):
        return [int(x) for x in self.tensor(i).ShapeAsNumpy()]

    def buffer(self, i):
        t = self.tensor(i)
        b = self.m.Buffers(t.Buffer())
        if b is None or b.DataLength() == 0:
            return None
        dtype = {tflite.TensorType.FLOAT32: np.float32, tflite.TensorType.FLOAT16: np.float16,
                 tflite.TensorType.INT32: np.int32}.get(t.Type())
        if dtype is None:
            raise SystemExit(f"tensor {i}: a kind of number the converter doesn't know ({t.Type()})")
        return np.frombuffer(b.DataAsNumpy().tobytes(), dtype=dtype).reshape(self.shape(i))

    def const(self, i):
        if i in self.consts:
            return self.consts[i]
        a = self.buffer(i)
        if a is None:
            return None
        return (a, False) if a.dtype != np.float16 else (a.astype(np.float32), True)

    def add_init(self, base, arr, half):
        """A weight; float16 ones stay float16 with a cast in front. Returns the name the graph reads."""
        name = self.fresh(base)
        if half:
            h = arr.astype(np.float16)
            assert np.array_equal(h.astype(np.float32), arr), "a float16 weight changed"
            self.inits.append(numpy_helper.from_array(h, name + "_h"))
            self.nodes.append(helper.make_node("Cast", [name + "_h"], [name], name=self.fresh("cast"),
                                               to=TensorProto.FLOAT))
        else:
            self.inits.append(numpy_helper.from_array(np.ascontiguousarray(arr), name))
        return name

    def node(self, op, ins, outs, **attrs):
        self.nodes.append(helper.make_node(op, ins, outs, name=self.fresh(op.lower()), **attrs))

    def activation(self, out, act):
        """A fused activation after a step: returns the name the step itself writes, and the nodes to add after it."""
        A = tflite.ActivationFunctionType
        if act == A.NONE:
            return out, []
        raw = self.fresh("pre")
        if act == A.RELU:
            return raw, [helper.make_node("Relu", [raw], [out], name=self.fresh("relu"))]
        if act == A.RELU6:
            lo = self.add_init("lo", np.array(0.0, np.float32), False)
            hi = self.add_init("hi", np.array(6.0, np.float32), False)
            return raw, [helper.make_node("Clip", [raw, lo, hi], [out], name=self.fresh("clip"))]
        raise SystemExit(f"a fused activation the converter doesn't know ({act})")

    def operand(self, i, other_rank):
        """An input to ADD or MUL: a tensor already in the graph, or a constant laid out to broadcast as it did."""
        c = self.const(i)
        if c is None:
            return self.name(i)
        a, half = c
        if a.ndim == 4:
            a = a.transpose(NHWC_TO_NCHW)
        elif a.ndim == 1 and other_rank == 4 and a.size > 1:
            a = a.reshape(-1, 1, 1)
        return self.add_init("k", a, half)

    def options(self, op, cls):
        o = cls()
        t = op.BuiltinOptions()
        o.Init(t.Bytes, t.Pos)
        return o

    def pads(self, in_hw, k_hw, stride, dil, padding):
        if padding == tflite.Padding.VALID:
            return [0, 0, 0, 0]
        p = []
        for size, k, s, d in zip(in_hw, k_hw, stride, dil):
            out = -(-size // s)
            total = max((out - 1) * s + (k - 1) * d + 1 - size, 0)
            p.append((total // 2, total - total // 2))
        return [p[0][0], p[1][0], p[0][1], p[1][1]]

    def run(self):
        g = self.g
        inp, outp = g.Inputs(0), g.Outputs(0)
        in_name = self.tensor(inp).Name().decode()
        out_name = self.tensor(outp).Name().decode()
        self.node("Transpose", [in_name], [self.name(inp)], perm=list(NHWC_TO_NCHW))
        self.layout[inp] = "nchw"
        for k in range(g.OperatorsLength()):
            op = g.Operators(k)
            oc = self.m.OperatorCodes(op.OpcodeIndex())
            kind = OPS.get(max(oc.BuiltinCode(), oc.DeprecatedBuiltinCode()))
            ins = [op.Inputs(j) for j in range(op.InputsLength())]
            out = op.Outputs(0)
            o = self.name(out)
            if kind == "DEQUANTIZE":
                a = self.buffer(ins[0])
                if a is None or a.dtype != np.float16:
                    raise SystemExit("a DEQUANTIZE that isn't of float16 weights")
                self.consts[out] = (a.astype(np.float32), True)
                continue
            if kind in ("CONV_2D", "DEPTHWISE_CONV_2D"):
                depthwise = kind == "DEPTHWISE_CONV_2D"
                opt = self.options(op, tflite.DepthwiseConv2DOptions if depthwise else tflite.Conv2DOptions)
                w, half = self.const(ins[1])
                n, h, wd, c = self.shape(ins[0])
                if depthwise:
                    weights = w.transpose(3, 0, 1, 2)  # 1 H W C*m -> C*m 1 H W
                    group = c
                else:
                    weights = w.transpose(0, 3, 1, 2)  # O H W I -> O I H W
                    group = 1
                kh, kw = weights.shape[2], weights.shape[3]
                stride = [opt.StrideH(), opt.StrideW()]
                dil = [opt.DilationHFactor(), opt.DilationWFactor()]
                names = [self.name(ins[0]), self.add_init("w", weights, half)]
                if len(ins) > 2 and ins[2] >= 0:
                    b, bhalf = self.const(ins[2])
                    names.append(self.add_init("b", b, bhalf))
                raw, after = self.activation(o, opt.FusedActivationFunction())
                self.node("Conv", names, [raw], kernel_shape=[kh, kw], strides=stride, dilations=dil, group=group,
                          pads=self.pads([h, wd], [kh, kw], stride, dil, opt.Padding()))
                self.nodes.extend(after)
                self.layout[out] = "nchw"
            elif kind == "HARD_SWISH":
                self.node("HardSwish", [self.name(ins[0])], [o])
                self.layout[out] = self.layout[ins[0]]
            elif kind in ("ADD", "MUL"):
                opt = self.options(op, tflite.AddOptions if kind == "ADD" else tflite.MulOptions)
                live = [i for i in ins if self.const(i) is None]
                rank = len(self.shape(live[0])) if live else 0
                names = [self.operand(i, rank) for i in ins]
                raw, after = self.activation(o, opt.FusedActivationFunction())
                self.node("Add" if kind == "ADD" else "Mul", names, [raw])
                self.nodes.extend(after)
                self.layout[out] = self.layout[live[0]] if live else "plain"
            elif kind == "MEAN":
                opt = self.options(op, tflite.ReducerOptions)
                axes = [int(a) for a in self.buffer(ins[1]).reshape(-1)]
                if self.layout[ins[0]] == "nchw":
                    axes = [AXIS[a % 4] for a in axes]
                keep = 1 if opt.KeepDims() else 0
                self.node("ReduceMean", [self.name(ins[0])], [o], axes=axes, keepdims=keep)
                self.layout[out] = self.layout[ins[0]] if keep else "plain"
            elif kind == "FULLY_CONNECTED":
                opt = self.options(op, tflite.FullyConnectedOptions)
                w, half = self.const(ins[1])
                x = self.name(ins[0])
                if len(self.shape(ins[0])) != 2:
                    flat = self.fresh("flat")
                    self.node("Flatten", [x], [flat], axis=1)
                    x = flat
                names = [x, self.add_init("fc", w, half)]
                if len(ins) > 2 and ins[2] >= 0:
                    b, bhalf = self.const(ins[2])
                    names.append(self.add_init("fcb", b, bhalf))
                raw, after = self.activation(o, opt.FusedActivationFunction())
                self.node("Gemm", names, [raw], transB=1)
                self.nodes.extend(after)
                self.layout[out] = "plain"
            elif kind == "SOFTMAX":
                opt = self.options(op, tflite.SoftmaxOptions)
                if abs(opt.Beta() - 1.0) > 1e-9:
                    raise SystemExit("a SOFTMAX with a beta other than 1")
                self.node("Softmax", [self.name(ins[0])], [o], axis=-1)
                self.layout[out] = "plain"
            else:
                raise SystemExit(f"a step the converter doesn't know: {kind}")
        self.node("Identity", [self.name(outp)], [out_name])
        graph = helper.make_graph(
            self.nodes, "iris9",
            [helper.make_tensor_value_info(in_name, TensorProto.FLOAT, self.shape(inp))],
            [helper.make_tensor_value_info(out_name, TensorProto.FLOAT, self.shape(outp))],
            self.inits)
        model = helper.make_model(graph, producer_name="plenty-plants iris-onnx", producer_version="1",
                                  opset_imports=[helper.make_opsetid("", 15)])
        model.ir_version = 8
        onnx.checker.check_model(model)
        return model


if __name__ == "__main__":
    m = Convert(open(sys.argv[1], "rb").read()).run()
    with open(sys.argv[2], "wb") as f:
        f.write(m.SerializeToString(deterministic=True))
    print(f"{len(m.graph.node)} steps, {len(m.graph.initializer)} weights")
