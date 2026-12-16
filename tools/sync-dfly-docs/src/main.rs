#![forbid(unsafe_code)]

use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const HOST: &str = "https://www.dragonflybsd.org";
const UA: &str = "curl/8.0";

#[derive(Clone, Debug)]
struct Page {
    mdwn: String,
    en: String,
    out: String,
    name: String,
    url: String,
    section: String,
    hash: String,
}

impl Page {
    fn url_path(&self) -> String {
        split_url(&self.url).1
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).map(String::as_str).unwrap_or("help");
    let root = PathBuf::from(
        args.iter()
            .position(|a| a == "--root")
            .and_then(|i| args.get(i + 1))
            .cloned()
            .unwrap_or_else(|| ".".to_string()),
    );

    let result = match cmd {
        "prepare" => prepare(&root),
        "fetch-images" => fetch_images(&root),
        "export" => export(&root),
        "check" => check(&root),
        "normalize" => normalize(&root, args.iter().any(|a| a == "--apply")),
        _ => {
            eprintln!(
                "用法：sync-dfly-docs <prepare|fetch-images|export|check|normalize> [--root <仓库根目录>] [--apply]"
            );
            std::process::exit(2);
        }
    };

    if let Err(e) = result {
        eprintln!("错误：{e}");
        std::process::exit(1);
    }
}

// ---------------------------------------------------------------- 数据读取

fn read_tsv(path: &Path) -> Result<Vec<Vec<String>>, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("读取 {} 失败：{e}", path.display()))?;
    let mut rows = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        rows.push(line.split('\t').map(|s| s.to_string()).collect());
    }
    Ok(rows)
}

fn load_pages(root: &Path) -> Result<Vec<Page>, String> {
    let path = root.join(".work/inventory/pages_clean.tsv");
    let rows = read_tsv(&path)?;
    let mut pages = Vec::new();
    for row in rows {
        if row.len() < 7 {
            continue;
        }
        pages.push(Page {
            mdwn: row[0].clone(),
            en: row[1].clone(),
            out: row[2].clone(),
            name: row[3].clone(),
            url: row[4].clone(),
            section: row[5].clone(),
            hash: row[6].clone(),
        });
    }
    Ok(pages)
}

// ---------------------------------------------------------------- URL 处理

fn split_url(url: &str) -> (String, String, String) {
    // 返回 (scheme_host, path, query_fragment)
    let rest = match url.find("://") {
        Some(i) => {
            let scheme = &url[..i + 3];
            &url[i + 3..]
        }
        None => url,
    };
    let host_end = rest.find(|c| c == '/' || c == '?' || c == '#').unwrap_or(rest.len());
    let scheme_host = if url.contains("://") {
        let scheme = &url[..url.find("://").unwrap() + 3];
        format!("{scheme}{}", &rest[..host_end])
    } else {
        String::new()
    };
    let tail = &rest[host_end..];
    let q = tail.find(|c| c == '?' || c == '#').unwrap_or(tail.len());
    (scheme_host, tail[..q].to_string(), tail[q..].to_string())
}

fn normalize_path(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for seg in path.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            _ => parts.push(seg),
        }
    }
    let mut out = String::from("/");
    out.push_str(&parts.join("/"));
    if path.ends_with('/') && !out.ends_with('/') {
        out.push('/');
    }
    out
}

fn resolve_url(base: &str, target: &str) -> String {
    let t = target.trim();
    if t.is_empty() {
        return base.to_string();
    }
    if t.starts_with('#') {
        return format!("{base}{t}");
    }
    if t.starts_with("mailto:") || t.starts_with("javascript:") || t.starts_with("data:") {
        return t.to_string();
    }
    if t.starts_with("//") {
        return format!("https:{t}");
    }
    if let Some(i) = t.find("://") {
        let scheme = &t[..i];
        if scheme == "http" && t.contains("leaf.dragonflybsd.org") {
            return format!("https://{}", &t[i + 3..]);
        }
        return t.to_string();
    }
    if t.starts_with('/') {
        return format!("{HOST}{t}");
    }
    let (_, base_path, _) = split_url(base);
    let dir = if base_path.ends_with('/') {
        base_path
    } else {
        match base_path.rfind('/') {
            Some(i) => base_path[..=i].to_string(),
            None => "/".to_string(),
        }
    };
    let joined = format!("{dir}{t}");
    let (qidx, _) = match joined.find(|c| c == '?' || c == '#') {
        Some(i) => (i, ""),
        None => (joined.len(), ""),
    };
    let path = normalize_path(&joined[..qidx]);
    format!("{HOST}{path}{}", &joined[qidx..])
}

