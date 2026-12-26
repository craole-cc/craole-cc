pub use crate::prelude::*;

use std::{
  sync::atomic::{
    AtomicU64,
    Ordering,
  },
  time::{
    SystemTime,
    UNIX_EPOCH,
  },
};


#[derive(Debug, Clone, Serialize, Deserialize,)]
pub struct Media {
  pub id :         i64,
  pub title :      String,
  pub slug :       String,
  pub caption :    Option<String,>,
  pub media_type : String,
  pub file_path :  String,
  pub alt_text :   String,
  pub width :      Option<i64,>,
  pub height :     Option<i64,>,
  pub sort_order : i64,
  pub taken_at :   Option<String,>,
  pub created_at : String,
  pub tags :       Vec<String,>,
}

impl Media {
  /// The path to render in an `<img>`.
  ///
  /// Content may name a file this site serves or, for entries that predate
  /// self-hosting, a remote URL. Prefixing `/` onto an absolute URL turns it into
  /// `//host`, which a browser reads as a different origin — that is how a random
  /// draw of the gallery produced 404s.
  #[must_use]
  pub fn src(&self,) -> String {
    let path = self.file_path.trim();
    if path.starts_with("http://",) || path.starts_with("https://",) || path.starts_with("//",) {
      return path.to_owned();
    }
    let trimmed = path.trim_start_matches('/');
    format!("/{trimmed}")
  }

  /// The same photograph at the grid rendition (`…-1600.jpg` → `…-800.jpg`).
  ///
  /// Anything that does not follow the naming convention is returned unchanged,
  /// so an entry that predates it still renders — one remote URL rather than a
  /// broken tile.
  #[must_use]
  pub fn thumbnail(&self,) -> String {
    let src = self.src();
    match src.strip_suffix("-1600.jpg",) {
      | Some(stem,) => format!("{stem}-800.jpg"),
      | None => src,
    }
  }
}

fn split_tags(raw : &str,) -> Vec<String,> {
  if raw.is_empty() {
    vec![]
  } else {
    raw.split(',',).map(str::to_string,).collect()
  }
}

#[server(ListMedia)]
pub async fn list_media() -> Result<Vec<Media,>, ServerFnError,> {
  #[derive(FromRow,)]
  struct Row {
    id :         i64,
    title :      String,
    slug :       String,
    caption :    Option<String,>,
    media_type : String,
    file_path :  String,
    alt_text :   String,
    width :      Option<i64,>,
    height :     Option<i64,>,
    sort_order : i64,
    taken_at :   Option<String,>,
    created_at : String,
    tags :       String,
  }
  let pool = expect_context::<SqlitePool,>();
  let rows = query_file_as!(Row, "sql/media/list.sql")
    .fetch_all(&pool,)
    .await
    .map_err(|e| ServerFnError::new(e.to_string(),),)?;
  Ok(
    rows
      .into_iter()
      .map(|r| Media {
        id :         r.id,
        title :      r.title,
        slug :       r.slug,
        caption :    r.caption,
        media_type : r.media_type,
        file_path :  r.file_path,
        alt_text :   r.alt_text,
        width :      r.width,
        height :     r.height,
        sort_order : r.sort_order,
        taken_at :   r.taken_at,
        created_at : r.created_at,
        tags :       split_tags(&r.tags,),
      },)
      .collect(),
  )
}

/// Four photographs drawn at random, for the home page.
///
/// The draw happens here rather than in the browser: the resource's value is
/// serialised into the HTML and reused during hydration, so both sides show the
/// same four. A client-side shuffle would paint one set and then swap it for
/// another a moment later.
///
/// It reuses `list_media` rather than adding a query, so the checked-in sqlx
/// offline cache keeps describing every statement the crate can emit.
#[server(ListFeaturedArt)]
pub async fn list_featured_art(limit : i64,) -> Result<Vec<Media,>, ServerFnError,> {
  let mut items = list_media().await?;
  if items.len() <= 1 {
    return Ok(items);
  }
  items = shuffled(items, next_seed(),);
  items.truncate(usize::try_from(limit.max(0,),).unwrap_or(usize::MAX,),);
  Ok(items)
}

