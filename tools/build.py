import os
import re
import shutil
import subprocess
from pathlib import Path

ROOT_PAGE     = "root"
ASSETS_DIR    = "assets"
BUILD_DIR     = "build"
QUICKNAV_FILE = "quicknav"
PAGES_ROOT    = "pages"
SKELETON_SRC  = "skeleton.html"
SKELETON_DST  = "template.html"
MAIN_STR      = "<!-- MAIN -->"
NAVBAR_STR    = "<!-- NAVBAR -->"
ABSTRACT_STR  = "<!-- ABSTRACT -->"
HEAD_STR      = "<!-- HEAD -->"

def get_template():
    with open(SKELETON_DST, "r") as f:
        template = f.read()
    return template

def build_skeleton():
    # Inner function
    def create_navpoint(path, label):
        return f"<th><a href=\"{path}\">{label}</a></th>"
    # Do the stuff
    print("Building template from skeleton")
    quicknav = []
    for prefix in os.listdir(PAGES_ROOT):
        if prefix == ROOT_PAGE:
            print(" - skipping root page")
            continue
        cdir = os.path.join(PAGES_ROOT, prefix)
        if not os.path.isdir(cdir):
            continue
        qn_path = os.path.join(cdir, QUICKNAV_FILE)
        if not os.path.isfile(qn_path):
            print(f" - no quicknav for {prefix}: skipping")
            continue
        with open(qn_path, "r") as f:
            label = f.read().replace("\n","")
        print(f" - adding /{prefix} with label: {label}")
        np = create_navpoint(f"/{prefix}", label)
        quicknav.append(np)
    # Get replace text
    quicknav = "\n".join(quicknav)
    quicknav = f"{NAVBAR_STR}\n{quicknav}"
    # Read skeleton
    with open(SKELETON_SRC, "r") as f:
        skeleton = f.read()
    if NAVBAR_STR not in skeleton:
        print(f" - navbar replace string not found in skeleton source. Expected: {NAVBAR_STR}")
    skeleton = skeleton.replace(NAVBAR_STR, quicknav)
    with open(SKELETON_DST, "w") as f:
        f.write(skeleton)
    print("Finished building template")

def build_md(md_path):
    out = subprocess.run(["pandoc", md_path, "-f", "markdown", "-t", "html", "--ascii"], capture_output = True)
    return out.stdout.decode(encoding="utf-8")

def build_md_dir(src_dir, dst_dir):
    # Inner constants
    OUTPUT_FILE   = "index.html"
    MD_DIR        = "markdown"
    MAIN_FILE     = "main.md"
    ABSTRACT_FILE = "abstract.md"
    # Get the directory
    root = os.path.join(src_dir, MD_DIR)
    if not os.path.isdir(root):
        print(f" - not a markdown build directory: {src_dir}")
        return False
    # Get the template html
    template = get_template()
    # Get the main content
    main_path = os.path.join(root, MAIN_FILE)
    if os.path.isfile(main_path):
        main_text = build_md(main_path)
        main_text = f"{MAIN_STR}\n{main_text}"
        template = template.replace(MAIN_STR, main_text)
    # Get the abstract content
    abstract_path = os.path.join(root, ABSTRACT_FILE)
    if os.path.isfile(abstract_path):
        abstract_text = build_md(abstract_path)
        abstract_text = f"{ABSTRACT_STR}\n{abstract_text}"
        template = template.replace(ABSTRACT_STR, abstract_text)
    # Write the output
    if not os.path.isdir(dst_dir):
        print(f"Destination not a directory: {dst_dir}")
        return False
    with open(os.path.join(dst_dir, OUTPUT_FILE), "w") as f:
        f.write(template)
    return True

