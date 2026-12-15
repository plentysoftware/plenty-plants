#!/bin/sh
# The plant identifier on the phone (Iris 9 by Bruno Paiva, CC BY 4.0, https://huggingface.co/brunopaiva15/iris):
# fetches its three files at a pinned revision, checks each against its SHA-256, turns the TensorFlow Lite model into
# ONNX with our own small converter (tools/iris-onnx.py: the same bytes every time) for Plenty Core's plenty-ml (rten),
# and checks the ONNX file against its pin too (crates/plants/src/identify.rs, IRIS9_ONNX_SHA256). Nothing here is
# ever committed: the files are 9 MB.
# Usage: tools/iris-model.sh <folder>      (IRIS_PRINT=1 prints the ONNX file's SHA-256 instead of checking it;
#        IRIS_PYTHON names the Python to use, 3.12 or newer; IRIS_VENV where its tools go)
set -eu
dir="${1:?the folder to put the model in}"
mkdir -p "$dir"
rev=0d5bd2131f62c7ccbb2af2dbf772e391397ab8b7
base="https://huggingface.co/brunopaiva15/iris/resolve/$rev"
onnx_sum=03ad1bdd0c4e249ea9026ae1bacd8d34f534cfcc59c1ba33cc5005410cb44b17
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
  "${IRIS_PYTHON:-python3}" -m venv "$venv"
  "$venv/bin/pip" -q install tflite==2.18.0 flatbuffers==26.12.11 onnx==1.23.2 protobuf==7.37.0 numpy==2.5.5 ml_dtypes==0.7.0
fi
"$venv/bin/python" -I "$(dirname "$0")/iris-onnx.py" "$dir/plants.tflite" "$dir/iris9.onnx"
sum=$(sha256sum "$dir/iris9.onnx" | cut -d' ' -f1)
size=$(wc -c < "$dir/iris9.onnx")
if [ "${IRIS_PRINT:-}" = 1 ]; then echo "iris9.onnx $size bytes, SHA-256 $sum"; exit 0; fi
if [ "$sum" != "$onnx_sum" ]; then rm -f "$dir/iris9.onnx"; echo "iris9.onnx isn't the pinned file ($sum)" >&2; exit 1; fi
echo "Iris 9 ready in $dir"
