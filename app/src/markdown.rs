use pulldown_cmark::{
  Options,
  Parser,
  html,
};

#[derive(Clone, Copy,)]
pub enum Allowlist<'a,> {
  Post,
  Readme { image_base : &'a str, },
}

#[must_use]
pub fn render(md : &str, allowlist : Allowlist<'_,>,) -> String {
  let options = Options::ENABLE_TABLES
    | Options::ENABLE_STRIKETHROUGH
    | Options::ENABLE_TASKLISTS
    | Options::ENABLE_HEADING_ATTRIBUTES;
  let mut out = String::new();
  html::push_html(&mut out, Parser::new_ext(md, options,),);

  let mut cleaner = ammonia::Builder::default();
  if let Allowlist::Readme { image_base, } = allowlist {
    cleaner.add_tags(["details", "summary",],);
    // Only the README's existing image prefixes point into the repository.
    // Relative links and site-root images still belong to the site.
    out = out.replace("src=\"./", &format!("src=\"{image_base}"),);
    for dir in ["images/", "assets/", "docs/",] {
      out = out.replace(&format!("src=\"{dir}"), &format!("src=\"{image_base}{dir}"),);
    }
  }

  cleaner
    .add_tags(["img", "figure", "figcaption",],)
    .add_tag_attributes("img", [
      "src", "alt", "title", "loading", "decoding", "width", "height",
    ],)
    .add_tag_attributes("a", ["href", "title",],)
    .url_schemes(["http", "https",].into(),)
    .url_relative(ammonia::UrlRelative::PassThrough,)
    .clean(&out,)
    .to_string()
}

#[cfg(test)]
mod tests {
  use super::{
    Allowlist,
    render,
  };

  const README : Allowlist<'static,> = Allowlist::Readme {
    image_base : "https://example.com/repo/HEAD/",
  };

  #[test]
  fn both_allowlists_keep_markdown_and_relative_links() {
    let md = "## Title {#title}\n\n| name |\n| --- |\n| ~~old~~ |\n\n[more](../notes)";
    for policy in [Allowlist::Post, README,] {
      let html = render(md, policy,);
      assert!(html.contains("<h2>Title</h2>"));
      assert!(html.contains("<table>"));
      assert!(html.contains("<del>old</del>"));
      assert!(html.contains("href=\"../notes\""));
    }
  }

  #[test]
  fn both_allowlists_sanitise_after_rendering() {
    let md = "<script>bad()</script>\n\n[click](javascript:bad)\n\n<img src=\"javascript:bad\" \
              onerror=\"bad()\" alt=\"safe\">";
    for policy in [Allowlist::Post, README,] {
      let html = render(md, policy,);
      assert!(html.contains("click"));
      assert!(html.contains("alt=\"safe\""));
      assert!(!html.contains("<script"));
      assert!(!html.contains("javascript:"));
      assert!(!html.contains("onerror"));
    }
  }

  #[test]
  fn only_readmes_rebase_repository_images() {
    for path in ["./a.png", "images/a.png", "assets/a.png", "docs/a.png",] {
      let md = format!("![A]({path})");
      assert!(render(&md, Allowlist::Post).contains(&format!("src=\"{path}\"")));
      let relative = path.trim_start_matches("./",);
      assert!(
        render(&md, README).contains(&format!("src=\"https://example.com/repo/HEAD/{relative}\""))
      );
    }
    for path in ["/images/a.png", "other/a.png", "https://example.org/a.png",] {
      let md = format!("![A]({path})");
      assert!(render(&md, README).contains(&format!("src=\"{path}\"")));
    }
  }

  #[test]
  fn readme_disclosures_and_figure_attributes_survive() {
    let md = "<details><summary>More</summary><figure><img src=\"images/a.png\" loading=\"lazy\" \
              width=\"90\"><figcaption>A</figcaption></figure></details>";
    let html = render(md, README,);
    assert!(html.contains("<details><summary>More</summary>"));
    assert!(html.contains("<figcaption>A</figcaption>"));
    assert!(html.contains("loading=\"lazy\""));
    assert!(html.contains("width=\"90\""));
  }
}
