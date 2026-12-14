// Offline only. Generate into a fresh staging directory for review.
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Error};
use std::path::{Path, PathBuf};

#[cfg(test)]
mod content_tests;

const SECTIONS: &[(&str, &str, &str)] = &[
    (
        "doctrine",
        "Doctrine",
        "Ten durable concepts. Read in order — each ends with a self-check.",
    ),
    (
        "course",
        "Course & Degree Ladder",
        "A college course and the four-rung degree ladder.",
    ),
    (
        "modules",
        "Modules & Teaching Plans",
        "Session-by-session teaching plans across audience tracks.",
    ),
    (
        "literacy",
        "Literacy & Reference",
        "Glossary, acronym decoder, how-to-read guides, and reference.",
    ),
    ("case-study", "Case Study", "The Ravonics canary case."),
    (
        "case-library",
        "Case Library",
        "Annotated cases illustrating the doctrine.",
    ),
    ("study-plans", "Study Plans", "Paced reading plans."),
    (
        "guides",
        "Practice & Guides",
        "Guides to apply the doctrine.",
    ),
    (
        "practice",
        "Practice",
        "Exercises, challenges, and capstones.",
    ),
    ("research", "Research", "Research methods and references."),
];

fn frontmatter(text: &str) -> String {
    if text.starts_with("---") {
        return text.to_owned();
    }
    let title = text
        .lines()
        .find_map(|line| {
            line.strip_prefix('#')
                .filter(|rest| rest.starts_with(char::is_whitespace))
        })
        .unwrap_or_default()
        .trim()
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    format!("---\ntitle: \"{title}\"\n---\n\n{text}")
}

fn label(stem: &str) -> String {
    let mut result = String::new();
    let mut start = true;
    for c in stem
        .replace(['-', '_'], " ")
        .replace("  ", " ")
        .trim()
        .chars()
    {
        if start {
            result.extend(c.to_uppercase());
        } else {
            result.extend(c.to_lowercase());
        }
        start = !c.is_alphabetic();
    }
    result
}

#[derive(Default)]
struct Counts {
    markdown: usize,
    assets: usize,
    sections: BTreeMap<String, Vec<PathBuf>>,
}

fn mirror(src: &Path, dst: &Path, rel: &Path, counts: &mut Counts) -> io::Result<()> {
    for item in fs::read_dir(src.join(rel))? {
        let item = item?;
        let name = item
            .file_name()
            .into_string()
            .map_err(|_| Error::other("non-UTF-8 path"))?;
        if matches!(
            name.as_str(),
            "node_modules" | ".git" | "dist" | "render" | "scripts" | "__pycache__"
        ) {
            continue;
        }
        let path = rel.join(&name);
        let output = dst.join(&path);
        let kind = item.file_type()?;
        if kind.is_dir() {
            fs::create_dir(&output)?;
            mirror(src, dst, &path, counts)?;
            continue;
        }
        if !kind.is_file() {
            return Err(Error::other(format!(
                "not a regular file: {}",
                path.display()
            )));
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or_default();
        if ext == "md" {
            counts.markdown += 1;
        }
        // The old report counts root markdown before omitting these copies.
        if rel.as_os_str().is_empty()
            && matches!(name.as_str(), "README.md" | "faq.md" | "manifest.yaml")
        {
            continue;
        }
        if ext.eq_ignore_ascii_case("md") {
            let raw = fs::read(item.path())?;
            let text = String::from_utf8_lossy(&raw)
                .replace("\r\n", "\n")
                .replace('\r', "\n");
            fs::write(output, frontmatter(&text))?;
            if ext == "md"
                && name != "index.md"
                && let Some((folder, _, _)) =
                    SECTIONS.iter().find(|(dir, _, _)| path.starts_with(dir))
            {
                counts
                    .sections
                    .entry((*folder).into())
                    .or_default()
                    .push(path);
            }
        } else {
            if matches!(ext.to_ascii_lowercase().as_str(), "docx" | "pdf") {
                counts.assets += 1;
            }
            fs::copy(item.path(), output)?;
        }
    }
    Ok(())
}

fn generate(src: &Path, dst: &Path) -> io::Result<Counts> {
    if !fs::symlink_metadata(src)?.is_dir() {
        return Err(Error::other("expected a source directory"));
    }
    let src = src.canonicalize()?;
    let parent = dst
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .canonicalize()?;
    if parent.starts_with(&src) {
        return Err(Error::other("stage outside the source tree"));
    }
    fs::create_dir(dst)?;
    let mut counts = Counts::default();
    mirror(&src, dst, Path::new(""), &mut counts)?;
    for &(dir, title, desc) in SECTIONS {
        let Some(paths) = counts.sections.get_mut(dir) else {
            continue;
        };
        paths.sort();
        let mut index =
            format!("---\ntitle: {title}\n---\n# {title}\n\n{desc}\n\n<div class=\"dl-grid\">\n");
        for path in paths {
            let slug = path.with_extension("").to_string_lossy().replace('\\', "/");
            let name = label(&path.file_stem().unwrap_or_default().to_string_lossy());
            index.push_str(&format!(
                "<a class=\"dl-card\" href=\"/{slug}\"><div class=\"dl-name\">{name}</div></a>\n"
            ));
        }
        index.push_str("</div>\n");
        fs::write(dst.join(dir).join("index.md"), index)?;
    }
    Ok(counts)
}

fn main() -> io::Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [src, dst] = args.as_slice() else {
        return Err(Error::other(
            "usage: gen-content SOURCE NEW_STAGING_DIRECTORY",
        ));
    };
    let counts = generate(Path::new(src), Path::new(dst))?;
    println!("TOTAL markdown under docs/: {}", counts.markdown);
    println!("docx/pdf assets mirrored: {}", counts.assets);
    Ok(())
}
