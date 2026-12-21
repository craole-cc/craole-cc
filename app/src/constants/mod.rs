pub mod build_info;
pub mod icons;
pub mod info;

pub use info::*;

pub mod prelude {
  pub use {
    super::{
      build_info::*,
      icons::prelude::*,
      info::*,
    },
    crate::prelude::*,
  };
}