def build_blog_dir(src_dir, dst_dir):
    ROOT_FILE      = "index.html"
    BLOG_DIR       = "blog"
    ARTICLES_DIR   = "articles"
    GROUPS_DIR     = "tag"
    POST_TEMPLATE  = "post.html"
    ROOT_TEMPLATE  = "root.html"
    GROUP_TEMPLATE = "group.html"
    HEAD_EXTRA     = "head.html"
    BYDATE_STR     = "<!-- BYDATE -->"
    BYTAG_STR      = "<!-- BYTAG -->"
    # Inner functions
    def get_post(title, date, text):
        PTITLE_STR = "<!-- POSTTITLE -->"
        PDATE_STR  = "<!-- POSTDATE -->"
        PMAIN_STR  = "<!-- POSTMAIN -->"
        template_path = os.path.join(src_dir, BLOG_DIR, POST_TEMPLATE)
        with open(template_path, "r") as f:
            post = f.read()
        post = post.replace(PTITLE_STR, title)
        post = post.replace(PDATE_STR, date)
        post = post.replace(PMAIN_STR, text)
        # Get extra content
        head_extra = ""
        head_path  = os.path.join(src_dir, HEAD_EXTRA)
        if os.path.isfile(head_path):
            with open(head_path, "r") as f:
                head_extra = f"{head_extra}{f.read()}"
        # Get full template
        template = get_template()
        template = template.replace(MAIN_STR, f"{MAIN_STR}\n{post}")
        template = template.replace(HEAD_STR, f"{HEAD_STR}\n{head_extra}")
        return template

    def get_group(name, entries):
        TAGENTRY_STR = "<!-- BLOGENTRIES -->"
        TAGNAME_STR  = "<!-- TAGNAME -->"
        template_path = os.path.join(src_dir, BLOG_DIR, GROUP_TEMPLATE)
        with open(template_path, "r") as f:
            post = f.read()
        post = post.replace(TAGNAME_STR, name)
        post = post.replace(TAGENTRY_STR,  entries)
        # Get extra content
        head_extra = ""
        head_path  = os.path.join(src_dir, HEAD_EXTRA)
        if os.path.isfile(head_path):
            with open(head_path, "r") as f:
                head_extra = f"{head_extra}{f.read()}"
        # Get full template
        template = get_template()
        template = template.replace(MAIN_STR, f"{MAIN_STR}\n{post}")
        template = template.replace(HEAD_STR, f"{HEAD_STR}\n{head_extra}")
        return template


    def get_meta(path):
        with open(path, "r") as f:
            text = f.read()
        m = re.match(r"---\n(.*?)\n---", text, re.S)
        lines = m.group(1).splitlines() if m else []
        d = {}
        for line in lines:
            if ":" not in line:
                continue
            k,v = line.split(":", 1)
            d[k.strip()] = v.strip().strip("\"'")
        if "date" not in d:
            d["date"] = ""
        if "title" not in d:
            d["title"] = Path(path).stem
        if "groups" not in d:
            d["groups"] = []
        else:
            gout = []
            groups = d["groups"]
            for g in groups.split(","):
                gs = g.strip().upper()
                if gs:
                    gout.append(gs)
            d["groups"] = gout
        return d
    # Check dir
    root_dir = os.path.join(src_dir, BLOG_DIR)
    if not os.path.isdir(root_dir):
        print(f" - not a blog build directory: {src_dir}")
        return False
    # Setup directories
    group_dir    = os.path.join(dst_dir, GROUPS_DIR)
    articles_dir = os.path.join(dst_dir, ARTICLES_DIR)
    os.makedirs(group_dir, exist_ok = True)
    os.makedirs(articles_dir, exist_ok = True)
    # Parse all articles
    articles_by_date  = []
    articles_by_group = {}
    src_articles_dir = os.path.join(root_dir, ARTICLES_DIR)
    for c_file in os.listdir(src_articles_dir):
        c_path = os.path.join(src_articles_dir, c_file)
        o_file = f"{Path(c_path).stem}.html"
        meta  = get_meta(c_path)
        text  = build_md(c_path)
        date   = meta["date"]
        title  = meta["title"]
        groups = meta["groups"]
        href  = f"/{Path(src_dir).stem}/{ARTICLES_DIR}/{o_file}"
        articles_by_date.append((date, title, href))
        for g in groups:
            if g not in articles_by_group:
                articles_by_group[g] = []
            articles_by_group[g].append((date, title, href))
        # Write output txt
        post = get_post(title, date, text)
        with open(os.path.join(articles_dir, o_file), "w") as f:
            f.write(post)
    # Sort articles
    articles_by_date = sorted(articles_by_date, key = lambda x: x[0], reverse = True)
    for k, v in articles_by_group.items():
        articles_by_group[k] = sorted(v, key = lambda x: x[0], reverse = True)
    # Create group files
    groups = []
    for group, articles in articles_by_group.items():
        o_file = f"{group}.html"
        posts = []
        for (date, title, href) in articles:
            li = f"<li>{date} <a href=\"{href}\">{title}</a></li>"
            posts.append(li)
        posts = "\n".join(posts)
        entries = f"<ul>\n{posts}\n</ul>"
        post = get_group(group, entries)
        with open(os.path.join(group_dir, o_file), "w") as f:
            f.write(post)
        # Get output info
        href  = f"/{Path(src_dir).stem}/{GROUPS_DIR}/{o_file}"
        count = len(articles)
        groups.append((group, count, href))
    # Create blog index
    with open(os.path.join(src_dir, BLOG_DIR, ROOT_TEMPLATE), "r") as f:
        root = f.read()
    posts = []
    for (date, title, href) in articles_by_date:
        li = f"<li>{date} <a href=\"{href}\">{title}</a></li>"
        posts.append(li)
    date_entries = "\n".join(posts)
    date_entries = f"<ul>\n{date_entries}\n</ul>"
    root = root.replace(BYDATE_STR, date_entries)
    tags = []
    for (group, count, href) in groups:
        li = f"<li><a href=\"{href}\">{group} ({count})</a></li>"
        tags.append(li)
    tag_entries = "\n".join(tags)
    tag_entries = f"<ul>\n{tag_entries}\n</ul>"
    root = root.replace(BYTAG_STR, tag_entries)
    # Create final index
    head_extra = ""
    head_path  = os.path.join(src_dir, HEAD_EXTRA)
    if os.path.isfile(head_path):
        with open(head_path, "r") as f:
            head_extra = f"{head_extra}{f.read()}"
    template = get_template()
    template = template.replace(MAIN_STR, f"{MAIN_STR}\n{root}")
    template = template.replace(HEAD_STR, f"{HEAD_STR}\n{head_extra}")
    with open(os.path.join(dst_dir, ROOT_FILE), "w") as f:
        f.write(template)
    return True

