//! Palette Lookup Table (LUT) models.
#![forbid(unsafe_code)]

use cel_tlv::ColorRgba;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A named color swatch in the palette.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Swatch {
    pub index: u16,
    pub name: String,
    pub color: ColorRgba,
    pub tag: Option<String>,
}

/// Dynamic Palette LUT supporting up to 4095 swatches.
/// Swatch 0 is reserved for transparent/empty.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Palette {
    pub name: String,
    swatches: HashMap<u16, Swatch>,
}

impl Default for Palette {
    fn default() -> Self {
        Self::new("Default Cel Palette")
    }
}

impl Palette {
    pub fn new(name: impl Into<String>) -> Self {
        let mut palette = Self {
            name: name.into(),
            swatches: HashMap::new(),
        };

        // Standard default animation starter swatches:
        // 1: Black Ink Contour
        let _ = palette.set_swatch(1, "Ink_Black", ColorRgba::BLACK, Some("linework".into()));
        // 2: White Base Paint
        let _ = palette.set_swatch(2, "Paint_White", ColorRgba::WHITE, Some("base".into()));
        // 3: Skin Base
        let _ = palette.set_swatch(
            3,
            "Skin_Tone",
            ColorRgba::new(0.98, 0.82, 0.72, 1.0),
            Some("character".into()),
        );
        // 4: Shadow Skin
        let _ = palette.set_swatch(
            4,
            "Skin_Shadow",
            ColorRgba::new(0.85, 0.65, 0.58, 1.0),
            Some("character".into()),
        );

        palette
    }

    pub fn len(&self) -> usize {
        self.swatches.len()
    }

    pub fn is_empty(&self) -> bool {
        self.swatches.is_empty()
    }

    pub fn get_swatch(&self, index: u16) -> Option<&Swatch> {
        self.swatches.get(&index)
    }

    pub fn get_color(&self, index: u16) -> ColorRgba {
        if index == 0 {
            ColorRgba::TRANSPARENT
        } else {
            self.swatches
                .get(&index)
                .map(|s| s.color)
                .unwrap_or(ColorRgba::TRANSPARENT)
        }
    }

    pub fn set_swatch(
        &mut self,
        index: u16,
        name: impl Into<String>,
        color: ColorRgba,
        tag: Option<String>,
    ) -> Result<(), &'static str> {
        if index == 0 || index > 4095 {
            return Err("swatch index must be between 1 and 4095");
        }
        self.swatches.insert(
            index,
            Swatch {
                index,
                name: name.into(),
                color,
                tag,
            },
        );
        Ok(())
    }

    pub fn all_swatches(&self) -> Vec<Swatch> {
        let mut list: Vec<Swatch> = self.swatches.values().cloned().collect();
        list.sort_by_key(|s| s.index);
        list
    }
}
