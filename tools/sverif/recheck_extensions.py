"""Recompute supplementary references without rewriting the generated table."""
import runpy
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
GENERATOR = runpy.run_path(str(ROOT / "tools/sverif/fresh_points.py"), run_name="sverif_recheck")
TABLE = (ROOT / "tests/sverif/generated/fresh_points.tsv").read_text().splitlines()

with GENERATOR["mp"].workdps(50):
    for single in (False, True):
        precision = "f32" if single else "f64"
        regenerated = [
            (precision + "\t" + row).split("\t")
            for row in GENERATOR["extras"](single=single)
        ]
        names = {row[1] for row in regenerated}
        saved = [
            line.split("\t") for line in TABLE
            if line.startswith(precision + "\t") and line.split("\t")[1] in names
        ]
        assert Counter(tuple(row[:9]) for row in regenerated) == Counter(
            tuple(row[:9]) for row in saved
        ), "supplementary input coverage changed"
        previous = {tuple(row[:9]): row for row in saved}
        changed = Counter()
        for row in regenerated:
            old = previous[tuple(row[:9])]
            # Include rounded references, 50-digit references and condition scales.
            assert row[:13] == old[:13], (precision, row[1], "reference or scale changed")
            for column, (new_value, old_value) in enumerate(zip(row, old, strict=True)):
                if new_value != old_value:
                    changed[column] += 1
            if row[13] != old[13]:
                print(precision, row[1], "arguments", row[2:6], "order/part", row[6:8],
                      "saved k", old[13], "regenerated k", row[13])
        assert set(changed) <= {13, 14, 15}, "unexpected column difference"
        print(precision, len(regenerated), "references and scales match exactly;",
              "changed columns", dict(changed))