fn rel_path(from_out: &str, to_out: &str) -> String {
    let from_dir: Vec<&str> = from_out.split('/').collect();
    let to_dir: Vec<&str> = to_out.split('/').collect();
    let from_dirs = &from_dir[..from_dir.len().saturating_sub(1)];
    let to_dirs = &to_dir[..to_dir.len().saturating_sub(1)];
    let mut common = 0;
    while common < from_dirs.len() && common < to_dirs.len() && from_dirs[common] == to_dirs[common] {
        common += 1;
    }
    let mut out = String::new();
    for _ in common..from_dirs.len() {
        out.push_str("../");
    }
    out.push_str(&to_dirs[common..].join("/"));
    if !out.is_empty() && !out.ends_with('/') {
        out.push('/');
    }
    out.push_str(to_dir.last().copied().unwrap_or(""));
    out
}

fn collapse_docs(s: &str) -> String {
    // docs/docs/... -> docs/...；仅折叠一次，避免误伤正常页面名
    s.strip_prefix("docs/docs/")
        .map(|rest| format!("docs/{rest}"))
        .unwrap_or_else(|| s.to_string())
}

// ---------------------------------------------------------------- 链接映射

struct LinkMap {
    map: HashMap<String, String>,
    outs: Vec<String>,
}

impl LinkMap {
    fn build(pages: &[Page]) -> Self {
        let mut map = HashMap::new();
        let mut outs = Vec::new();
        for p in pages {
            outs.push(p.out.clone());
            let (_, path, _) = split_url(&p.url);
            let path_trim = path.trim_end_matches('/').to_string();
            map.entry(path.clone()).or_insert_with(|| p.out.clone());
            map.entry(path_trim.clone()).or_insert_with(|| p.out.clone());
            map.entry(p.name.clone()).or_insert_with(|| p.out.clone());
            map.entry(p.name.trim_end_matches('/').to_string())
                .or_insert_with(|| p.out.clone());
            map.entry(collapse_docs(&p.name)).or_insert_with(|| p.out.clone());
            map.entry(p.mdwn.clone()).or_insert_with(|| p.out.clone());
            let mdwn_trim = p.mdwn.trim_end_matches("/index.mdwn").trim_end_matches(".mdwn");
            map.entry(mdwn_trim.to_string()).or_insert_with(|| p.out.clone());
        }
        Self { map, outs }
    }

    fn lookup(&self, key: &str) -> Option<&String> {
        let k = key.trim_end_matches('/');
        if let Some(v) = self.map.get(k) {
            return Some(v);
        }
        let collapsed = collapse_docs(k);
        if let Some(v) = self.map.get(&collapsed) {
            return Some(v);
        }
        // /docs/docs/x 与 docs/x 都试一次
        if let Some(rest) = k.strip_prefix("/docs/docs/") {
            return self.map.get(&format!("docs/{rest}")).or_else(|| self.map.get(rest));
        }
        if let Some(rest) = k.strip_prefix("docs/docs/") {
            return self.map.get(&format!("docs/{rest}")).or_else(|| self.map.get(rest));
        }
        None
    }

    fn lookup_url(&self, url: &str) -> Option<&String> {
        let (host, path, _) = split_url(url);
        if !host.is_empty() && host != HOST {
            return None;
        }
        self.lookup(&path)
    }
}

// ---------------------------------------------------------------- 图片

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct ImageRef {
    url: String,
    local: String,
    referrer: String,
}

fn sanitize_segment(seg: &str) -> String {
    let mut out = String::new();
    for c in seg.chars() {
        if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
            out.push(c);
        } else {
            out.push('_');
        }
    }
    if out.is_empty() || out == "." || out == ".." {
        out = "_".to_string();
    }
    out
}

fn image_local_path(url: &str) -> Option<String> {
    let (host, path, _) = split_url(url);
    if path.is_empty() || path.ends_with('/') {
        return None;
    }
    let host_trim = host.trim_start_matches("https://").trim_start_matches("http://");
    let mut logical = String::new();
    if host_trim == "www.dragonflybsd.org" {
        if let Some(rest) = path.strip_prefix("/docs/") {
            let rest = rest.strip_prefix("docs/").unwrap_or(rest);
            logical = rest.to_string();
        } else if let Some(rest) = path.strip_prefix("/images/") {
            logical = format!("images/{rest}");
        } else {
            logical = path.trim_start_matches('/').to_string();
        }
    } else {
        logical = format!("external/{}/{}", host_trim, path.trim_start_matches('/'));
    }
    let mut parts: Vec<String> = Vec::new();
    for seg in logical.split('/') {
        if seg.is_empty() {
            continue;
        }
        parts.push(sanitize_segment(seg));
    }
    if parts.is_empty() {
        return None;
    }
    Some(format!("assets/{}", parts.join("/")))
}

// ---------------------------------------------------------------- HTML 预处理

fn remove_empty_anchors(html: &str) -> String {
    let mut s = html.to_string();
    loop {
        let Some(start) = s.find("<span id=\"") else { break };
        let Some(end) = s[start..].find("</span>") else { break };
        s.replace_range(start..start + end + 7, "");
    }
    loop {
        let Some(start) = s.find("<a name=\"") else { break };
        let Some(end) = s[start..].find("</a>") else { break };
        s.replace_range(start..start + end + 4, "");
    }
    s
}

