mod contact;
mod disciplines;
mod hero;
mod highlights;
mod personal;
mod view;

pub use {
  contact::*,
  disciplines::*,
  experience::*,
  hero::*,
  highlights::*,
  personal::*,
  projects::*,
  tech::*,
  view::*,
};

pub mod _prelude {
  pub use {
    super::*,
    crate::prelude::*,
  };
}

pub mod prelude {
  pub use super::{
    Contact,
    Home as HomePage,
  };
}
