"""One-time edit: move the Ada link of the Languages line to docs/ada.md."""
import subprocess

OLD = ("[Ada (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/"
       "docs/pages/under-construction.md#ada)")
NEW = "[Ada](https://github.com/ricemath/ricemath-mie/blob/main/docs/ada.md)"
files = subprocess.run(
    ["grep", "-rl", "-F", OLD, "README.md", "python/README.md", "go/README.md",
     "wasm/js/README.md", "docs"], capture_output=True, text=True).stdout.split()
for name in files:
    text = open(name, encoding="utf-8").read()
    open(name, "w", encoding="utf-8").write(text.replace(OLD, NEW))
print(files)
name = "tools/check_pages.py"
text = open(name, encoding="utf-8").read()
text = text.replace('("Ada (under construction)", "docs/pages/under-construction.md#ada")',
                    '("Ada", "docs/ada.md")')
open(name, "w", encoding="utf-8").write(text)
name = "docs/pages/under-construction.md"
text = open(name, encoding="utf-8").read()
text = text.replace('<a id="ada"></a>\n\n## Ada\n\nUnder construction. Ada programs will be able '
                    'to calculate light scattering by spheres.\nUse the [C page](../c-api.md) '
                    'now.\n\n', "")
open(name, "w", encoding="utf-8").write(text)