/// Fisher–Yates over a seed the caller supplies, so the draw can be tested.
///
/// A xorshift rather than a random-number dependency: picking four of fifteen
/// photographs needs a draw that is not the same every time, not one that resists
/// an adversary.
fn shuffled(mut items : Vec<Media,>, seed : u64,) -> Vec<Media,> {
  // xorshift64 is stuck at zero, so the state can never be.
  let mut state = seed | 1;
  for index in (1 .. items.len()).rev() {
    state ^= state << 13;
    state ^= state >> 7;
    state ^= state << 17;
    let modulo = u64::try_from(index,).unwrap_or(u64::MAX,) + 1;
    let swap = usize::try_from(state % modulo,).unwrap_or(0,);
    items.swap(index, swap,);
  }
  items
}

/// A seed that differs between requests in the same instant: the clock alone can
/// repeat, and two visitors rendering the same second should not see the same
/// four photographs because of it.
fn next_seed() -> u64 {
  static COUNTER : AtomicU64 = AtomicU64::new(0,);
  let clock = SystemTime::now()
    .duration_since(UNIX_EPOCH,)
    .map_or(0x9E37_79B9_7F4A_7C15, |elapsed| {
      u64::try_from(elapsed.as_nanos(),).unwrap_or(u64::MAX,)
    },);
  clock ^ COUNTER.fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::Relaxed,)
}

#[server(GetMediaBySlug)]
pub async fn get_media_by_slug(slug : String,) -> Result<Option<Media,>, ServerFnError,> {
  #[derive(FromRow,)]
  struct Row {
    id :         i64,
    title :      String,
    slug :       String,
    caption :    Option<String,>,
    media_type : String,
    file_path :  String,
    alt_text :   String,
    width :      Option<i64,>,
    height :     Option<i64,>,
    sort_order : i64,
    taken_at :   Option<String,>,
    created_at : String,
    tags :       String,
  }
  let pool = expect_context::<SqlitePool,>();
  let row = query_file_as!(Row, "sql/media/get_by_id.sql", slug)
    .fetch_optional(&pool,)
    .await
    .map_err(|e| ServerFnError::new(e.to_string(),),)?;
  Ok(row.map(|r| Media {
    id :         r.id,
    title :      r.title,
    slug :       r.slug,
    caption :    r.caption,
    media_type : r.media_type,
    file_path :  r.file_path,
    alt_text :   r.alt_text,
    width :      r.width,
    height :     r.height,
    sort_order : r.sort_order,
    taken_at :   r.taken_at,
    created_at : r.created_at,
    tags :       split_tags(&r.tags,),
  },),)
}

#[server(SearchMedia)]
pub async fn search_media(query : String,) -> Result<Vec<Media,>, ServerFnError,> {
  #[derive(FromRow,)]
  struct Row {
    id :         i64,
    title :      String,
    slug :       String,
    caption :    Option<String,>,
    media_type : String,
    file_path :  String,
    alt_text :   String,
    width :      Option<i64,>,
    height :     Option<i64,>,
    sort_order : i64,
    taken_at :   Option<String,>,
    created_at : String,
    tags :       String,
  }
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
  let rows = query_file_as!(Row, "sql/media/search.sql", fts_query)
    .fetch_all(&pool,)
    .await
    .map_err(|e| ServerFnError::new(e.to_string(),),)?;
  Ok(
    rows
      .into_iter()
      .map(|r| Media {
        id :         r.id,
        title :      r.title,
        slug :       r.slug,
        caption :    r.caption,
        media_type : r.media_type,
        file_path :  r.file_path,
        alt_text :   r.alt_text,
        width :      r.width,
        height :     r.height,
        sort_order : r.sort_order,
        taken_at :   r.taken_at,
        created_at : r.created_at,
        tags :       split_tags(&r.tags,),
      },)
      .collect(),
  )
}

