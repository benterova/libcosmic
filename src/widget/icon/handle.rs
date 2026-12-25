// Copyright 2023 System76 <info@system76.com>
// SPDX-License-Identifier: MPL-2.0

use super::Icon;
use crate::widget::{image, svg};
use std::borrow::Cow;
use std::collections::HashSet;
use std::ffi::OsStr;
use std::fs::File;
use std::hash::Hash;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

#[must_use]
#[derive(Clone, Debug, Hash, derive_setters::Setters)]
pub struct Handle {
    pub symbolic: bool,
    #[setters(skip)]
    pub data: Data,
    /// Set for handles made from an icon name, so they can follow icon theme changes.
    #[setters(skip)]
    pub(super) source: Option<Source>,
}

impl Handle {
    /// Wrap an image or SVG handle. Use [`from_name`](super::from_name) for themed icons.
    #[inline]
    pub fn new(symbolic: bool, data: Data) -> Self {
        Self {
            symbolic,
            data,
            source: None,
        }
    }

    #[inline]
    pub fn icon(self) -> Icon {
        super::icon(self)
    }

    /// The same handle, re-resolved if the icon theme changed since it was created.
    #[must_use]
    pub fn refreshed(self) -> Self {
        match &self.source {
            Some(source) if source.theme != crate::icon_theme::default() => {
                source.named.clone().handle()
            }
            _ => self,
        }
    }
}

#[derive(Clone, Debug, Hash)]
pub(super) struct Source {
    pub named: super::named::Named,
    pub theme: String,
}

#[must_use]
#[derive(Clone, Debug, Hash)]
pub enum Data {
    // Name(Named),
    Image(image::Handle),
    Svg(svg::Handle),
}

enum SvgSource {
    Path,
    Bytes(Vec<u8>),
}

/// Files that turned out to be raster images. Icons are resolved each time a view is built,
/// so without this list each of them would be opened and read each time.
static RASTER_FILES: LazyLock<Mutex<HashSet<PathBuf>>> = LazyLock::new(Mutex::default);
const MAX_RASTER_FILES: usize = 1024;

fn is_known_raster(path: &Path) -> bool {
    RASTER_FILES.lock().unwrap().contains(path)
}

fn remember_raster(path: &Path) {
    let mut files = RASTER_FILES.lock().unwrap();
    if files.len() >= MAX_RASTER_FILES {
        files.clear();
    }
    files.insert(path.to_owned());
}

fn svg_source(path: &Path) -> Option<SvgSource> {
    if path
        .extension()
        .and_then(OsStr::to_str)
        .is_some_and(|extension| extension.eq_ignore_ascii_case("svg"))
    {
        return Some(SvgSource::Path);
    }

    if is_known_raster(path) {
        return None;
    }

    let Ok(mut file) = File::open(path) else {
        return None;
    };

    let Ok(metadata) = file.metadata() else {
        return None;
    };
    const MAX_SVG_SIZE: u64 = 16 * 1024 * 1024;
    if !metadata.file_type().is_file() || metadata.len() > MAX_SVG_SIZE {
        return None;
    }

    let mut prefix = [0; 32];
    let Ok(length) = file.read(&mut prefix) else {
        return None;
    };
    let prefix = &prefix[..length];

    if ::image::guess_format(prefix).is_ok() {
        remember_raster(path);
        return None;
    }

    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    bytes.extend_from_slice(prefix);
    if file.read_to_end(&mut bytes).is_err() {
        return None;
    }

    let document = roxmltree::Document::parse(std::str::from_utf8(&bytes).ok()?).ok()?;
    (document.root_element().tag_name().name() == "svg").then_some(SvgSource::Bytes(bytes))
}

/// Create an icon handle from its path.
pub fn from_path(path: PathBuf) -> Handle {
    Handle {
        symbolic: path
            .file_stem()
            .and_then(OsStr::to_str)
            .is_some_and(|name| name.ends_with("-symbolic")),
        data: match svg_source(&path) {
            Some(SvgSource::Path) => Data::Svg(svg::Handle::from_path(path)),
            Some(SvgSource::Bytes(bytes)) => Data::Svg(svg::Handle::from_memory(bytes)),
            None => Data::Image(image::Handle::from_path(path)),
        },
        source: None,
    }
}

/// Create an image handle from memory.
pub fn from_raster_bytes(
    bytes: impl Into<Cow<'static, [u8]>>
    + std::convert::AsRef<[u8]>
    + std::marker::Send
    + std::marker::Sync
    + 'static,
) -> Handle {
    fn inner(bytes: Cow<'static, [u8]>) -> Handle {
        Handle {
            symbolic: false,
            data: match bytes {
                Cow::Owned(b) => Data::Image(image::Handle::from_bytes(b)),
                Cow::Borrowed(b) => Data::Image(image::Handle::from_bytes(b)),
            },
            source: None,
        }
    }

    inner(bytes.into())
}

/// Create an image handle from RGBA data, where you must define the width and height.
pub fn from_raster_pixels(
    width: u32,
    height: u32,
    pixels: impl Into<Cow<'static, [u8]>>
    + std::convert::AsRef<[u8]>
    + std::marker::Send
    + std::marker::Sync,
) -> Handle {
    fn inner(width: u32, height: u32, pixels: Cow<'static, [u8]>) -> Handle {
        Handle {
            symbolic: false,
            data: match pixels {
                Cow::Owned(pixels) => Data::Image(image::Handle::from_rgba(width, height, pixels)),
                Cow::Borrowed(pixels) => {
                    Data::Image(image::Handle::from_rgba(width, height, pixels))
                }
            },
            source: None,
        }
    }

    inner(width, height, pixels.into())
}

/// Create a SVG handle from memory.
pub fn from_svg_bytes(bytes: impl Into<Cow<'static, [u8]>>) -> Handle {
    Handle {
        symbolic: false,
        data: Data::Svg(svg::Handle::from_memory(bytes)),
        source: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_raster_files_are_remembered() {
        let folder = std::env::temp_dir().join(format!("cosmic-icon-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let raster = folder.join("raster.png");
        let vector = folder.join("vector.png");
        std::fs::write(&raster, b"\x89PNG\r\n\x1a\n").unwrap();
        std::fs::write(&vector, "<svg xmlns=\"http://www.w3.org/2000/svg\"/>").unwrap();

        for _ in 0..2 {
            assert!(matches!(from_path(raster.clone()).data, Data::Image(_)));
            assert!(matches!(from_path(vector.clone()).data, Data::Svg(_)));
        }
        assert!(is_known_raster(&raster));
        assert!(!is_known_raster(&vector));
        // A file that is not there yet is looked at again
        let missing = folder.join("missing");
        assert!(matches!(from_path(missing.clone()).data, Data::Image(_)));
        assert!(!is_known_raster(&missing));

        std::fs::remove_dir_all(folder).unwrap();
    }
}