fn replace_createlinks(html: &str) -> String {
    let mut s = html.to_string();
    loop {
        let Some(start) = s.find("<span class=\"createlink\">") else { break };
        let Some(end) = s[start..].find("</span>") else { break };
        let block = &s[start..start + end];
        let name = block
            .rsplit("</a>")
            .next()
            .unwrap_or("")
            .trim()
            .to_string();
        let is_image = block.contains("page=%2Fimages%2F")
            || block.contains("page=/images/")
            || block.contains("page=%2Fimages%2f");
        let note = if is_image {
            format!("<em>（原图缺失：{name}）</em>")
        } else {
            format!("{name}（原文页面缺失）")
        };
        s.replace_range(start..start + end + 7, &note);
    }
    s
}

fn extract_content(html: &str) -> Result<(String, String), String> {
    let start = html
        .find("<h1 class=\"pagetitle\">")
        .ok_or("未找到 pagetitle")?;
    let page_end = html[start..].find("</h1>").map(|i| start + i).unwrap_or(start);
    let page_title = strip_tags(&html[start..page_end]);
    let page_title = page_title.trim().to_string();
    let end = html[start..]
        .find("<div id=\"footer\">")
        .or_else(|| html[start..].find("Last edited"))
        .map(|i| start + i)
        .unwrap_or(html.len());
    let mut s = html[start..end].to_string();

    if let Some(f) = s.find("<form method=\"get\" action=\"/wiki.cgi\"") {
        if let Some(e) = s[f..].find("</form>") {
            s.replace_range(f..f + e + 7, "");
        }
    }
    if let Some(t) = s.find("<div class=\"toc\">") {
        if let Some(e) = s[t..].find("</div>") {
            s.replace_range(t..t + e + 6, "");
        }
    }
    if let Some(e) = s.find("</h1>") {
        s.replace_range(0..e + 5, "");
    }
    let s = replace_createlinks(&s);
    let s = remove_empty_anchors(&s);
    let s = strip_img_attrs(&s);
    Ok((s, page_title.trim().to_string()))
}

fn strip_tags(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    loop {
        let Some(start) = rest.find('<') else {
            out.push_str(rest);
            break;
        };
        out.push_str(&rest[..start]);
        let Some(end) = rest[start..].find('>') else {
            break;
        };
        rest = &rest[start + end + 1..];
    }
    out
}

fn strip_img_attrs(html: &str) -> String {
    let mut s = html.to_string();
    for attr in ["width=\"", "height=\"", "class=\"", "style=\""] {
        loop {
            let Some(start) = s.find(attr) else { break };
            let val_start = start + attr.len();
            let Some(val_end) = s[val_start..].find('"') else { break };
            s.replace_range(start..val_start + val_end + 1, "");
        }
    }
    s
}

