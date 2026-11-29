"""Derive a conservative eBird/Clements v2026 crosswalk from the approved AviList CSV."""
import argparse
import csv
import json
from collections import Counter
from pathlib import Path
from unicodedata import normalize

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("csv", type=Path)
parser.add_argument("output", type=Path)
args = parser.parse_args()

catalog_path = Path(__file__).resolve().parents[2] / "src-tauri/catalog/avilist-v2026.json"
catalog = {row["id"]: row for row in json.loads(catalog_path.read_text())}
with args.csv.open(encoding="utf-8-sig", newline="") as source:
    rows = list(csv.DictReader(source))

def normalized(name):
    return normalize("NFC", name.strip()).lower()

def names(row):
    return (normalized(row["SCIENTIFIC NAME"]),
            normalized(row["ENGLISH NAME: CLEMENTS {clementsVersion}"]))

def code(row):
    return row["SPECIES CODE CORNELL LAB"].strip()

scientific_names = Counter(names(row)[0] for row in rows)
codes = Counter(map(code, rows))
# Cornell's 2026 corrections give identical before/after species scopes
# for these genus transfers. Reed Bunting already excluded Pallas's minor
# in both versions. See the catalog README for the published evidence.
reviewed_renames = {
    ("nannus troglodytes", "2026-093", "avibase-AF700208"): "troglodytes troglodytes",
    ("schoeniclus schoeniclus", "2025-0575", "avibase-C0B97874"): "emberiza schoeniclus",
}
mapping = []
aliases = {}
for row in rows:
    scientific, common = names(row)
    cornell = code(row)
    proposal = row["PROPOSAL NUMBER"].strip()
    historical_name = reviewed_renames.get((scientific, proposal, row["AVIBASE ID"]))
    if (row["RANK"] != "species" or not scientific or not common or not cornell
            or scientific_names[scientific] != 1 or codes[cornell] != 1
            or ((proposal or row["DECISION SUMMARY"].strip()) and not historical_name)):
        continue
    species = catalog[row["AVIBASE ID"]]
    assert normalized(species["scientific"]) == scientific
    assert species["swedish"] == (row["svenska"].strip() or None)
    if historical_name:
        assert scientific_names[historical_name] == 0
        aliases[historical_name] = scientific
    mapping.append([scientific, common, species["id"], species["english"], species["swedish"]])

assert len(aliases) == len(reviewed_renames)
args.output.write_text(json.dumps(
    {"version": "AviList v2026", "aliases": aliases, "rows": sorted(mapping)},
    ensure_ascii=False, separators=(",", ":"),
) + "\n", encoding="utf-8")
print(f"{len(mapping):,} eligible species out of {len(catalog):,}")
