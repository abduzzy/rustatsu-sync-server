/// What an import changes, or would change.
#[derive(Debug, Default, PartialEq)]
pub struct ImportSummary {
    /// When the backup was made, in Unix epoch milliseconds.
    pub created_at: Option<i64>,
    pub history: SectionSummary,
    pub categories: SectionSummary,
    pub favourites: SectionSummary,
    /// Favourites left out because their category is nowhere to be found.
    pub favourites_without_category: usize,
    /// Parts of the file that this server can't store.
    pub skipped_sections: Vec<String>,
}

#[derive(Debug, Default, PartialEq)]
pub struct SectionSummary {
    pub added: usize,
    /// Only history: the backup had a newer reading position.
    pub updated: usize,
    /// Deleted on the server, back again.
    pub restored: usize,
    pub unchanged: usize,
}

pub struct ExportedBackup {
    pub file: Vec<u8>,
    /// Unix epoch milliseconds.
    pub created_at: i64,
}