fn html_escape_text(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn rewrite_attrs(
    html: &str,
    page: &Page,
    map: &LinkMap,
    images: &mut Vec<ImageRef>,
) -> String {
    let mut out = String::new();
    let mut rest = html;
    loop {
        let next = ["href=\"", "src=\"", "srcset=\"", "poster=\""]
            .iter()
            .filter_map(|pat| rest.find(*pat).map(|i| (i, pat)))
            .min_by_key(|(i, _)| *i);
        let Some((idx, pat)) = next else {
            out.push_str(rest);
            break;
        };
        out.push_str(&rest[..idx]);
        let attr = pat.trim_end_matches("=\"");
        let value_start = idx + pat.len();
        let Some(end) = rest[value_start..].find('"') else {
            out.push_str(&rest[idx..]);
            break;
        };
        let value = &rest[value_start..value_start + end];
        let new_value = if attr == "href" {
            rewrite_href(value, page, map)
        } else if attr == "srcset" {
            rewrite_srcset(value, page, images)
        } else {
            rewrite_src(value, page, images)
        };
        out.push_str(&format!("{attr}=\"{}\"", html_escape_text(&new_value)));
        rest = &rest[value_start + end + 1..];
    }
    out
}

fn rewrite_href(value: &str, page: &Page, map: &LinkMap) -> String {
    if value.starts_with('#') {
        return value.to_string();
    }
    let resolved = resolve_url(&page.url, value);
    if let Some(target) = map.lookup_url(&resolved) {
        let (_, _, qf) = split_url(&resolved);
        let mut link = rel_path(&page.out, target);
        link.push_str(&qf);
        return link;
    }
    resolved
}

fn rewrite_src(value: &str, page: &Page, images: &mut Vec<ImageRef>) -> String {
    let resolved = resolve_url(&page.url, value);
    let Some(local) = image_local_path(&resolved) else {
        return resolved;
    };
    let link = rel_path(&page.out, &local);
    images.push(ImageRef {
        url: resolved,
        local: local.clone(),
        referrer: page.out.clone(),
    });
    link
}

fn rewrite_srcset(value: &str, page: &Page, images: &mut Vec<ImageRef>) -> String {
    let mut parts = Vec::new();
    for item in value.split(',') {
        let item = item.trim();
        if item.is_empty() {
            continue;
        }
        let mut it = item.split_whitespace();
        let url = it.next().unwrap_or("");
        let desc: Vec<&str> = it.collect();
        let new_url = rewrite_src(url, page, images);
        if desc.is_empty() {
            parts.push(new_url);
        } else {
            parts.push(format!("{new_url} {}", desc.join(" ")));
        }
    }
    parts.join(", ")
}

fn run_pandoc(html: &str, root: &Path, hash: &str) -> Result<String, String> {
    let tmp = root.join(".work/tmp");
    fs::create_dir_all(&tmp).map_err(|e| format!("创建临时目录失败：{e}"))?;
    let input = tmp.join(format!("{hash}.html"));
    let output = tmp.join(format!("{hash}.md"));
    fs::write(&input, html).map_err(|e| format!("写入临时 HTML 失败：{e}"))?;
    let status = Command::new("pandoc")
        .args([
            "-f",
            "html",
            "-t",
            "gfm",
            "--wrap=none",
            input.to_str().unwrap_or(""),
            "-o",
            output.to_str().unwrap_or(""),
        ])
        .status()
        .map_err(|e| format!("无法运行 pandoc：{e}"))?;
    if !status.success() {
        return Err(format!("pandoc 退出码 {:?}", status.code()));
    }
    fs::read_to_string(&output).map_err(|e| format!("读取 pandoc 输出失败：{e}"))
}

fn clean_markdown(md: &str) -> String {
    let mut out = String::new();
    let mut blank = 0;
    for line in md.lines() {
        let t = line.trim();
        if t == "<div>" || t == "</div>" {
            continue;
        }
        if t.is_empty() {
            blank += 1;
            if blank <= 2 {
                out.push('\n');
            }
            continue;
        }
        blank = 0;
        out.push_str(line);
        out.push('\n');
    }
    out.trim_start_matches('\n').trim_end().to_string() + "\n"
}

fn decode_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
}

fn inline_html_to_md(html: &str) -> String {
    let mut s = html.to_string();
    // 链接
    loop {
        let Some(start) = s.find("<a ") else { break };
        let Some(tag_end) = s[start..].find('>') else { break };
        let Some(end) = s[start..].find("</a>") else { break };
        let tag = &s[start..start + tag_end + 1];
        let href = tag
            .split("href=\"")
            .nth(1)
            .and_then(|r| r.split('"').next())
            .unwrap_or("");
        let text = inline_html_to_md(&s[start + tag_end + 1..start + end]);
        let link = format!("[{text}]({href})");
        s.replace_range(start..start + end + 4, &link);
    }
    for (from, to) in [
        ("<strong>", "**"),
        ("</strong>", "**"),
        ("<b>", "**"),
        ("</b>", "**"),
        ("<em>", "*"),
        ("</em>", "*"),
        ("<i>", "*"),
        ("</i>", "*"),
        ("<code>", "`"),
        ("</code>", "`"),
        ("<br>", " "),
        ("<br/>", " "),
        ("<br />", " "),
    ] {
        s = s.replace(from, to);
    }
    let s = strip_tags(&s);
    decode_entities(&s).replace('\n', " ").replace('|', "\\|")
}

fn html_tables_to_gfm(md: &str) -> String {
    let mut out = String::new();
    let mut rest = md;
    while let Some(start) = rest.find("<table") {
        out.push_str(&rest[..start]);
        let Some(end) = rest[start..].find("</table>") else {
            out.push_str(&rest[start..]);
            return out;
        };
        let table = &rest[start..start + end];
        let mut rows: Vec<Vec<String>> = Vec::new();
        let mut row_rest = table;
        while let Some(tr_start) = row_rest.find("<tr") {
            let Some(tr_end) = row_rest[tr_start..].find("</tr>") else { break };
            let row_html = &row_rest[tr_start..tr_start + tr_end];
            let mut cells = Vec::new();
            let mut cell_rest = row_html;
            while let Some(cell_start) = cell_rest
                .find("<td")
                .into_iter()
                .chain(cell_rest.find("<th"))
                .min()
            {
                let Some(cell_end) = cell_rest[cell_start..].find("</td>").or_else(|| {
                    cell_rest[cell_start..].find("</th>")
                }) else {
                    break;
                };
                let tag_end = match cell_rest[cell_start..].find('>') {
                    Some(i) => i,
                    None => break,
                };
                let colspan = cell_rest[cell_start..cell_start + tag_end]
                    .split("colspan=\"")
                    .nth(1)
                    .and_then(|r| r.split('"').next())
                    .and_then(|n| n.parse::<usize>().ok())
                    .unwrap_or(1);
                let content = inline_html_to_md(
                    &cell_rest[cell_start + tag_end + 1..cell_start + cell_end],
                );
                cells.push(content);
                for _ in 1..colspan {
                    cells.push(String::new());
                }
                cell_rest = &cell_rest[cell_start + cell_end + 5..];
            }
            if !cells.is_empty() {
                rows.push(cells);
            }
            row_rest = &row_rest[tr_start + tr_end + 5..];
        }
        if rows.is_empty() {
            out.push_str(&rest[start..start + end + 8]);
            rest = &rest[start + end + 8..];
            continue;
        }
        let cols = rows.iter().map(|r| r.len()).max().unwrap_or(0);
        if cols == 0 {
            rest = &rest[start + end + 8..];
            continue;
        }
        let mut table_md = String::new();
        for (i, row) in rows.iter().enumerate() {
            let mut padded = row.clone();
            while padded.len() < cols {
                padded.push(String::new());
            }
            table_md.push_str(&format!("| {} |\n", padded.join(" | ")));
            if i == 0 {
                table_md.push_str(&format!("| {} |\n", vec!["---"; cols].join(" | ")));
            }
        }
        out.push_str(&table_md);
        rest = &rest[start + end + 8..];
    }
    out.push_str(rest);
    out
}

