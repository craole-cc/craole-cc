pub mod icons;
pub mod info;

pub use info::*;

pub mod prelude {
  pub use {
    super::{
      icons::prelude::*,
      info::*,
    },
    crate::prelude::*,
  };
}
