#!/usr/bin/env python3

# Largely modified from: https://theyordanos.github.io/articles/minimal_blog.html

import html, re, subprocess
from pathlib import Path
from dataclasses import dataclass

@dataclass
class BlogPost:
    title:    str
    date:     str
    groups:   list[str]
    meta:     dict[str, str]
    dst_path: Path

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

def process_markdown(template: Path, src_path: Path, dst_path: Path, options: list[str]):
    # Get meta data from source 
    meta = front_matter(src_path.read_text(encoding="utf-8"))
    if meta.get("draft","").lower() == "true":
        None
    # Process into html
    args = ["pandoc", str(src_path), *options, "-o", str(dst_path)]
    subprocess.run(args, check=True)
    # Get required metadata
    title  = meta.get("title", dst_path.stem)
    date   = meta.get("date", "")
    groups = []
    for g in meta.get("groups", "").split(","):
        gs = g.strip()
        if gs:
            groups.append(gs.upper())
    post = BlogPost(title = title, date = date, groups = groups, meta = meta, dst_path =  dst_path)
    # Embed inner html into template
    head = f"<h2>{date} {title}</h2>"
    inner = dst_path.read_text(encoding="utf-8")
    page = template.read_text(encoding="utf-8")
    page = re.sub(
        r"(<!-- MAIN:START -->).*(<!-- MAIN:END -->)",
        lambda m: f"{m[1]}\n{head}\n{inner}\n\t\t{m[2]}", 
        page, 
        flags=re.S
    )
    dst_path.write_text(page, encoding = "utf-8")
    return post

def build(index: Path, template: Path, gtemplate: Path, build_dir: Path, prefix: Path, markdown_dir: Path, html_dir: Path, group_dir: Path, options: list[str]):
    data = []
    output_dir = Path(build_dir, html_dir)
    output_dir.mkdir(exist_ok = True, parents = True)
    for src_path in markdown_dir.glob("*.md"):
        dst_path = Path(output_dir, f"{src_path.stem}.html")
        new = process_markdown(template, src_path, dst_path, options)
        if new is not None:
            data.append(new)
    # Sort
    data = sorted(data, key = lambda x: x.date, reverse = True)
    # All groups
    by_groups = {}
    for post in data:
        for g in post.groups:
            if g not in by_groups:
                by_groups[g] = []
            by_groups[g].append(post)
    # Create list items
    items = []
    for post in data:
        path  = str(Path(prefix, html_dir, post.dst_path.name))
        items.append(f"<li>{post.date} <a href=\"/{path}\">{html.escape(post.title)}</a></li>")
    items = "\n".join(items)
    # Create group items
    group_items = []
    output_dir = Path(build_dir, group_dir)
    output_dir.mkdir(exist_ok = True, parents = True)
    for group in by_groups:
        filename = f"{group}.html"
        path = str(Path(prefix, group_dir, filename))
        group_items.append(f"<li><a href=\"/{path}\">{group} ({len(by_groups[group])})</a></li>")
        dst_path = Path(output_dir, filename)
        gg_items = []
        for post in by_groups[group]:
            path  = str(Path(prefix, html_dir, post.dst_path.name))
            gg_items.append(f"<li>{post.date} <a href=\"/{path}\">{html.escape(post.title)}</a></li>")
        gg_items = "\n".join(gg_items)
        gpage = gtemplate.read_text(encoding="utf-8")
        gpage = re.sub(
            r"(<!-- ARTICLES:START -->).*(<!-- ARTICLES:END -->)",
            lambda m: f"{m[1]}\n{gg_items}\n\t\t{m[2]}", 
            gpage, 
            flags=re.S
        )
        gpage = re.sub(
            r"(<!-- GROUPNAME:START -->).*(<!-- GROUPNAME:END -->)",
            lambda m: f"{m[1]}{group}{m[2]}", 
            gpage, 
            flags=re.S
        )
        dst_path.write_text(gpage, encoding = "utf-8")
    group_items = "\n".join(group_items)
    # Make new index
    page = index.read_text(encoding="utf-8")
    page = re.sub(
        r"(<!-- ARTICLES:START -->).*(<!-- ARTICLES:END -->)",
        lambda m: f"{m[1]}\n{items}\n\t\t{m[2]}", 
        page, 
        flags=re.S
    )
    page = re.sub(
        r"(<!-- GROUPS:START -->).*(<!-- GROUPS:END -->)",
        lambda m: f"{m[1]}\n{group_items}\n\t\t{m[2]}", 
        page, 
        flags=re.S
    )
    index_dst = Path(build_dir, "index.html")
    index_dst.write_text(page, encoding = "utf-8")

def main():
    # Relative to where the script is being run
    index        = Path("blog_src/index.html")
    template     = Path("blog_src/template.html")
    gtemplate    = Path("blog_src/group.html")
    markdown_dir = Path("blog_src/articles_md")
    build_dir    = Path("build/blog")
    # prefix isn't used directly, purely for pathing in the <a> tags
    prefix       = Path("blog")
    # html_dir and group_dir is created INSIDE build_dir
    html_dir     = Path("posts")
    group_dir    = Path("group")
    # pandoc options for converting markdown to html
    options      = ["--css", "https://latex.vercel.app/style.css"] 
    # BUILD
    build(index, template, gtemplate, build_dir, prefix, markdown_dir, html_dir, group_dir, options)

if __name__ == "__main__":
    main()
