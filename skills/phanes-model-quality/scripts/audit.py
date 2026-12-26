"""Compare local Phanes catalog geometry. No saved scene is edited."""
import argparse
import collections
import json
import sys
from http.client import HTTPConnection
from urllib.parse import urlsplit


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("editor")
    ap.add_argument("--piece")
    ap.add_argument("--budget", type=int, default=32)
    args = ap.parse_args()
    url = urlsplit(args.editor)
    if (url.scheme != "http" or url.hostname not in ("127.0.0.1", "localhost", "::1")
            or not url.port or url.path not in ("", "/") or url.username
            or url.password or url.query or url.fragment):
        ap.error("Supply a local editor URL with port")
    if args.budget < 1:
        ap.error("Budget must be positive")

    def fetch(path, payload=None):
        conn = HTTPConnection(url.hostname, url.port, timeout=5)
        try:
            body = json.dumps(payload) if payload else None
            conn.request("POST" if payload else "GET", path, body,
                         {"Content-Type": "application/json", "X-Speedrun-Maker": "1"})
            response = conn.getresponse()
            if response.status != 200:
                raise ValueError(f"{path} returned HTTP {response.status}")
            return json.loads(response.read(2000000))
        finally:
            conn.close()

    catalog = fetch("/api/modules")
    names = catalog["pieces"]
    if args.piece and args.piece not in names:
        ap.error("Choose from " + ", ".join(names))
    groups = collections.defaultdict(lambda: collections.defaultdict(list))
    peaks = collections.Counter()
    over = []
    for style in catalog["styles"]:
        pages = [names.index(args.piece)//9] if args.piece else range((len(names)+8)//9)
        for page in pages:
            rows = fetch("/api/module-sheet", {"style": style, "page": page})
            if [r["piece"] for r in rows] != names[page*9:page*9+9]:
                raise ValueError("Catalog and sheet disagree")
            for row in rows:
                name, parts = row["piece"], row["parts"]
                if args.piece and name != args.piece:
                    continue
                if not parts:
                    raise ValueError("Empty module " + name)
                geometry = tuple(sorted((p["shape"], *(round(v, 5) for k in ("p","s","r")
                                                      for v in p[k])) for p in parts))
                groups[name][geometry].append(style)
                peaks[name] = max(peaks[name], len(parts))
                if len(parts) > args.budget:
                    over.append((style, name, len(parts)))
    for name, shapes in groups.items():
        print(f"{name:10} {len(shapes):2} geometries, peak {peaks[name]:2} parts")
        if args.piece:
            for styles in shapes.values():
                print("  " + ", ".join(styles))
    print(f"{len(over)} over {args.budget} parts")
    for item in over[:12]:
        print(*item)
    return int(bool(over))


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, KeyError) as exc:
        sys.exit(f"Audit failed: {exc}")
