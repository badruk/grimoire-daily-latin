#!/usr/bin/env python3
"""Check that every Latin passage stands word for word in the Perseus texts.

Usage: tools/verify.py DIR, DIR being a checkout of PerseusDL/canonical-latinLit.
Case, punctuation and u/v, i/j are not compared. Prints where each was found.
"""
import glob
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def words(s):
    s = re.sub(r"[^\W\d_]+", lambda m: m[0].lower().replace("v", "u").replace("j", "i"), s)
    return re.findall(r"[^\W\d_]+", s)


def corpus(author, base):
    for f in sorted(glob.glob(f"{base}/data/{author}/*/*-lat*.xml")):
        s = Path(f).read_text(encoding="utf-8", errors="replace")
        s = re.sub(r"<teiHeader.*?</teiHeader>|<\?.*?\?>", "", s, flags=re.S)
        s = re.sub(r"<(note|bibl|head|del|sic)\b[^>]*/>", "", s)
        s = re.sub(r"<(note|bibl|head|del|sic)\b.*?</\1>", " ", s, flags=re.S)
        ws, at, where = [], [], {}
        for tag, name, attrs, text in re.findall(r"(<(/?\w+)([^>]*)>)|([^<]+)".replace("(<(", "(<("), s):
            if tag:
                n = re.search(r'\bn="([^"]*)"', attrs)
                kind = re.search(r'\b(?:subtype|unit)="([^"]*)"', attrs)
                if n and name in ("div", "milestone", "l"):
                    where = {k: v for k, v in where.items() if k != "l" or name == "l"}
                    where[kind[1] if kind else name] = n[1]
                continue
            for w in words(text):
                ws.append(w)
                at.append(dict(where))
        yield Path(f).name, ws, at


def main(base):
    bad = 0
    books = {}
    for name in ("prosa", "poesia"):
        for p in re.split(r"^#", (ROOT / f"data/{name}.txt").read_text(encoding="utf-8"), flags=re.M)[1:]:
            head, *lines = p.split("\n")
            author, cite = head.split("|")
            want = words(" ".join(l[1:] for l in lines if l.startswith("q")))
            if author not in books:
                books[author] = [(f, " " + " ".join(ws) + " ", at) for f, ws, at in corpus(author, base)]
            for f, text, at in books[author]:
                i = text.find(" " + " ".join(want) + " ")
                if i >= 0:
                    print("ok ", cite, "|", f, at[text.count(" ", 0, i)])
                    break
            else:
                bad += 1
                print("NOT FOUND", cite, "|", " ".join(want)[:80])
    print(bad, "not found")
    return bad > 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
