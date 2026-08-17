use crate::application::category::model::CategoryDto;
pub use crate::domain::library::model::{LibraryFavourite, LibraryHistory, LibraryManga};

pub struct FavouritesOutput {
    /// In the reader's order.
    pub categories: Vec<CategoryDto>,
    pub favourites: Vec<LibraryFavourite>,
}
