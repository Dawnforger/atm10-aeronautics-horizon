#!/usr/bin/env python3
"""Give the lights the outline of their models: block_shapes.py [<mod folder>] [<vanilla assets folder>]

Every light built on the stone template had stone's full cube: a candle holder or a wall lantern was as solid as a wall.
This writes `shapes` into `data/mcwlights/horizon/block/*.json`, one box per state around the elements of the models the
blockstate shows. Run it after the models are written (they can be anybody's: a pack's own models get their own boxes).
Models with a parent in another namespace are read from the vanilla assets folder when it is given.
"""
from __future__ import annotations

import itertools
import json
import math
import sys
from pathlib import Path

NS = "mcwlights"


def read(path: Path) -> dict | None:
    return json.loads(path.read_text(encoding="utf-8")) if path.is_file() else None


def elements(assets: list[Path], model: str | None) -> list[dict]:
    """The model's own elements, or its nearest parent's."""
    while model:
        ns, _, path = model.rpartition(":")
        data = next((d for root in assets if (d := read(root / (ns or "minecraft") / "models" / f"{path}.json"))), None)
        if data is None:
            return []
        if "elements" in data:
            return data["elements"]
        model = data.get("parent")
    return []


def corners(element: dict) -> list[tuple[float, ...]]:
    """The corners of an element, turned as its `rotation` says."""
    points = list(itertools.product(*zip(element["from"], element["to"])))
    turn = element.get("rotation") or {}
    if not turn.get("angle"):
        return points
    axis = "xyz".index(turn["axis"])
    u, v = [(1, 2), (2, 0), (0, 1)][axis]
    sin, cos = math.sin(math.radians(turn["angle"])), math.cos(math.radians(turn["angle"]))
    grow = 1 / cos if turn.get("rescale") else 1
    out = []
    for point in points:
        p, o = list(point), turn["origin"]
        du, dv = (p[u] - o[u]) * grow, (p[v] - o[v]) * grow
        p[u], p[v] = o[u] + du * cos - dv * sin, o[v] + du * sin + dv * cos
        out.append(tuple(p))
    return out


def box(assets: list[Path], models: list[dict]) -> list[float] | None:
    """One box around all the models, each turned as the blockstate turns it."""
    points = []
    for model in models:
        for x, y, z in (c for e in elements(assets, model["model"]) for c in corners(e)):
            for _ in range(model.get("x", 0) // 90):
                y, z = z, 16 - y
            for _ in range(model.get("y", 0) // 90):
                x, z = 16 - z, x
            points.append((x, y, z))
    if not points:
        return None
    low = [max(0.0, round(min(p[i] for p in points) / 16, 4)) for i in range(3)]
    high = [min(1.0, round(max(p[i] for p in points) / 16, 4)) for i in range(3)]
    return low + high


def holds(when: dict, state: dict) -> bool:
    if "OR" in when:
        return any(holds(w, state) for w in when["OR"])
    if "AND" in when:
        return all(holds(w, state) for w in when["AND"])
    return all(state.get(k) in str(v).lower().split("|") for k, v in when.items())


def shown(blockstate: dict, state: dict) -> list[dict]:
    """The models a state shows; of a random choice the first."""
    first = lambda apply: apply[0] if isinstance(apply, list) else apply
    if "multipart" in blockstate:
        return [first(part["apply"]) for part in blockstate["multipart"] if holds(part.get("when", {}), state)]
    for key, apply in blockstate["variants"].items():
        if all(state.get(k) == v for k, _, v in (pair.partition("=") for pair in key.split(",") if pair)):
            return [first(apply)]
    return []


def shapes(assets: list[Path], spec: dict, blockstate: dict) -> dict | None:
    """The table of `shapes`, keyed by the properties that change the box."""
    values = {k: p.get("values", ["true", "false"]) for k, p in spec["state_properties"].items()}
    boxes = {}
    for choice in itertools.product(*values.values()):
        boxes[choice] = box(assets, shown(blockstate, dict(zip(values, choice))))
    if None in boxes.values():
        return None
    names = list(values)
    matter = [
        i for i in range(len(names))
        if any(boxes[c] != boxes[c[:i] + (other,) + c[i + 1:]] for c in boxes for other in values[names[i]])
    ]
    default = boxes[tuple(str(spec["default_state"][n]) for n in names)]
    if not matter:
        return {"default": [default]}
    table = {",".join(c[i] for i in matter): [b] for c, b in boxes.items() if b != default}
    return {"properties": [names[i] for i in matter], "values": table, "default": [default]}


def main() -> None:
    mod = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parent.parent / "mod"
    assets = [mod / "assets", *map(Path, sys.argv[2:])]
    done, without = 0, []
    for path in sorted((mod / "data" / NS / "horizon" / "block").glob("*.json")):
        spec = read(path)
        if spec["template"] != "minecraft:stone":
            continue  # lanterns, chains and slabs have their template's
        table = shapes(assets, spec, read(mod / "assets" / NS / "blockstates" / path.name))
        if table is None:
            without.append(path.stem)
            continue
        out = {}
        for key, value in spec.items():
            if key != "shapes":
                out[key] = value
            if key == "properties":
                out["shapes"] = table
        path.write_text(json.dumps(out, indent=2) + "\n", encoding="utf-8")
        done += 1
    print(f"{done} lights have their model's outline" + (f"; no elements found for {without}" if without else ""))


if __name__ == "__main__":
    main()
