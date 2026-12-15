"""The plant identifier's check (GitHub Actions, model.yml): does Plenty Core's plenty-ml (rten, Rust) answer as
TensorFlow Lite does with the same Iris 9 model?

  prepare <model folder> <photos folder> <work folder>
      Frames each photo the model's own way (Pillow: the EXIF turned, the centred square, area-averaged to 448,
      bilinear to 366, the middle 320; values 0-255), keeps the decoded photo as a PNG (so Rust frames the very same
      pixels), writes the framed values as <name>.f32, adds three made-up inputs, and runs TensorFlow Lite on every
      one into tflite.json.
  compare <work folder> <rust on .f32> <rust on .png> <rust on the photos> <report.md>
      The same model, the same values: top five and scores. The same pixels: framed byte for byte? The photos as
      the phone reads them (Rust's JPEG decoder): the same top one?
"""
import json
import pathlib
import sys

import numpy as np
from PIL import Image, ImageOps


def frame(im):
    s = min(im.size)
    l, t = (im.width - s) // 2, (im.height - s) // 2
    x = im.crop((l, t, l + s, t + s))
    if x.width > 448:
        x = x.resize((448, 448), Image.BOX)
    return x.resize((366, 366), Image.BILINEAR).crop((23, 23, 343, 343))


def prepare(model_dir, photos_dir, work):
    import tensorflow as tf
    import hashlib

    model_dir, work = pathlib.Path(model_dir), pathlib.Path(work)
    work.mkdir(parents=True, exist_ok=True)
    labels = (model_dir / "labels.txt").read_text().split()
    it = tf.lite.Interpreter(model_path=str(model_dir / "plants.tflite"))
    it.allocate_tensors()
    inp, outp = it.get_input_details()[0]["index"], it.get_output_details()[0]["index"]
    out = {}

    def run(name, x, sha=""):
        (work / f"{name}.f32").write_bytes(x.astype("<f4").tobytes())
        it.set_tensor(inp, x[None])
        it.invoke()
        p = it.get_tensor(outp)[0]
        best = p.argsort()[::-1][:5]
        out[name] = {"framed_sha256": sha, "top5": [[labels[i], float(p[i])] for i in best]}

    for f in sorted(pathlib.Path(photos_dir).iterdir()):
        im = ImageOps.exif_transpose(Image.open(f)).convert("RGB")
        im.save(work / f"{f.stem}.png")
        fr = frame(im)
        run(f.stem, np.asarray(fr, np.float32), hashlib.sha256(fr.tobytes()).hexdigest())
    rng = np.random.default_rng(20261215)
    for n in range(3):
        run(f"made-up-{n}", rng.uniform(0, 255, (320, 320, 3)).astype(np.float32))
    (work / "tflite.json").write_text(json.dumps(out, indent=1))


def compare(work, rust_f32, rust_png, rust_photo, report):
    work = pathlib.Path(work)
    tfl = json.loads((work / "tflite.json").read_text())
    load = lambda p: {pathlib.Path(r["input"]).stem: r for r in json.loads(pathlib.Path(p).read_text())["results"]}
    f32, png, photo = load(rust_f32), load(rust_png), load(rust_photo)
    lines = ["# Iris 9: rten (Rust) against TensorFlow Lite", "",
             "| Input | TFLite top 1 | rten top 1 | Same top 5 | Biggest score gap | Framed the same | From the JPEG: top 1 | rten ms |",
             "|---|---|---|---|---|---|---|---|"]
    same5 = gap_max = framed_same = photo_same = 0
    photos = 0
    for name, t in tfl.items():
        r = f32[name]
        t5, r5 = [x[0] for x in t["top5"]], [x[0] for x in r["top5"]]
        tscore = dict((k, v) for k, v in t["top5"])
        gap = max(abs(tscore.get(k, 0.0) - v) for k, v in r["top5"])
        gap_max = max(gap_max, gap)
        same5 += t5 == r5
        fs = jt = "—"
        if name in png:
            photos += 1
            same = png[name]["framed_sha256"] == t["framed_sha256"]
            framed_same += same
            fs = "yes" if same else "no"
            pt = photo[name]["top5"][0][0]
            photo_same += pt == t5[0]
            jt = f"{pt} ({photo[name]['top5'][0][1]:.2f})"
        lines.append(f"| {name} | {t5[0]} ({t['top5'][0][1]:.2f}) | {r5[0]} ({r['top5'][0][1]:.2f}) | "
                     f"{'yes' if t5 == r5 else 'no'} | {gap:.5f} | {fs} | {jt} | {r['ms']} |")
    lines += ["", f"Same top five: {same5} of {len(tfl)}. Biggest score gap: {gap_max:.5f}. "
                  f"Framed byte for byte like Pillow: {framed_same} of {photos}. "
                  f"Same top one from the JPEG as the phone reads it: {photo_same} of {photos}.", ""]
    pathlib.Path(report).write_text("\n".join(lines))
    print("\n".join(lines))
    ok = same5 == len(tfl) and gap_max < 0.01 and framed_same == photos
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    {"prepare": prepare, "compare": compare}[sys.argv[1]](*sys.argv[2:])