#[server(ListMediaByTag)]
pub async fn list_media_by_tag(tag : String,) -> Result<Vec<Media,>, ServerFnError,> {
  #[derive(FromRow,)]
  struct Row {
    id :         i64,
    title :      String,
    slug :       String,
    caption :    Option<String,>,
    media_type : String,
    file_path :  String,
    alt_text :   String,
    width :      Option<i64,>,
    height :     Option<i64,>,
    sort_order : i64,
    taken_at :   Option<String,>,
    created_at : String,
    tags :       String,
  }
  let pool = expect_context::<SqlitePool,>();
  let rows = query_file_as!(Row, "sql/media/list_by_tag.sql", tag)
    .fetch_all(&pool,)
    .await
    .map_err(|e| ServerFnError::new(e.to_string(),),)?;
  Ok(
    rows
      .into_iter()
      .map(|r| Media {
        id :         r.id,
        title :      r.title,
        slug :       r.slug,
        caption :    r.caption,
        media_type : r.media_type,
        file_path :  r.file_path,
        alt_text :   r.alt_text,
        width :      r.width,
        height :     r.height,
        sort_order : r.sort_order,
        taken_at :   r.taken_at,
        created_at : r.created_at,
        tags :       split_tags(&r.tags,),
      },)
      .collect(),
  )
}

/// Media filtered by multiple tags (AND logic — must have ALL tags).
/// Tags are passed as a comma-separated string: "Landscape,Jamaica"
#[server(ListMediaByTags)]
pub async fn list_media_by_tags(tags : String,) -> Result<Vec<Media,>, ServerFnError,> {
  #[derive(FromRow,)]
  struct Row {
    id :         i64,
    title :      String,
    slug :       String,
    caption :    Option<String,>,
    media_type : String,
    file_path :  String,
    alt_text :   String,
    width :      Option<i64,>,
    height :     Option<i64,>,
    sort_order : i64,
    taken_at :   Option<String,>,
    created_at : String,
    tags :       String,
  }
  let pool = expect_context::<SqlitePool,>();
  let rows = query_file_as!(Row, "sql/media/list_by_tags.sql", tags)
    .fetch_all(&pool,)
    .await
    .map_err(|e| ServerFnError::new(e.to_string(),),)?;
  Ok(
    rows
      .into_iter()
      .map(|r| Media {
        id :         r.id,
        title :      r.title,
        slug :       r.slug,
        caption :    r.caption,
        media_type : r.media_type,
        file_path :  r.file_path,
        alt_text :   r.alt_text,
        width :      r.width,
        height :     r.height,
        sort_order : r.sort_order,
        taken_at :   r.taken_at,
        created_at : r.created_at,
        tags :       split_tags(&r.tags,),
      },)
      .collect(),
  )
}

#[server(ListMediaTags)]
pub async fn list_media_tags() -> Result<Vec<String,>, ServerFnError,> {
  #[derive(FromRow,)]
  struct Row {
    tag : String,
  }
  let pool = expect_context::<SqlitePool,>();
  let rows = query_file_as!(Row, "sql/media/list_tags.sql")
    .fetch_all(&pool,)
    .await
    .map_err(|e| ServerFnError::new(e.to_string(),),)?;
  Ok(rows.into_iter().map(|r| r.tag,).collect(),)
}

