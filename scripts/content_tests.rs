use super::*;

#[test]
fn titles_and_existing_frontmatter() {
    assert_eq!(
        frontmatter("Intro\n# A \"title\" \\ B\n"),
        "---\ntitle: \"A \\\"title\\\" \\\\ B\"\n---\n\nIntro\n# A \"title\" \\ B\n"
    );
    assert_eq!(
        frontmatter("---\ntitle: Set\n---\n"),
        "---\ntitle: Set\n---\n"
    );
    assert_eq!(frontmatter("no title"), "---\ntitle: \"\"\n---\n\nno title");
}

#[test]
fn mirror_preserves_assets_links_and_existing_destinations() -> io::Result<()> {
    let root = std::env::temp_dir().join(format!("mirror-{}", std::process::id()));
    fs::create_dir(&root)?;
    let src = root.join("source");
    let out = root.join("staging");
    fs::create_dir_all(src.join("course/sub"))?;
    fs::create_dir_all(src.join("scripts"))?;
    for path in [
        "README.md",
        "manifest.yaml",
        "faq.md",
        "scripts/x.md",
        "course/index.md",
        "course/z.md",
        "course/sub/a_b.md",
        "course/a-title.md",
    ] {
        fs::write(src.join(path), "# Heading\n")?;
    }
    fs::write(src.join("course/lesson.pdf"), [0, 255, 1])?;
    assert!(generate(&src, &src.join("out")).is_err());
    let counts = generate(&src, &out)?;
    assert_eq!((counts.markdown, counts.assets), (6, 1));
    let index = fs::read_to_string(out.join("course/index.md"))?;
    assert_eq!(
        index,
        concat!(
            "---\ntitle: Course & Degree Ladder\n---\n# Course & Degree Ladder\n\n",
            "A college course and the four-rung degree ladder.\n\n<div class=\"dl-grid\">\n",
            "<a class=\"dl-card\" href=\"/course/a-title\"><div class=\"dl-name\">A Title</div></a>\n",
            "<a class=\"dl-card\" href=\"/course/sub/a_b\"><div class=\"dl-name\">A B</div></a>\n",
            "<a class=\"dl-card\" href=\"/course/z\"><div class=\"dl-name\">Z</div></a>\n</div>\n"
        )
    );
    assert_eq!(fs::read(out.join("course/lesson.pdf"))?, [0, 255, 1]);
    for name in ["scripts", "README.md", "manifest.yaml", "faq.md"] {
        assert!(!out.join(name).exists());
    }
    assert!(generate(&src, &out).is_err());
    assert_eq!(fs::read_to_string(out.join("course/index.md"))?, index);
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(src.join("course"), src.join("link"))?;
        assert!(generate(&src, &root.join("bad")).is_err());
    }
    fs::remove_dir_all(root)
}
