use pdf_gen::{FontData, SourceFile};

/// Macro that loads data from a file
/// In a debug build, this is done at runtime, for a release build this is
/// done at compile time.
macro_rules! include_filedata {
    ($path:expr) => {{ include_bytes!(concat!("../../../templates/", $path)) as &'static [u8] }};
}

/// Macro that loads data as a string from a file
/// In a debug build, this is done at runtime, for a release build this is
/// done at compile time.
macro_rules! include_strdata {
    ($path:expr) => {{ include_str!(concat!("../../../templates/", $path)) as &'static str }};
}

/// Load all sources available from the `templates/` directory (i.e. all typst
/// files).
pub(super) fn load_sources() -> &'static [SourceFile] {
    macro_rules! include_source {
        ($path:expr) => {
            SourceFile {
                path: $path,
                content: include_strdata!($path),
            }
        };
    }

    // We include each template file individually to make sure that all expected files
    // are available. We include these files into the binary in release mode, but
    // read them at runtime on initialization to allow more rapid development on the
    // typst files.
    &[
        include_source!("common/scripts.typ"),
        include_source!("common/style.typ"),
        include_source!("model-n-10-1.typ"),
        include_source!("model-n-10-1-inlegvel.typ"),
        include_source!("model-n-10-2.typ"),
        include_source!("model-n-29-1.typ"),
        include_source!("model-n-29-1-bijlage-1.typ"),
        include_source!("model-n-29-2.typ"),
        include_source!("model-n-29-2-bijlage-1.typ"),
        include_source!("model-n-29-2-bijlage-2.typ"),
        include_source!("model-na-14-1-versie-1.typ"),
        include_source!("model-na-14-1-versie-2.typ"),
        include_source!("model-na-14-2.typ"),
        include_source!("model-na-14-2-bijlage-1.typ"),
        include_source!("model-na-31-1.typ"),
        include_source!("model-na-31-1-inlegvel.typ"),
        include_source!("model-na-31-2.typ"),
        include_source!("model-na-31-2-bijlage-1.typ"),
        include_source!("model-na-31-2-inlegvel.typ"),
        include_source!("model-o-7.typ"),
        include_source!("model-p-2a.typ"),
        include_source!("model-p-22-2.typ"),
        include_source!("model-p-22-2-bijlage-1.typ"),
        #[cfg(test)]
        include_source!("test-teletex-charset.typ"),
        #[cfg(test)]
        include_source!("test-unsupported-chars.typ"),
    ]
}

/// Load all fonts available from the `fonts/` directory
pub(super) fn load_fonts() -> &'static [FontData] {
    macro_rules! include_font {
        ($path:literal) => {
            FontData(include_filedata!(concat!("fonts/", $path)))
        };
    }

    // We include each file individually to make sure that all expected files are available.
    // Note that these font files are only read at font index 0 (i.e. font files with multiple
    // fonts are not supported, split them up in separate files instead)
    // Typst also doesn't support variable fonts at this time, so we cannot use those either.
    &[
        include_font!("DM_Sans/DMSans-Bold.ttf"),
        include_font!("DM_Sans/DMSans-BoldItalic.ttf"),
        include_font!("DM_Sans/DMSans-ExtraBold.ttf"),
        include_font!("DM_Sans/DMSans-ExtraBoldItalic.ttf"),
        include_font!("DM_Sans/DMSans-Italic.ttf"),
        include_font!("DM_Sans/DMSans-Regular.ttf"),
        include_font!("Geist_Mono/GeistMono-Regular.otf"),
    ]
}