#[server(ListRelatedMedia)]
pub async fn list_related_media(slug : String,) -> Result<Vec<Media,>, ServerFnError,> {
  #[derive(FromRow,)]
  struct Row {
    id :               i64,
    title :            String,
    slug :             String,
    caption :          Option<String,>,
    media_type :       String,
    file_path :        String,
    alt_text :         String,
    width :            Option<i64,>,
    height :           Option<i64,>,
    sort_order :       i64,
    taken_at :         Option<String,>,
    created_at :       String,
    tags :             String,
    shared_tag_count : i64,
    same_shoot :       i64,
  }
  let pool = expect_context::<SqlitePool,>();
  let rows = query_file_as!(Row, "sql/media/list_related.sql", slug)
    .fetch_all(&pool,)
    .await
    .map_err(|e| ServerFnError::new(e.to_string(),),)?;
  Ok(
    rows
      .into_iter()
      .map(|r| Media {
        id :         r.id,
        title :      r.title,
        slug :       r.slug,
        caption :    r.caption,
        media_type : r.media_type,
        file_path :  r.file_path,
        alt_text :   r.alt_text,
        width :      r.width,
        height :     r.height,
        sort_order : r.sort_order,
        taken_at :   r.taken_at,
        created_at : r.created_at,
        tags :       split_tags(&r.tags,),
      },)
      .collect(),
  )
}

#[cfg(test)]
mod tests {
  use super::{
    Media,
    shuffled,
  };

  fn sample(count : usize,) -> Vec<Media,> {
    (0 .. count)
      .map(|index| Media {
        id :         i64::try_from(index,).unwrap_or(0,),
        title :      format!("photo {index}"),
        slug :       format!("photo-{index}"),
        caption :    None,
        media_type : "photo".to_owned(),
        file_path :  format!("/media/photo-{index}.jpg"),
        alt_text :   String::new(),
        width :      None,
        height :     None,
        sort_order : i64::try_from(index,).unwrap_or(0,),
        taken_at :   None,
        created_at : String::new(),
        tags :       vec![],
      },)
      .collect()
  }

  #[test]
  fn a_remote_path_is_left_alone() {
    let mut item = sample(1,).remove(0,);
    item.file_path = "https://images.unsplash.com/photo-123?w=800".to_owned();
    // Prefixing `/` here is what produced `/https://…` and a 404 per tile.
    assert_eq!(item.src(), "https://images.unsplash.com/photo-123?w=800",);
    assert_eq!(item.thumbnail(), item.src(),);
  }

  #[test]
  fn a_local_path_gains_exactly_one_slash() {
    let mut item = sample(1,).remove(0,);
    item.file_path = "media/art/reef-study-1600.jpg".to_owned();
    assert_eq!(item.src(), "/media/art/reef-study-1600.jpg",);
    item.file_path = "/media/art/reef-study-1600.jpg".to_owned();
    assert_eq!(item.src(), "/media/art/reef-study-1600.jpg",);
    // The grid asks for the small rendition of the same photograph.
    assert_eq!(item.thumbnail(), "/media/art/reef-study-800.jpg",);
  }

  #[test]
  fn keeps_every_photograph_exactly_once() {
    let drawn = shuffled(sample(15,), 0xDEAD_BEEF,);
    let mut slugs : Vec<_> = drawn.iter().map(|item| item.slug.clone(),).collect();
    slugs.sort();
    let mut expected : Vec<_> = sample(15,).iter().map(|item| item.slug.clone(),).collect();
    expected.sort();
    assert_eq!(slugs, expected,);
  }

  #[test]
  fn the_seed_decides_the_order() {
    // Same seed, same draw: a shuffle that ignored its seed would make the
    // "random" four as fixed as the curated order they replaced.
    let first : Vec<_> = shuffled(sample(15,), 7,).iter().map(|i| i.slug.clone(),).collect();
    let again : Vec<_> = shuffled(sample(15,), 7,).iter().map(|i| i.slug.clone(),).collect();
    assert_eq!(first, again,);

    let other : Vec<_> = shuffled(sample(15,), 8,).iter().map(|i| i.slug.clone(),).collect();
    assert_ne!(first, other,);
  }

  #[test]
  fn a_single_photograph_is_left_alone() {
    let drawn = shuffled(sample(1,), 42,);
    assert_eq!(drawn.len(), 1,);
    assert_eq!(drawn[0].slug, "photo-0",);
  }
}
