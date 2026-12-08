#!/usr/bin/env python3
"""Checks dist/index.html: the inline script parses (node --check) and every
English UI string has a Spanish entry in the ES dictionary.

Usage: python3 scripts/check_ui.py
"""
import os
import re
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
html = open(os.path.join(ROOT, "dist", "index.html"), encoding="utf-8").read()
errors = []

# 1. The inline script must parse.
script = re.search(r"<script>(.*)</script>", html, re.S).group(1)
with tempfile.NamedTemporaryFile("w", suffix=".js", delete=False, encoding="utf-8") as f:
    f.write(script)
res = subprocess.run(["node", "--check", f.name], capture_output=True, text=True)
os.unlink(f.name)
if res.returncode:
    errors.append("script does not parse:\n" + res.stderr)

# 2. Every translatable string needs a Spanish entry.
es_block = re.search(r"const ES = \{(.*?)\n\};", script, re.S).group(1)
es_keys = set(re.findall(r'^\s*"((?:[^"\\]|\\.)*)":', es_block, re.M))
markup = html.split("<script>")[0]
used = set(re.findall(r'\btr\("((?:[^"\\]|\\.)*)"', script))
used |= set(re.findall(r'(?:title|placeholder|aria-label)="([^"]*)"', markup))
used |= set(re.findall(r"data-i18n>([^<]*)<", markup))
used = {s.replace("\\'", "'") for s in used if s and s != "true"}
for s in sorted(used - es_keys):
    errors.append(f"missing Spanish translation: {s!r}")

if errors:
    print("\n".join(errors))
    sys.exit(1)
print(f"ok: script parses, {len(used)} UI strings translated")
