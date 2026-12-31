use super::_prelude::*;

// ── Public models ───────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize,)]
pub struct Project {
  pub id :          i64,
  pub title :       String,
  pub slug :        String,
  pub description : String,
  /// `"active"` | `"building"` | `"planning"` | `"archived"`
  pub status :      String,
  pub repo_url :    Option<String,>,
  pub live_url :    Option<String,>,
  pub featured :    bool,
  pub sort_order :  i64,
  pub created_at :  String,
  pub tags :        Vec<String,>,
}

impl Project {
  /// Derive icons from tags client-side — never crosses the wire.
  #[must_use]
  pub fn icons(&self,) -> Vec<Icon,> { self.tags.iter().filter_map(|t| from_tag(t,),).collect() }
}

#[derive(Debug, Clone, Serialize, Deserialize,)]
pub struct ProjectDetail {
  pub id :          i64,
  pub title :       String,
  pub slug :        String,
  pub description : String,
  pub status :      String,
  pub repo_url :    Option<String,>,
  pub live_url :    Option<String,>,
  pub featured :    bool,
  pub sort_order :  i64,
  pub created_at :  String,
  pub readme_html : Option<String,>,
  pub screenshots : Vec<String,>,
  pub tags :        Vec<String,>,
}

impl ProjectDetail {
  /// Derive icons from tags client-side — never crosses the wire.
  #[must_use]
  pub fn icons(&self,) -> Vec<Icon,> { self.tags.iter().filter_map(|t| from_tag(t,),).collect() }
}

// ── Helpers ─────────────────────────────────────────────────────────────────

fn split_tags(raw : &str,) -> Vec<String,> {
  if raw.is_empty() {
    vec![]
  } else {
    raw
      .split(',',)
      .map(str::trim,)
      .map(str::to_string,)
      .collect()
  }
}

// ── DB row types (SSR only) ─────────────────────────────────────────────────

#[cfg(feature = "ssr")]
#[derive(sqlx::FromRow,)]
struct ProjectRow {
  id :          i64,
  title :       String,
  slug :        Option<String,>,
  description : String,
  status :      String,
  repo_url :    Option<String,>,
  live_url :    Option<String,>,
  featured :    i64,
  sort_order :  i64,
  created_at :  String,
  tags :        String, // COALESCE(GROUP_CONCAT(...), '') guarantees non-null
}

#[cfg(feature = "ssr")]
#[derive(sqlx::FromRow,)]
struct TagRow {
  tag : String,
}

#[cfg(feature = "ssr")]
fn row_to_project(r : ProjectRow,) -> Project {
  Project {
    id :          r.id,
    title :       r.title,
    slug :        r.slug.unwrap_or_default(),
    description : r.description,
    status :      r.status,
    repo_url :    r.repo_url,
    live_url :    r.live_url,
    featured :    r.featured != 0,
    sort_order :  r.sort_order,
    created_at :  r.created_at,
    tags :        split_tags(&r.tags,),
  }
}

// ── Server functions ────────────────────────────────────────────────────────

/// All published projects ordered by `sort_order`, then newest first.
#[server(ListProjects)]
pub async fn list_projects() -> Result<Vec<Project,>, ServerFnError,> {
  let pool = expect_context::<SqlitePool,>();
  let rows = query_file_as!(ProjectRow, "sql/projects/list.sql")
    .fetch_all(&pool,)
    .await
    .map_err(|e| ServerFnError::new(e.to_string(),),)?;
  Ok(rows.into_iter().map(row_to_project,).collect(),)
}

/// Featured projects for the Home page (max 4).
#[server(GetFeaturedProjects)]
pub async fn get_featured_projects() -> Result<Vec<Project,>, ServerFnError,> {
  let pool = expect_context::<SqlitePool,>();
  let rows = query_file_as!(ProjectRow, "sql/projects/get_featured.sql")
    .fetch_all(&pool,)
    .await
    .map_err(|e| ServerFnError::new(e.to_string(),),)?;
  Ok(rows.into_iter().map(row_to_project,).collect(),)
}

/// Single published project by numeric id.
#[server(GetProjectById)]
pub async fn get_project_by_id(id : i64,) -> Result<Option<Project,>, ServerFnError,> {
  let pool = expect_context::<SqlitePool,>();
  let row = query_file_as!(ProjectRow, "sql/projects/get_by_id.sql", id)
    .fetch_optional(&pool,)
    .await
    .map_err(|e| ServerFnError::new(e.to_string(),),)?;
  Ok(row.map(row_to_project,),)
}

