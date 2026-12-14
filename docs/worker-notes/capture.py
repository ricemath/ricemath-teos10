"""Run the example test and save the printed results as outputs.json."""
import json, re, subprocess
r = subprocess.run(["cargo", "test", "--offline", "--test", "doc_examples", "readme_examples"], capture_output=True, text=True)
t = r.stdout + r.stderr
m = re.search(r"panicked at [^\n]*\n(@@.*?)\nnote:", t, re.S)
out = {}
for part in re.split(r"^@@", m.group(1) + "\n", flags=re.M)[1:]:
    k, v = part.split("\n", 1)
    out[k] = v.rstrip("\n") + "\n"
json.dump(out, open("docs/worker-notes/outputs.json", "w"))
print(len(out))