def build_elm_dir(src_dir, dst_dir):
    OUTPUT_HTML = "index.html"
    ELM_DIR     = "elm"
    OUTPUT_FILE = "main.js"
    MAIN_FILE   = "src/Main.elm"
    BODY_EXTRA  = "body.html"
    HEAD_EXTRA  = "head.html"
    # Check dir
    root_dir = os.path.join(src_dir, ELM_DIR)
    if not os.path.isdir(root_dir):
        print(f" - not an elm build directory: {src_dir}")
        return False
    # Build elm app
    subprocess.run(["elm", "make", MAIN_FILE, f"--output={OUTPUT_FILE}"], cwd=root_dir)
    # Get template
    template = get_template()
    # Get replacement text
    head_text = f"<script src=\"{OUTPUT_FILE}\"></script>"
    head_path = os.path.join(src_dir, HEAD_EXTRA)
    if os.path.isfile(head_path):
        with open(head_path, "r") as f:
            head_text = f"{head_text}{f.read()}"
    template = template.replace(HEAD_STR, f"{HEAD_STR}\n{head_text}")
    body_text = "<div id=\"elmRoot\"></div><script>var app = Elm.Main.init({node: document.getElementById('elmRoot')});</script>"
    body_path = os.path.join(src_dir, BODY_EXTRA)
    if os.path.isfile(body_path):
        with open(body_path, "r") as f:
            body_text = f"{body_text}{f.read()}"
    template = template.replace(MAIN_STR, f"{MAIN_STR}\n{body_text}")
    # Write output files
    with open(os.path.join(dst_dir, OUTPUT_HTML), "w") as f:
        f.write(template)
    shutil.move(os.path.join(root_dir, OUTPUT_FILE), os.path.join(dst_dir, OUTPUT_FILE))
    return True