/// Distinct tags across all published projects.
#[server(ListProjectTags)]
pub async fn list_project_tags() -> Result<Vec<String,>, ServerFnError,> {
  let pool = expect_context::<SqlitePool,>();
  let rows = query_file_as!(TagRow, "sql/projects/list_tags.sql")
    .fetch_all(&pool,)
    .await
    .map_err(|e| ServerFnError::new(e.to_string(),),)?;
  Ok(rows.into_iter().map(|r| r.tag,).collect(),)
}

/// Projects filtered by status.
#[server(ListProjectsByStatus)]
pub async fn list_projects_by_status(status : String,) -> Result<Vec<Project,>, ServerFnError,> {
  let pool = expect_context::<SqlitePool,>();
  let rows = query_file_as!(ProjectRow, "sql/projects/list_by_status.sql", status)
    .fetch_all(&pool,)
    .await
    .map_err(|e| ServerFnError::new(e.to_string(),),)?;
  Ok(rows.into_iter().map(row_to_project,).collect(),)
}

/// Projects filtered by tag.
#[server(ListProjectsByTag)]
pub async fn list_projects_by_tag(tag : String,) -> Result<Vec<Project,>, ServerFnError,> {
  let pool = expect_context::<SqlitePool,>();
  let rows = query_file_as!(ProjectRow, "sql/projects/list_by_tag.sql", tag)
    .fetch_all(&pool,)
    .await
    .map_err(|e| ServerFnError::new(e.to_string(),),)?;
  Ok(rows.into_iter().map(row_to_project,).collect(),)
}

/// Full-text search across project title and description using FTS5.
#[server(SearchProjects)]
pub async fn search_projects(query : String,) -> Result<Vec<Project,>, ServerFnError,> {
  let fts_query = query
    .split_whitespace()
    .filter(|w| !w.is_empty(),)
    .map(|w| format!("{w}*"),)
    .collect::<Vec<_,>>()
    .join(" ",);

  if fts_query.is_empty() {
    return Ok(vec![],);
  }

  let pool = expect_context::<SqlitePool,>();
  let rows = query_file_as!(ProjectRow, "sql/projects/search.sql", fts_query)
    .fetch_all(&pool,)
    .await
    .map_err(|e| ServerFnError::new(e.to_string(),),)?;
  Ok(rows.into_iter().map(row_to_project,).collect(),)
}

/// One row of `sql/projects/get_by_slug.sql`.
///
/// `query_file_as!` builds the struct from the query's columns, so it has to name every one of them
/// whether or not the caller reads it. Shared by the two server functions below rather than
/// duplicated, and `ssr`-gated like the other row structs here: on the client the server functions
/// have no bodies, and `sqlx` is not a client dependency.
#[cfg(feature = "ssr")]
#[derive(sqlx::FromRow,)]
struct DetailRow {
  id :          Option<i64,>,
  title :       String,
  slug :        Option<String,>,
  description : String,
  status :      String,
  repo_url :    Option<String,>,
  live_url :    Option<String,>,
  featured :    Option<i64,>,
  sort_order :  Option<i64,>,
  created_at :  String,
  readme_html : Option<String,>,
  screenshots : Option<String,>,
}

/// Single project with full detail by slug, from stored data only.
#[server(GetProjectBySlug)]
pub async fn get_project_by_slug(slug : String,) -> Result<Option<ProjectDetail,>, ServerFnError,> {
  let pool = expect_context::<SqlitePool,>();

  let row = query_file_as!(DetailRow, "sql/projects/get_by_slug.sql", slug)
    .fetch_optional(&pool,)
    .await
    .map_err(|e| ServerFnError::new(e.to_string(),),)?;

  let Some(r,) = row else {
    return Ok(None,);
  };

  let tags : Vec<String,> = query_file_as!(TagRow, "sql/projects/get_tags.sql", r.id)
    .fetch_all(&pool,)
    .await
    .map_err(|e| ServerFnError::new(e.to_string(),),)?
    .into_iter()
    .map(|t| t.tag,)
    .collect();

  // Stored only. Fetching a missing README used to happen here, which put a call to github.com —
  // with a ten-second timeout — inside the server's render of this page, and is the reason the
  // detail route was rendered on the client instead of the server. `fetch_project_readme` does it
  // after the page is up.
  let readme_html = r.readme_html.clone().filter(|html| !html.is_empty(),);

  let screenshots = r.screenshots.as_ref().map_or_else(
    || {
      readme_html
        .as_ref()
        .map_or_else(Vec::new, |html| extract_images_from_html(html,),)
    },
    |s| split_tags(s,),
  );

  Ok(Some(ProjectDetail {
    id : r.id.unwrap_or(0,),
    title : r.title,
    slug : r.slug.unwrap_or_default(),
    description : r.description,
    status : r.status,
    repo_url : r.repo_url,
    live_url : r.live_url,
    featured : r.featured.unwrap_or(0,) != 0,
    sort_order : r.sort_order.unwrap_or(0,),
    created_at : r.created_at,
    readme_html,
    screenshots,
    tags,
  },),)
}