// ---------------------------------------------------------------- prepare

fn prepare(root: &Path) -> Result<(), String> {
    let pages = load_pages(root)?;
    let map = LinkMap::build(&pages);
    let baseline = root.join(".work/baseline");
    fs::create_dir_all(&baseline).map_err(|e| format!("创建基线目录失败：{e}"))?;
    fs::create_dir_all(root.join(".work/tmp")).map_err(|e| format!("创建临时目录失败：{e}"))?;

    let mut images: Vec<ImageRef> = Vec::new();
    let mut report = String::new();
    report.push_str("out\th1\ttables\timages\tbytes\n");

    for page in &pages {
        let html_path = root
            .join(".work/source/html/pages")
            .join(format!("{}.html", page.hash));
        let html = fs::read_to_string(&html_path)
            .map_err(|e| format!("读取 {} 失败：{e}", html_path.display()))?;
        let extracted = extract_content(&html)?;
        let (extracted, page_title) = (extracted.0, extracted.1);
        let rewritten = rewrite_attrs(&extracted, page, &map, &mut images);
        let md = run_pandoc(&rewritten, root, &page.hash)?;
        let mut md = html_tables_to_gfm(&clean_markdown(&md));
        if !md.lines().any(|l| l.starts_with("# ")) {
            md = format!("# {page_title}\n\n{md}");
        }
        let h1 = md
            .lines()
            .find(|l| l.starts_with("# "))
            .unwrap_or("")
            .trim_start_matches("# ")
            .to_string();
        let tables = md.matches("<table").count();
        let imgs = md.matches("![").count();
        let out_path = baseline.join(&page.out);
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("创建 {} 失败：{e}", parent.display()))?;
        }
        fs::write(&out_path, &md).map_err(|e| format!("写入 {} 失败：{e}", out_path.display()))?;
        report.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\n",
            page.out,
            h1,
            tables,
            imgs,
            md.len()
        ));
    }

    fs::write(root.join(".work/inventory/baseline_report.tsv"), report)
        .map_err(|e| format!("写入基线报告失败：{e}"))?;

    let mut seen = HashSet::new();
    let mut image_rows = String::new();
    image_rows.push_str("url\tlocal\treferrer\n");
    for img in images {
        if seen.insert(img.local.clone()) {
            image_rows.push_str(&format!("{}\t{}\t{}\n", img.url, img.local, img.referrer));
        }
    }
    fs::write(root.join(".work/inventory/images.tsv"), image_rows)
        .map_err(|e| format!("写入图片清单失败：{e}"))?;

    println!("已生成 {} 页基线，图片 {} 张", pages.len(), seen.len());
    Ok(())
}

// ---------------------------------------------------------------- 图片下载

fn fetch_images(root: &Path) -> Result<(), String> {
    let manifest = root.join(".work/inventory/images.tsv");
    let rows = read_tsv(&manifest)?;
    let mut status = String::new();
    status.push_str("url\tlocal\tcode\tsize\n");
    for row in rows.iter().skip(1) {
        if row.len() < 2 {
            continue;
        }
        let url = &row[0];
        let local = &row[1];
        let path = root.join(local);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("创建 {} 失败：{e}", parent.display()))?;
        }
        let output = path.to_str().unwrap_or("");
        let res = Command::new("curl")
            .args([
                "-sSL",
                "--fail",
                "--retry",
                "4",
                "--retry-delay",
                "2",
                "--retry-all-errors",
                "-m",
                "60",
                "-A",
                UA,
                "-o",
                output,
                url,
            ])
            .output()
            .map_err(|e| format!("无法运行 curl：{e}"))?;
        let code = res.status.code().unwrap_or(-1);
        let size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        if !res.status.success() || size == 0 {
            let _ = fs::remove_file(&path);
        }
        status.push_str(&format!("{url}\t{local}\t{code}\t{size}\n"));
        println!("{code}\t{size}\t{local}");
    }
    fs::write(root.join(".work/inventory/images_status.tsv"), status)
        .map_err(|e| format!("写入图片状态失败：{e}"))?;
    Ok(())
}

