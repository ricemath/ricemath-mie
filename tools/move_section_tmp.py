import pathlib

p =pathlib.Path("docs/c-api.md")
t = p.read_text()
a = t.index("\n## Technical notes\n") + 1
b = t.index("## Numbers with an uncertainty\n")
c = t.index("---\n**[justanyone.com]")
p.write_text(t[:a] + t[b:c] + t[a:b] + t[c:])