/// Fetch a project's README from GitHub, store it, and hand it back.
///
/// Called from the detail page after it renders, not during it. The stored copy is returned
/// without touching the network, so the second visit costs nothing.
///
/// This also fixes where the result was being written: `update_readme.sql` is
/// `SET readme_html = ? WHERE id = ?`, and the old call passed the id first, so every fetch updated
/// zero rows and failed silently. That is why a project's README was fetched again on every visit.
#[server]
pub async fn fetch_project_readme(slug : String,) -> Result<Option<String,>, ServerFnError,> {
  let pool = expect_context::<SqlitePool,>();

  let row = query_file_as!(DetailRow, "sql/projects/get_by_slug.sql", slug)
    .fetch_optional(&pool,)
    .await
    .map_err(|e| ServerFnError::new(e.to_string(),),)?;

  let Some(r,) = row else {
    return Ok(None,);
  };

  if let Some(html,) = r.readme_html.filter(|html| !html.is_empty(),) {
    return Ok(Some(html,),);
  }

  let Some(repo_url,) = r.repo_url else {
    return Ok(None,);
  };
  let Some(html,) = fetch_github_readme(&repo_url,).await else {
    return Ok(None,);
  };

  let _ = query_file!("sql/projects/update_readme.sql", html, r.id.unwrap_or(0,),)
    .execute(&pool,)
    .await;

  Ok(Some(html,),)
}

// ── GitHub README fetcher ───────────────────────────────────────────────────

#[cfg(feature = "ssr")]
async fn fetch_github_readme(repo_url : &str,) -> Option<String,> {
  let parts : Vec<&str,> = repo_url
    .trim_end_matches('/',)
    .rsplit('/',)
    .take(2,)
    .collect();
  if parts.len() < 2 {
    return None;
  }
  let (repo, owner,) = (parts[0], parts[1],);
  let raw_url = format!("https://raw.githubusercontent.com/{owner}/{repo}/HEAD/README.md");

  let client = Client::builder()
    .timeout(Duration::from_secs(10,),)
    .build()
    .ok()?;

  let resp = client.get(&raw_url,).send().await.ok()?;
  if !resp.status().is_success() {
    return None;
  }

  let md = resp.text().await.ok()?;

  let mut opts = Options::empty();
  opts.insert(Options::ENABLE_TABLES,);
  opts.insert(Options::ENABLE_STRIKETHROUGH,);
  opts.insert(Options::ENABLE_TASKLISTS,);
  opts.insert(Options::ENABLE_HEADING_ATTRIBUTES,);

  let parser = Parser::new_ext(&md, opts,);
  let mut out = String::new();
  html::push_html(&mut out, parser,);

  let base = format!("https://raw.githubusercontent.com/{owner}/{repo}/HEAD/");
  let out = out.replace("src=\"./", &format!("src=\"{base}"),);
  let out = out.replace("src=\"images/", &format!("src=\"{base}images/"),);
  let out = out.replace("src=\"assets/", &format!("src=\"{base}assets/"),);
  let out = out.replace("src=\"docs/", &format!("src=\"{base}docs/"),);

  let sanitized = ammonia::Builder::default()
    .add_tags(["img", "figure", "figcaption", "details", "summary",],)
    .add_tag_attributes("img", [
      "src", "alt", "title", "loading", "decoding", "width", "height",
    ],)
    .add_tag_attributes("a", ["href", "title",],)
    .url_schemes(["http", "https",].into(),)
    .url_relative(ammonia::UrlRelative::PassThrough,)
    .clean(&out,)
    .to_string();

  Some(sanitized,)
}

#[cfg(feature = "ssr")]
fn extract_images_from_html(html : &str,) -> Vec<String,> {
  let mut images = Vec::new();
  let mut rest = html;
  while let Some(start,) = rest.find("src=\"",) {
    let after = &rest[start + 5 ..];
    if let Some(end,) = after.find('"',) {
      let url = &after[.. end];
      if ["png", "jpg", "jpeg", "gif", "webp", "svg",]
        .iter()
        .any(|ext| {
          Path::new(url,)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case(ext,),)
        },)
      {
        images.push(url.to_string(),);
      }
      rest = &after[end ..];
    } else {
      break;
    }
  }
  images
}
