#[must_use]
pub fn render_markdown(md : &str,) -> String {
  crate::markdown::render(md, crate::markdown::Allowlist::Post,)
}

#[cfg(test)]
mod tests {
  use super::render_markdown;

  #[test]
  fn strips_script_tags() {
    let html = render_markdown("hello <script>alert(1)</script>");
    assert!(!html.contains("<script"));
    assert!(html.contains("hello"));
  }

  #[test]
  fn drops_javascript_urls() {
    let html = render_markdown("[click](javascript:alert(1))");
    assert!(!html.contains("javascript:"));
  }

  #[test]
  fn keeps_basic_markdown() {
    assert!(render_markdown("**bold**").contains("<strong>bold</strong>"));
  }
}
