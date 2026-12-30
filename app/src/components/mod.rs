pub mod buttons;
pub mod dividers;
pub mod footer;
pub mod header;
pub mod meta;
pub mod search;

pub mod prelude {
  pub use super::{
    buttons::{
      BackLink,
      BackToTop,
    },
    dividers::Divider,
    footer::Footer,
    header::Header,
    meta::{
      SiteHead,
      page_title,
    },
    search::prelude::*,
  };
}