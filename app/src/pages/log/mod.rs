mod archive;
mod featured;
mod filter;
mod header;
mod post;
mod utils;
mod view;

pub use {
  archive::*,
  featured::*,
  filter::*,
  header::*,
  hero::*,
  post::*,
  utils::*,
  view::*,
};

pub mod _prelude {
  pub use {
    super::{
      Archive,
      Featured,
      Filter,
      Header,
      render_markdown,
    },
    crate::prelude::*,
  };
}

pub mod prelude {
  pub use super::{
    Log as LogPage,
    Post as LogPost,
  };
}