// ---------------------------------------------------------------- 导出 en/

fn export(root: &Path) -> Result<(), String> {
    let pages = load_pages(root)?;
    let mdwn_rows = read_tsv(&root.join(".work/inventory/mdwn.tsv"))?;
    let pages_rows = read_tsv(&root.join(".work/inventory/pages.tsv"))?;
    let meta_rows = read_tsv(&root.join(".work/inventory/meta.tsv"))?;

    let mut sha_by_hash: HashMap<String, String> = HashMap::new();
    for row in &mdwn_rows {
        if row.len() >= 5 && row[2] == "1" {
            sha_by_hash.insert(row[0].clone(), row[4].clone());
        }
    }
    let mut edited_by_hash: HashMap<String, String> = HashMap::new();
    for row in &pages_rows {
        if row.len() >= 9 {
            edited_by_hash.insert(row[3].clone(), row[8].clone());
        }
    }

    let en_dir = root.join("en");
    fs::create_dir_all(&en_dir).map_err(|e| format!("创建 en/ 失败：{e}"))?;

    let mut table = String::new();
    table.push_str("| 英文源 | 上游路径 | 中文路径 | SHA-256 | 最后编辑 |\n");
    table.push_str("| --- | --- | --- | --- | --- |\n");
    let mut nested = 0usize;
    let mut missing: Vec<(String, String)> = Vec::new();

    for page in &pages {
        let src = root
            .join(".work/source/mdwn")
            .join(format!("{}.mdwn", page.hash));
        if !src.is_file() {
            return Err(format!("源文件缺失：{}", src.display()));
        }
        let dst = en_dir.join(&page.en);
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("创建 {} 失败：{e}", parent.display()))?;
        }
        fs::copy(&src, &dst).map_err(|e| format!("复制到 {} 失败：{e}", dst.display()))?;
        if page.en.starts_with("docs/") {
            nested += 1;
        }
        let sha = sha_by_hash.get(&page.hash).cloned().unwrap_or_default();
        let edited = edited_by_hash.get(&page.hash).cloned().unwrap_or_default();
        table.push_str(&format!(
            "| `{}` | `{}` | `{}` | `{}` | {} |\n",
            page.en, page.mdwn, page.out, sha, edited
        ));
        if let Ok(text) = fs::read_to_string(&src) {
            for line in text.lines() {
                if let Some(pos) = line.find("[[!img /images/") {
                    let rest = &line[pos + 15..];
                    let name = rest.split_whitespace().next().unwrap_or("").trim_end_matches(']');
                    missing.push((page.out.clone(), name.to_string()));
                }
            }
        }
    }

    let mut dead = String::new();
    for row in &meta_rows {
        if row.len() >= 5 && row[4] != "200" {
            dead.push_str(&format!("| {} | {} | HTTP {} |\n", row[1], row[2], row[4]));
        }
    }

    let mut missing_table = String::new();
    for (page, name) in &missing {
        missing_table.push_str(&format!("| `{}` | `{}` | 上游 404，渲染为“原图缺失”占位 |\n", page, name));
    }

    let doc = format!(
        "# 英文源同步记录\n\n\
- 上游仓库：<https://gitweb.dragonflybsd.org/?p=ikiwiki.git>\n\
- 上游页面：<https://www.dragonflybsd.org/docs/>\n\
- 版本钉：`d0b0e77dc8eb05208fb1f3149c065cd79ee860c9`\n\
- 抓取日期：2026-12-16\n\
- 页面数：{}\n\
- 嵌套路径归并：{} 页（上游 `docs/docs/...` 缺陷，中文路径归并到逻辑路径）\n\
- 死链：见下表\n\
- 本目录中的 `.mdwn` 为上游原文，保持原样，不得编辑。\n\n\
## 死链（抓取时返回非 200）\n\n\
| 页面 | URL | 状态 |\n\
| --- | --- | --- |\n{}\n\n\
## 缺失图片（上游 404，中文页以占位说明处理）\n\n\
| 页面 | 图片 | 处理 |\n\
| --- | --- | --- |\n{}\n\n\
## 路径偏离\n\n\
上游的 General documentation 索引把部分链接写成 `docs/...` 相对路径，实际页面位于 `docs/docs/...`；\
另有 Handbook 的两个补充页（WirelessNetwork、serial communications）位于同一嵌套层级。\
中文输出把 `docs/docs/...` 归并为 `docs/...` 的逻辑路径，并在链接中同步改写。\
`en/` 保留上游原路径，因此这 {} 页的中英路径不是逐字符相同，其余页面严格一一对应。\n\n\
## 页面清单\n\n{}\n",
        pages.len(),
        nested,
        dead,
        missing_table,
        nested,
        table
    );
    fs::write(en_dir.join("SOURCE.md"), doc).map_err(|e| format!("写入 en/SOURCE.md 失败：{e}"))?;
    println!(
        "已导出 {} 页到 en/，嵌套 {} 页，死链 {} 条，缺失图片 {} 张",
        pages.len(),
        nested,
        dead.lines().count(),
        missing.len()
    );
    Ok(())
}

