#!/bin/sh
# The plant identifier on the phone (Iris 9 by Bruno Paiva, CC BY 4.0, https://huggingface.co/brunopaiva15/iris):
# fetches its three files at a pinned revision, checks each against its SHA-256, converts the TensorFlow Lite model
# to ONNX once (tf2onnx, pinned versions) for Plenty Core's plenty-ml (rten), tidies it so every conversion is the
# same (tools/iris-tidy.py: names renumbered, float16 weights kept as float16), and checks the ONNX file against its pin
# too (crates/plants/src/identify.rs, IRIS9_ONNX). Nothing here is ever committed: the files are 9 MB.
# Usage: tools/iris-model.sh <folder>      (IRIS_PRINT=1 prints the ONNX file's SHA-256 instead of checking it)
set -eu
dir="${1:?the folder to put the model in}"
mkdir -p "$dir"
rev=0d5bd2131f62c7ccbb2af2dbf772e391397ab8b7
base="https://huggingface.co/brunopaiva15/iris/resolve/$rev"
onnx_sum=PINNED_LATER
ok() { [ -f "$dir/$1" ] && echo "$2  $dir/$1" | sha256sum -c --status -; }
fetch() {
  name="$1"; sum="$2"
  if ok "$name" "$sum"; then return 0; fi
  curl -sSfL --retry 3 -A "PlentyPlants (+https://github.com/plentysoftware/plenty-plants)" -o "$dir/$name" "$base/$name"
  if ! ok "$name" "$sum"; then rm -f "$dir/$name"; echo "$name isn't the pinned file" >&2; exit 1; fi
}
fetch plants.tflite a919ae6a24f7e7717a36d5213a800a3410f7cee0f694f5014ba8eb07f0a6caa3
fetch labels.txt b70fe9ba0fb2d8689285764568a06bbffe8bfa013caa8e15d63a2a19dfdd77dd
fetch model.json 473d532bf2461e6c16ed4d5991b5d5ab6564b671f46fdcb05a4233a546533ceb
if [ "${IRIS_PRINT:-}" != 1 ] && ok iris9.onnx "$onnx_sum"; then echo "Iris 9 ready in $dir"; exit 0; fi
venv="${IRIS_VENV:-$dir/.venv}"
if [ ! -x "$venv/bin/python" ]; then
  python3 -m venv "$venv"
  "$venv/bin/pip" -q install tensorflow-cpu==2.15.1 tf2onnx==1.16.1 onnx==1.16.2 numpy==1.26.4 protobuf==3.20.3
fi
# tf2onnx walks Python sets, so its graph depends on the hash seed: fixed here (and so not -I, which ignores it)
PYTHONHASHSEED=0 "$venv/bin/python" -P -m tf2onnx.convert --tflite "$dir/plants.tflite" --output "$dir/iris9-raw.onnx" --opset 15 > "$dir/convert.log" 2>&1 \
  || { tail -30 "$dir/convert.log" >&2; exit 1; }
"$venv/bin/python" -I "$(dirname "$0")/iris-tidy.py" "$dir/iris9-raw.onnx" "$dir/iris9.onnx"
sum=$(sha256sum "$dir/iris9.onnx" | cut -d' ' -f1)
size=$(wc -c < "$dir/iris9.onnx")
if [ "${IRIS_PRINT:-}" = 1 ]; then echo "iris9.onnx $size bytes, SHA-256 $sum"; exit 0; fi
if [ "$sum" != "$onnx_sum" ]; then rm -f "$dir/iris9.onnx"; echo "iris9.onnx isn't the pinned file ($sum)" >&2; exit 1; fi
echo "Iris 9 ready in $dir"