def build_rust_dir(src_dir, dst_dir):
    OUTPUT_FILE = "index.html"
    OUTPUT_DIR  = "dist"
    APP_DIR     = "rust/app"
    BODY_EXTRA  = "body.html"
    HEAD_EXTRA  = "head.html"
    root_dir = os.path.join(src_dir, APP_DIR)
    if not os.path.isdir(root_dir):
        print(f" - not a rust build directory: {src_dir}")
        return False
    # Get template
    template = get_template()
    # Get replacement text
    head_text = f""
    head_path = os.path.join(src_dir, HEAD_EXTRA)
    if os.path.isfile(head_path):
        with open(head_path, "r") as f:
            head_text = f"{head_text}{f.read()}"
    template = template.replace(HEAD_STR, f"{HEAD_STR}\n{head_text}")
    body_text = "<div id=\"appRoot\"></div>"
    body_path = os.path.join(src_dir, BODY_EXTRA)
    if os.path.isfile(body_path):
        with open(body_path, "r") as f:
            body_text = f"{body_text}{f.read()}"
    template = template.replace(MAIN_STR, f"{MAIN_STR}\n{body_text}")
    # Write template into directory
    inner_index_path = os.path.join(root_dir, OUTPUT_FILE)
    with open(inner_index_path, "w") as f:
        f.write(template)
    # Build rust app
    subprocess.run(["trunk", "build", "--release"], cwd = root_dir)
    # Copy build artifacts into output directory
    dist_path = os.path.join(root_dir, OUTPUT_DIR)
    for f in os.listdir(dist_path):
        path = os.path.join(dist_path, f)
        shutil.copy(path, os.path.join(dst_dir, f))
    return True


def get_build_type(src_dir):
    build_types = []
    for a in os.listdir(src_dir):
        path = os.path.join(src_dir, a)
        if not os.path.isdir(path):
            continue
        build_types.append(a)
    build_type = ",".join(build_types)
    return build_type

def main():
    is_pass = True
    build_skeleton()
    # Parse each app
    for prefix in os.listdir(PAGES_ROOT):
        print(f"Building: {prefix}")
        src_dir = os.path.join(PAGES_ROOT, prefix)
        dst_dir = os.path.join(BUILD_DIR, prefix)
        if prefix == ROOT_PAGE:
            dst_dir = BUILD_DIR
        os.makedirs(dst_dir, exist_ok = True)
        try:
            match get_build_type(src_dir):
                case "markdown":
                    is_pass &= build_md_dir(src_dir, dst_dir)
                case "elm":
                    is_pass &= build_elm_dir(src_dir, dst_dir)
                case "rust":
                    is_pass &= build_rust_dir(src_dir, dst_dir)
                case "blog":
                    is_pass &= build_blog_dir(src_dir, dst_dir)
                case "":
                    print(f" - page has no build-type")
                    is_pass &= False
                case p:
                    print(f" - page has unhandled build-type: {p}")
                    is_pass &= False
        except Exception as e:
            print(f" - error during compilation: {e}")
            is_pass &= False
    # Copy the assets across
    asset_name = os.path.basename(ASSETS_DIR)
    shutil.copytree(ASSETS_DIR, os.path.join(BUILD_DIR, asset_name), dirs_exist_ok=True)
    if not is_pass:
        import sys
        sys.exit(1)


if __name__ == "__main__":
    main()
