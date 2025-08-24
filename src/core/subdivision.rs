rust
use super::fractal::{FractalTriangle, TriangleState};
use super::geometry::Point;
use super::triangle::Triangle;
use rust_decimal::Decimal;
use uuid::Uuid;

// Error type for subdivision
#[derive(Debug)]
pub enum SubdivisionError {
    InvalidTriangle,
}

/// Subdivides a FractalTriangle into three new FractalTriangle children.
///
/// This function calculates the midpoints of the edges of the input triangle
/// and uses them to create three new triangles, leaving a central void.
///
/// # Arguments
///
/// * `parent`: The `FractalTriangle` to subdivide.
///
/// # Returns
///
/// A `Result` containing a `Vec<FractalTriangle>` with the three child triangles
/// if successful, or a `SubdivisionError` if the input triangle is invalid.
pub fn subdivide_triangle(parent: &mut FractalTriangle) -> Result<Vec<FractalTriangle>, SubdivisionError> {
    if !parent.triangle.is_valid() {
        return Err(SubdivisionError::InvalidTriangle);
    }

    let v1 = &parent.triangle.v1;
    let v2 = &parent.triangle.v2;
    let v3 = &parent.triangle.v3;

    // Calculate midpoints of the edges
    let m12 = Point::midpoint(v1, v2);
    let m23 = Point::midpoint(v2, v3);
    let m31 = Point::midpoint(v3, v1);

    // Create the three new triangles
    let child1_id = Uuid::new_v4();
    let child2_id = Uuid::new_v4();
    let child3_id = Uuid::new_v4();

    let child1_triangle = Triangle {
        v1: v1.clone(),
        v2: m12.clone(),
        v3: m31.clone(),
    };

    let child2_triangle = Triangle {
        v1: m12.clone(),
        v2: v2.clone(),
        v3: m23.clone(),
    };

    let child3_triangle = Triangle {
        v1: m31.clone(),
        v2: m23.clone(),
        v3: v3.clone(),
    };

    // Create FractalTriangle instances for the children
    let child1 = FractalTriangle {
        id: child1_id,
        triangle: child1_triangle,
        state: TriangleState::Active,
        depth: parent.depth + 1,
        parent_id: Some(parent.id),
        children_ids: Vec::new(),
    };

    let child2 = FractalTriangle {
        id: child2_id,
        triangle: child2_triangle,
        state: TriangleState::Active,
        depth: parent.depth + 1,
        parent_id: Some(parent.id),
        children_ids: Vec::new(),
    };

    let child3 = FractalTriangle {
        id: child3_id,
        triangle: child3_triangle,
        state: TriangleState::Active,
        depth: parent.depth + 1,
        parent_id: Some(parent.id),
        children_ids: Vec::new(),
    };

    // Update the parent's state and children IDs
    parent.state = TriangleState::Subdivided;
    parent.children_ids.push(child1_id);
    parent.children_ids.push(child2_id);
    parent.children_ids.push(child3_id);

    Ok(vec![child1, child2, child3])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::genesis::create_genesis_triangle;
    use rust_decimal_macros::dec;

    #[test]
    fn test_subdivide_triangle() {
        let mut genesis_triangle = create_genesis_triangle();
        let children = subdivide_triangle(&mut genesis_triangle).expect("Subdivision failed");

        assert_eq!(children.len(), 3);
        assert_eq!(genesis_triangle.state, TriangleState::Subdivided);
        assert_eq!(genesis_triangle.children_ids.len(), 3);

        // Basic checks on child triangles (more detailed checks would involve
        // verifying the exact vertex coordinates based on the genesis triangle)
        for child in &children {
            assert_eq!(child.depth, 1);
            assert_eq!(child.state, TriangleState::Active);
            assert_eq!(child.parent_id, Some(genesis_triangle.id));
            assert!(child.triangle.is_valid());

            // Check area relationship (each child should have 1/4 the area of the parent)
            let parent_area = genesis_triangle.triangle.area();
            let child_area = child.triangle.area();
            assert!((child_area - parent_area / dec!(4.0)).abs() < dec!(0.00000001));
        }

        // Further checks on specific child vertex coordinates (example for the top child)
        let top_child = &children[0]; // Assuming the first child is the top one

        // Get expected midpoint coordinates based on genesis triangle vertices
        let expected_m12 = Point::midpoint(&genesis_triangle.triangle.v1, &genesis_triangle.triangle.v2);
        let expected_m31 = Point::midpoint(&genesis_triangle.triangle.v3, &genesis_triangle.triangle.v1);

        assert_eq!(top_child.triangle.v1, genesis_triangle.triangle.v1);
        assert_eq!(top_child.triangle.v2, expected_m12);
        assert_eq!(top_child.triangle.v3, expected_m31);
    }

    #[test]
    fn test_subdivide_invalid_triangle() {
        let invalid_triangle = Triangle {
            v1: Point { x: dec!(0.0), y: dec!(0.0) },
            v2: Point { x: dec!(1.0), y: dec!(0.0) },
            v3: Point { x: dec!(1.0), y: dec!(0.0) }, // Duplicate point
        };
        let mut fractal_invalid_triangle = FractalTriangle {
            id: Uuid::new_v4(),
            triangle: invalid_triangle,
            state: TriangleState::Genesis,
            depth: 0,
            parent_id: None,
            children_ids: Vec::new(),
        };

        let result = subdivide_triangle(&mut fractal_invalid_triangle);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), SubdivisionError::InvalidTriangle));
        assert_eq!(fractal_invalid_triangle.state, TriangleState::Genesis); // State should not change
        assert_eq!(fractal_invalid_triangle.children_ids.len(), 0); // No children added
    }
}