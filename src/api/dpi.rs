//! Logical and physical pixel types.
//!
//! `Size` and `Position` serialize in the shape Tauri's IPC layer expects:
//! `{ "Logical": { "width": …, "height": … } }` and `{ "Physical": { "x": …, "y": … } }`.

use serde::{Deserialize, Serialize};

fn round_to_pixel(value: f64) -> f64 {
    value.round()
}

/// A size in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct LogicalSize {
    pub width: f64,
    pub height: f64,
}

impl LogicalSize {
    pub fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }

    pub fn to_physical(self, scale_factor: f64) -> PhysicalSize {
        PhysicalSize::new(self.width * scale_factor, self.height * scale_factor)
    }
}

/// A size in physical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PhysicalSize {
    pub width: f64,
    pub height: f64,
}

impl PhysicalSize {
    pub fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }

    pub fn to_logical(self, scale_factor: f64) -> LogicalSize {
        LogicalSize::new(self.width / scale_factor, self.height / scale_factor)
    }

    /// Round to whole pixels, halves away from zero, matching Tauri 2.13.
    pub fn round(self) -> Self {
        Self::new(round_to_pixel(self.width), round_to_pixel(self.height))
    }
}

/// A position in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct LogicalPosition {
    pub x: f64,
    pub y: f64,
}

impl LogicalPosition {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn to_physical(self, scale_factor: f64) -> PhysicalPosition {
        PhysicalPosition::new(self.x * scale_factor, self.y * scale_factor)
    }

    pub fn round(self) -> Self {
        Self::new(round_to_pixel(self.x), round_to_pixel(self.y))
    }
}

/// A position in physical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PhysicalPosition {
    pub x: f64,
    pub y: f64,
}

impl PhysicalPosition {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn to_logical(self, scale_factor: f64) -> LogicalPosition {
        LogicalPosition::new(self.x / scale_factor, self.y / scale_factor)
    }

    pub fn round(self) -> Self {
        Self::new(round_to_pixel(self.x), round_to_pixel(self.y))
    }
}

/// A size that serializes as a `tauri::Size`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Size {
    Logical { width: f64, height: f64 },
    Physical { width: f64, height: f64 },
}

impl From<LogicalSize> for Size {
    fn from(size: LogicalSize) -> Self {
        Self::Logical {
            width: size.width,
            height: size.height,
        }
    }
}

impl From<PhysicalSize> for Size {
    fn from(size: PhysicalSize) -> Self {
        Self::Physical {
            width: size.width,
            height: size.height,
        }
    }
}

impl Size {
    pub fn to_logical(self, scale_factor: f64) -> LogicalSize {
        match self {
            Self::Logical { width, height } => LogicalSize::new(width, height),
            Self::Physical { width, height } => {
                PhysicalSize::new(width, height).to_logical(scale_factor)
            }
        }
    }

    pub fn to_physical(self, scale_factor: f64) -> PhysicalSize {
        match self {
            Self::Physical { width, height } => PhysicalSize::new(width, height),
            Self::Logical { width, height } => {
                LogicalSize::new(width, height).to_physical(scale_factor)
            }
        }
    }
}

/// A position that serializes as a `tauri::Position`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Position {
    Logical { x: f64, y: f64 },
    Physical { x: f64, y: f64 },
}

impl From<LogicalPosition> for Position {
    fn from(position: LogicalPosition) -> Self {
        Self::Logical {
            x: position.x,
            y: position.y,
        }
    }
}

impl From<PhysicalPosition> for Position {
    fn from(position: PhysicalPosition) -> Self {
        Self::Physical {
            x: position.x,
            y: position.y,
        }
    }
}

/// One logical or physical pixel length, used by size constraints.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Pixel {
    Logical(f64),
    Physical(f64),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_halves_away_from_zero() {
        assert_eq!(
            PhysicalSize::new(1.5, -1.5).round(),
            PhysicalSize::new(2.0, -2.0)
        );
        assert_eq!(
            LogicalPosition::new(-0.5, 0.4).round(),
            LogicalPosition::new(-1.0, 0.0)
        );
    }

    #[test]
    fn size_serializes_as_tagged_ipc_object() {
        let value = serde_json::to_value(Size::from(LogicalSize::new(10.0, 20.0))).unwrap();
        assert_eq!(
            value,
            serde_json::json!({ "Logical": { "width": 10.0, "height": 20.0 } })
        );
        let value = serde_json::to_value(Position::from(PhysicalPosition::new(1.0, 2.0))).unwrap();
        assert_eq!(
            value,
            serde_json::json!({ "Physical": { "x": 1.0, "y": 2.0 } })
        );
    }
}
