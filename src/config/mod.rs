// Copyright 2024 System76 <info@system76.com>
// SPDX-License-Identifier: MPL-2.0

//! Configurations available to libcosmic applications.

use crate::cosmic_theme::Density;
use cosmic_config::cosmic_config_derive::CosmicConfigEntry;
use cosmic_config::{Config, CosmicConfigEntry};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, RwLock};

/// ID for the `CosmicTk` config.
pub const ID: &str = "com.system76.CosmicTk";

pub static COSMIC_TK: LazyLock<RwLock<CosmicTk>> = LazyLock::new(|| {
    RwLock::new(
        CosmicTk::config()
            .map(|c| {
                CosmicTk::get_entry(&c).unwrap_or_else(|(errors, mode)| {
                    for why in errors.into_iter().filter(cosmic_config::Error::is_err) {
                        if let cosmic_config::Error::GetKey(_, err) = &why
                            && err.kind() == std::io::ErrorKind::NotFound
                        {
                            // No system default config installed; don't error
                            continue;
                        }
                        tracing::error!(?why, "CosmicTk config entry error");
                    }
                    mode
                })
            })
            .unwrap_or_default(),
    )
});

/// Apply the theme to other toolkits.
#[allow(clippy::missing_panics_doc)]
pub fn apply_theme_global() -> bool {
    COSMIC_TK.read().unwrap().apply_theme_global
}

/// Show minimize button in window header.
#[allow(clippy::missing_panics_doc)]
pub fn show_minimize() -> bool {
    COSMIC_TK.read().unwrap().show_minimize
}

/// Show maximize button in window header.
#[allow(clippy::missing_panics_doc)]
pub fn show_maximize() -> bool {
    COSMIC_TK.read().unwrap().show_maximize
}

/// Density of CSD/SSD header bars.
#[allow(clippy::missing_panics_doc)]
pub fn header_size() -> Density {
    COSMIC_TK.read().unwrap().header_size
}

static TABLET_MODE: LazyLock<AtomicBool> = LazyLock::new(|| {
    AtomicBool::new(
        TabletMode::config()
            .and_then(|config| cosmic_config::ConfigGet::get(&config, "tablet_mode"))
            .unwrap_or_default(),
    )
});

/// The smallest side of something a finger has to hit, in logical pixels.
pub const TOUCH_TARGET: f32 = 44.0;

/// Whether the compositor is in tablet mode: windows fill the screen, and fingers are
/// the usual input. It can change at any time, and the view is drawn again when it does.
#[must_use]
pub fn tablet_mode() -> bool {
    TABLET_MODE.load(Ordering::Relaxed)
}

/// Returns `touch` in tablet mode if it is larger, else `size`.
#[must_use]
pub fn touch_size<T: PartialOrd>(size: T, touch: T) -> T {
    if tablet_mode() && touch > size {
        touch
    } else {
        size
    }
}

pub(crate) fn set_tablet_mode(enabled: bool) {
    TABLET_MODE.store(enabled, Ordering::Relaxed);
}

/// ID for the compositor config, which has the switch for tablet mode.
pub(crate) const COMPOSITOR_ID: &str = "com.system76.CosmicComp";

/// The part of the compositor config that applications follow.
#[derive(Clone, CosmicConfigEntry, Debug, Default, Eq, PartialEq)]
#[version = 1]
pub struct TabletMode {
    pub tablet_mode: bool,
}

impl TabletMode {
    fn config() -> Result<Config, cosmic_config::Error> {
        Config::new(COMPOSITOR_ID, Self::VERSION)
    }
}

/// Interface density.
#[allow(clippy::missing_panics_doc)]
pub fn interface_density() -> Density {
    COSMIC_TK.read().unwrap().interface_density
}

#[derive(Clone, CosmicConfigEntry, Debug, Eq, PartialEq)]
#[version = 1]
pub struct CosmicTk {
    /// Apply the theme to other toolkits.
    pub apply_theme_global: bool,

    /// Show minimize button in window header.
    pub show_minimize: bool,

    /// Show maximize button in window header.
    pub show_maximize: bool,

    /// Density of CSD/SSD header bars.
    pub header_size: Density,

    /// Interface density.
    pub interface_density: Density,
}

impl Default for CosmicTk {
    fn default() -> Self {
        Self {
            apply_theme_global: false,
            show_minimize: true,
            show_maximize: true,
            header_size: Density::Standard,
            interface_density: Density::Standard,
        }
    }
}

impl CosmicTk {
    #[inline]
    pub fn config() -> Result<Config, cosmic_config::Error> {
        Config::new(ID, Self::VERSION)
    }
}