// ---------------------------------------------------------------- 校验

// ---------------------------------------------------------------- 标题规范化

fn heading_level(line: &str) -> Option<usize> {
    if !line.starts_with('#') {
        return None;
    }
    let level = line.bytes().take_while(|b| *b == b'#').count();
    if (1..=6).contains(&level) && line.as_bytes().get(level) == Some(&b' ') {
        Some(level)
    } else {
        None
    }
}

/// 保留页首 H1，把第二个 H1 及其后的所有标题（含其下级标题）降一级。
/// 第二个 H1 之前的直属小节标题保持原级；代码围栏内的行不处理。
fn demote_after_second_h1(text: &str) -> (String, usize) {
    let mut result = String::new();
    let mut in_fence = false;
    let mut h1_seen = 0usize;
    let mut extra_at: Option<usize> = None;
    let mut changed = 0usize;
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            result.push_str(line);
            result.push('\n');
            continue;
        }
        if !in_fence {
            if let Some(level) = heading_level(line) {
                if level == 1 {
                    h1_seen += 1;
                    if h1_seen == 2 {
                        extra_at = Some(index);
                    }
                }
                if extra_at.is_some_and(|start| index >= start) && level < 6 {
                    result.push_str(&"#".repeat(level + 1));
                    result.push_str(&line[level..]);
                    result.push('\n');
                    changed += 1;
                    continue;
                }
            }
        }
        result.push_str(line);
        result.push('\n');
    }
    (result, changed)
}

fn normalize(root: &Path, apply: bool) -> Result<(), String> {
    let pages = load_pages(root)?;
    let mut total = 0usize;
    for page in &pages {
        let path = root.join(&page.out);
        if !path.is_file() {
            continue;
        }
        let text = fs::read_to_string(&path).map_err(|e| format!("读取 {} 失败：{e}", page.out))?;
        let (new_text, changed) = demote_after_second_h1(&text);
        if changed > 0 {
            println!("{}：调整 {changed} 个标题", page.out);
            total += changed;
            if apply {
                fs::write(&path, new_text)
                    .map_err(|e| format!("写入 {} 失败：{e}", page.out))?;
            }
        }
    }
    if apply {
        println!("已调整 {total} 个标题。");
    } else {
        println!("共 {total} 个标题待调整；使用 --apply 写入。");
    }
    Ok(())
}

