rust
use crate::core::triangle::Triangle;
use crate::core::geometry::Point;
use rust_decimal::Decimal;
use rust_decimal::prelude::*;

// Tolerance for floating-point comparisons
const EPSILON: Decimal = Decimal::from_scientific("1E-9").unwrap();

/// Verifies if a triangle is equilateral within a given tolerance.
pub fn is_equilateral(triangle: &Triangle) -> bool {
    let side1 = triangle.v1.distance(&triangle.v2);
    let side2 = triangle.v2.distance(&triangle.v3);
    let side3 = triangle.v3.distance(&triangle.v1);

    (side1 - side2).abs() < EPSILON && (side2 - side3).abs() < EPSILON
}

/// Verifies if a triangle's side lengths maintain proper scaling ratios relative to its parent.
/// Assumes a standard Sierpinski subdivision where child sides are half the parent side.
pub fn has_proper_scaling(parent: &Triangle, child: &Triangle) -> bool {
    let parent_side = parent.v1.distance(&parent.v2); // Assuming equilateral
    let child_side = child.v1.distance(&child.v2); // Assuming equilateral

    (child_side * Decimal::from(2) - parent_side).abs() < EPSILON
}

/// Verifies if a child triangle is correctly positioned relative to its parent based on Sierpinski subdivision rules.
/// This is a simplified check and might need more robust implementation depending on how children vertices are generated.
pub fn has_valid_parent_child_relationship(parent: &Triangle, child: &Triangle) -> bool {
    // A more complete implementation would check if the child's vertices are midpoints of the parent's sides
    // or the central point, depending on which of the three child triangles it is.
    // For a basic check, we can verify scaling.
    has_proper_scaling(parent, child)
}

/// Performs a basic geometric proof system to ensure fractal integrity at a given depth.
/// This involves checking equilateral property and scaling for all triangles at that depth.
/// In a real system, this would likely traverse the fractal tree.
pub fn verify_fractal_integrity_at_depth(triangles_at_depth: &[Triangle], parent_triangle_example: Option<&Triangle>) -> bool {
    if triangles_at_depth.is_empty() {
        return true; // No triangles at this depth to verify
    }

    for triangle in triangles_at_depth {
        if !is_equilateral(triangle) {
            return false; // All triangles at this depth should be equilateral
        }
        if let Some(parent) = parent_triangle_example {
            if !has_proper_scaling(parent, triangle) {
                 return false; // Check scaling against an example parent
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::*;

    // Helper function to create a simple equilateral triangle
    fn create_equilateral_triangle(side_length: Decimal) -> Triangle {
        let half_side = side_length / Decimal::from(2);
        let height = side_length * dec!(0.8660254); // Approximation of sqrt(3)/2
        Triangle {
            v1: Point { x: dec!(0), y: dec!(0) },
            v2: Point { x: side_length, y: dec!(0) },
            v3: Point { x: half_side, y: height },
        }
    }

    #[test]
    fn test_is_equilateral() {
        let equilateral_tri = create_equilateral_triangle(dec!(10));
        assert!(is_equilateral(&equilateral_tri));

        let non_equilateral_tri = Triangle {
            v1: Point { x: dec!(0), y: dec!(0) },
            v2: Point { x: dec!(10), y: dec!(0) },
            v3: Point { x: dec!(5), y: dec!(8) }, // Not quite equilateral
        };
        assert!(!is_equilateral(&non_equilateral_tri));
    }

    #[test]
    fn test_has_proper_scaling() {
        let parent = create_equilateral_triangle(dec!(10));
        let child = create_equilateral_triangle(dec!(5));
        let oversized_child = create_equilateral_triangle(dec!(6));

        assert!(has_proper_scaling(&parent, &child));
        assert!(!has_proper_scaling(&parent, &oversized_child));
    }

    #[test]
    fn test_has_valid_parent_child_relationship() {
        let parent = create_equilateral_triangle(dec!(10));
        let child = create_equilateral_triangle(dec!(5)); // This is a basic check based on scaling

        assert!(has_valid_parent_child_relationship(&parent, &child));
    }

    #[test]
    fn test_verify_fractal_integrity_at_depth() {
        let parent = create_equilateral_triangle(dec!(10));
        let child1 = create_equilateral_triangle(dec!(5));
        let child2 = create_equilateral_triangle(dec!(5));
        let non_equilateral_child = Triangle {
            v1: Point { x: dec!(0), y: dec!(0) },
            v2: Point { x: dec!(5), y: dec!(0) },
            v3: Point { x: dec!(2.5), y: dec!(4) },
        };

        let valid_triangles = vec![child1.clone(), child2.clone()];
        assert!(verify_fractal_integrity_at_depth(&valid_triangles, Some(&parent)));

        let invalid_triangles_equilateral = vec![child1, non_equilateral_child.clone()];
        assert!(!verify_fractal_integrity_at_depth(&invalid_triangles_equilateral, Some(&parent)));

        let invalid_triangles_scaling = vec![create_equilateral_triangle(dec!(6))];
         assert!(!verify_fractal_integrity_at_depth(&invalid_triangles_scaling, Some(&parent)));

        let empty_list: Vec<Triangle> = vec![];
        assert!(verify_fractal_integrity_at_depth(&empty_list, Some(&parent)));
    }
}