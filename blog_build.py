#!/usr/bin/env python3

# Modified from: https://theyordanos.github.io/articles/minimal_blog.html

import html, re, subprocess
from pathlib import Path

def front_matter(text):
    m = re.match(r"---\n(.*?)\n---", text, re.S)
    lines = m.group(1).splitlines() if m else []
    d = {}
    for line in lines:
        if ":" not in line:
            continue
        k,v = line.split(":", 1)
        d[k.strip()] =  v.strip().strip("\"'")
    return d

def process_markdown(src_path: Path, dst_path: Path, options: list[str]):
    meta = front_matter(src_path.read_text(encoding="utf-8"))
    if meta.get("draft") == "true":
        None
    args = ["pandoc", str(src_path), *options, "-o", str(dst_path)]
    subprocess.run(args, check=True)
    return {"meta": meta, "src":  src_path, "dst": dst_path}

def build(index: Path, build_dir: Path, prefix: Path, markdown_dir: Path, html_dir: Path, options: list[str]):
    data = []
    output_dir = Path(build_dir, prefix, html_dir)
    output_dir.mkdir(exist_ok = True, parents = True)
    for src_path in markdown_dir.glob("*.md"):
        dst_path = Path(output_dir, f"{src_path.stem}.html")
        new = process_markdown(src_path, dst_path, options)
        if new is not None:
            data.append(new)
    # Sort
    data = sorted(data, key = lambda x: x["meta"].get("date", ""), reverse = True)
    # Create list items
    items = []
    for post in data:
        date  = post["meta"].get("date", "")
        title = post["meta"].get("title", post["src"].stem)
        path  = str(Path(prefix, html_dir, post["dst"].name))
        print(path)
        items.append(f"<li>{date} <a href=\"/{path}\">{html.escape(title)}</a></li>")
    items = "\n".join(items)
    # Make new index
    page = index.read_text(encoding="utf-8")
    page = re.sub(
        r"(<!-- ARTICLES:START -->).*(<!-- ARTICLES:END -->)",
        lambda m: f"{m[1]}\n{items}\n\t\t{m[2]}", 
        page, 
        flags=re.S
    )
    index_dst = Path(build_dir, prefix, "index.html")
    index_dst.write_text(page, encoding = "utf-8")

def main():
    index        = Path("blog/index.html")
    build_dir    = Path("build")
    prefix       = Path("blog")
    markdown_dir = Path("blog/articles_md")
    html_dir     = Path("posts")
    options      = ["--standalone", "--css", "https://latex.vercel.app/style.css"] 
    build(index, build_dir, prefix, markdown_dir, html_dir, options)

if __name__ == "__main__":
    main()
