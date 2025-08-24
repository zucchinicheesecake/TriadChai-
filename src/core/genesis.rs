rust
use super::fractal::{FractalTriangle, TriangleState};
use super::geometry::Point;
use super::triangle::Triangle;
use rust_decimal::Decimal;
use rust_decimal::prelude::*;

/// Creates the initial equilateral triangle for the fractal generation.
pub fn create_genesis_triangle() -> FractalTriangle {
    // Define vertices for an equilateral triangle.
    // Using precise decimal values for accuracy.
    let v