fn check(root: &Path) -> Result<(), String> {
    let pages = load_pages(root)?;
    let mut known_paths: HashSet<String> = HashSet::new();
    for page in &pages {
        let (_, path, _) = split_url(&page.url);
        known_paths.insert(path.trim_end_matches('/').to_string());
    }
    let summary_path = root.join("SUMMARY.md");
    let summary = fs::read_to_string(&summary_path).unwrap_or_default();
    let mut summary_targets: HashSet<String> = HashSet::new();
    let mut summary_titles: HashMap<String, String> = HashMap::new();
    for line in summary.lines() {
        if let Some(link) = markdown_link_target(line) {
            if !link.starts_with("http") && !link.starts_with('#') {
                let target = link.trim_start_matches("./").to_string();
                summary_targets.insert(target.clone());
                if let (Some(start), Some(end)) = (line.find('['), line.find("](")) {
                    if start < end {
                        summary_titles.insert(target, line[start + 1..end].trim().to_string());
                    }
                }
            }
        }
    }

    let mut problems = 0usize;
    for page in &pages {
        let path = root.join(&page.out);
        if !path.is_file() {
            println!("缺失：{}", page.out);
            problems += 1;
            continue;
        }
        let text = fs::read_to_string(&path).map_err(|e| format!("读取 {} 失败：{e}", page.out))?;
        let mut in_fence = false;
        let mut h1_count = 0usize;
        let mut first_h1: Option<String> = None;
        for line in text.lines() {
            let trimmed = line.trim_start();
            if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
                in_fence = !in_fence;
                continue;
            }
            if in_fence {
                continue;
            }
            if let Some(level) = heading_level(line) {
                if level == 1 {
                    h1_count += 1;
                    if first_h1.is_none() {
                        first_h1 = Some(line[2..].trim().to_string());
                    }
                }
            }
        }
        if h1_count != 1 {
            println!("H1 数量为 {h1_count}（应为 1）：{}", page.out);
            problems += 1;
        }
        if let Some(title) = first_h1.as_deref() {
            if let Some(expected) = summary_titles.get(&page.out) {
                if title != expected {
                    println!("H1 与 SUMMARY 不一致：{}（H1“{}”，SUMMARY“{}”）", page.out, title, expected);
                    problems += 1;
                }
            }
        }
        if text.contains('「') || text.contains('」') {
            println!("存在直角引号：{}", page.out);
            problems += 1;
        }
        for line in text.lines() {
            if let Some(dest) = first_image_dest(line) {
                if dest.starts_with("http://") || dest.starts_with("https://") {
                    println!("远程图片：{}", page.out);
                    problems += 1;
                    break;
                }
            }
            if let Some(dest) = first_link_dest(line) {
                if (dest.starts_with("http://www.dragonflybsd.org/docs")
                    || dest.starts_with("https://www.dragonflybsd.org/docs"))
                    && known_paths.contains(
                        &split_url(&dest)
                            .1
                            .trim_end_matches('/')
                            .to_string(),
                    )
                {
                    println!("绝对站内链接：{}", page.out);
                    problems += 1;
                    break;
                }
            }
        }
        if text.contains("<table") {
            println!("含原始 HTML 表格（需转 Markdown）：{}", page.out);
            problems += 1;
        }
        if !summary_targets.contains(&page.out) {
            println!("SUMMARY 未收录：{}", page.out);
            problems += 1;
        }
        for link in markdown_links(&text) {
            if link.starts_with("http:")
                || link.starts_with("https:")
                || link.contains("://")
                || link.starts_with("mailto:")
                || link.starts_with('#')
                || link.is_empty()
            {
                continue;
            }
            let target = link.split('#').next().unwrap_or("");
            if target.is_empty() {
                continue;
            }
            let base = Path::new(&page.out).parent().unwrap_or(Path::new(""));
            let joined = base.join(target);
            if !joined.exists() {
                println!("断链：{} -> {}", page.out, link);
                problems += 1;
            }
        }
    }
    println!("检查完成，问题数：{problems}");
    if problems > 0 {
        return Err("校验未通过".to_string());
    }
    Ok(())
}

fn first_image_dest(line: &str) -> Option<String> {
    let i = line.find("![")?;
    let j = line[i..].find("](")? + i + 2;
    let end = line[j..].find(')')? + j;
    Some(line[j..end].split_whitespace().next()?.to_string())
}

fn first_link_dest(line: &str) -> Option<String> {
    let i = line.find("](")? + 2;
    let end = line[i..].find(')')? + i;
    Some(line[i..end].split_whitespace().next()?.to_string())
}

fn markdown_link_target(line: &str) -> Option<String> {
    let start = line.find("](")? + 2;
    let end = line[start..].find(')')? + start;
    Some(line[start..end].split_whitespace().next()?.to_string())
}

fn markdown_links(text: &str) -> Vec<String> {
    let mut links = Vec::new();
    let mut in_fence = false;
    for line in text.lines() {
        let t = line.trim_start();
        if t.starts_with("```") || t.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        let mut rest = line;
        while let Some(i) = rest.find("](") {
            let start = i + 2;
            let Some(end) = rest[start..].find(')') else { break };
            let dest = &rest[start..start + end];
            let url = dest.split_whitespace().next().unwrap_or("");
            if !url.is_empty() {
                links.push(url.to_string());
            }
            rest = &rest[start + end + 1..];
        }
    }
    links
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_h1_is_unchanged() {
        let text = "# 标题\n\n## 小节\n\n### 细节\n";
        let (out, changed) = demote_after_second_h1(text);
        assert_eq!(out, text);
        assert_eq!(changed, 0);
    }

    #[test]
    fn demotes_second_h1_subtree_only() {
        let text = "# 标题\n\n## 直属小节\n\n# 第一节\n\n## 子节\n";
        let (out, changed) = demote_after_second_h1(text);
        assert_eq!(out, "# 标题\n\n## 直属小节\n\n## 第一节\n\n### 子节\n");
        assert_eq!(changed, 2);
    }

    #[test]
    fn keeps_fenced_code_intact() {
        let text = "# 标题\n\n# 第一节\n\n```sh\n# 命令\n```\n";
        let (out, changed) = demote_after_second_h1(text);
        assert_eq!(out, "# 标题\n\n## 第一节\n\n```sh\n# 命令\n```\n");
        assert_eq!(changed, 1);
    }

    #[test]
    fn never_exceeds_h6() {
        let text = "# 标题\n\n# 第一节\n\n##### 深节\n\n###### 最深节\n";
        let (out, changed) = demote_after_second_h1(text);
        assert_eq!(out, "# 标题\n\n## 第一节\n\n###### 深节\n\n###### 最深节\n");
        assert_eq!(changed, 2);
    }
}
