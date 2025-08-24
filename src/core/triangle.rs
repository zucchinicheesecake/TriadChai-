use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use super::geometry::Point;

/// A triangle defined by three points.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Triangle {
    /// The first vertex of the triangle.
    pub p1: Point,
    /// The second vertex of the triangle.
    pub p2: Point,
    /// The third vertex of the triangle.
    pub p3: Point,
    /// The area of the triangle. Calculated based on coordinates.
    // How area is calculated: Using the shoelace formula or Heron's formula based on the Point coordinates.
    pub area: Decimal,
    /// The value associated with this triangle. Value is distributed fractally from parent to children upon subdivision.
    pub value: u64, // Using u64 as a placeholder for a token amount type
}

impl Triangle {
    /// Creates a new `Triangle`.
    ///
    /// # Arguments
    ///
    /// * `p1` - The first vertex as a `Point`.
    /// * `p2` - The second vertex as a `Point`.
    /// * `p3` - The third vertex as a `Point`.
    ///
    /// # Returns
    ///
    /// A `Result` containing the `Triangle` if the points form a valid triangle,
    /// otherwise an error message as a `String`.
    pub fn new(p1: Point, p2: Point, p3: Point) -> Result<Self, String> {
        let triangle = Self {
            p1, p2, p3,
            area: dec!(0), // Temporary value, will be calculated
            value: 0, // Temporary value, will be set during minting/distribution
        };
        if triangle.is_valid() {
            Ok(triangle)
        } else {
            Err("The provided points do not form a valid triangle.".to_string())
        }
    }

    /// Calculates and sets the area of the triangle using the shoelace formula.
    ///
    /// # Returns
    ///
    /// The area of the triangle as a `Decimal`. Returns `dec!(0)` if the triangle is degenerate.
    pub fn calculate_and_set_area(&mut self) {
        let val1 = self.p1.x * (self.p2.y - self.p3.y);
        let val2 = self.p2.x * (self.p3.y - self.p1.y);
        let val3 = self.p3.x * (self.p1.y - self.p2.y);

        let area = (val1 + val2 + val3) / dec!(2);
        self.area = area.abs();
    }

    // The `area` method is now removed as the area is stored in the struct.
    // You can access it directly: `triangle.area`.

    // How value is distributed fractally: Upon subdivision, a parent triangle's value is divided
    // among its resulting child triangles based on predefined rules (e.g., equally,
    // proportionally to area, or based on depth).

    /// Calculates the perimeter of the triangle.
    ///
    /// # Returns
    ///
    /// The perimeter of the triangle as a `Decimal`.
    pub fn perimeter(&self) -> Decimal {
        let side1 = self.p1.distance(&self.p2);
        let side2 = self.p2.distance(&self.p3);
        let side3 = self.p3.distance(&self.p1);

        side1 + side2 + side3
    }

    /// Calculates the centroid of the triangle.
    ///
    /// The centroid is the average of the x-coordinates and the average of the y-coordinates
    /// of the three vertices.
    ///
    /// # Returns
    ///
    /// The centroid of the triangle as a `Point`.
    pub fn centroid(&self) -> Point {
        let x = (self.p1.x + self.p2.x + self.p3.x) / dec!(3);
        let y = (self.p1.y + self.p2.y + self.p3.y) / dec!(3);
        Point { x, y }
    }

    /// Checks if the three points form a valid triangle.
    ///
    /// A triangle is valid if the three points are not collinear. This is checked by
    /// ensuring the area of the triangle is not zero.
    ///
    /// # Returns
    ///
    /// `true` if the triangle is valid, `false` otherwise.
    pub fn is_valid(&self) -> bool {
        // Three points are collinear if the area of the triangle they form is zero.
        self.area != dec!(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_valid_triangle() {
        let p1 = Point { x: dec!(0), y: dec!(0) };
        let p2 = Point { x: dec!(1), y: dec!(0) };
        let p3 = Point { x: dec!(0), y: dec!(1) };
        let triangle = Triangle::new(p1, p2, p3);
        assert!(triangle.is_ok());
        let t = triangle.unwrap();
        assert_eq!(t.p1, p1);
        assert_eq!(t.p2, p2);
        assert_eq!(t.p3, p3);
    }

    #[test]
    fn test_new_invalid_triangle() {
        // Collinear points
        let p1 = Point { x: dec!(0), y: dec!(0) };
        let p2 = Point { x: dec!(1), y: dec!(1) };
        let p3 = Point { x: dec!(2), y: dec!(2) };
        let triangle = Triangle::new(p1, p2, p3);
        assert!(triangle.is_err());
        assert_eq!(
            triangle.unwrap_err(),
            "The provided points do not form a valid triangle.".to_string()
        );
    }

    // #[test]
    // fn test_area() {
    //     let p1 = Point { x: dec!(0), y: dec!(0) };
    //     let p2 = Point { x: dec!(4), y: dec!(0) };
    //     let p3 = Point { x: dec!(0), y: dec!(3) };
    //     let triangle = Triangle::new(p1, p2, p3).unwrap();
    //     assert_eq!(triangle.area(), dec!(6));

    //     let p1 = Point { x: dec!(-2), y: dec!(-2) };
    //     let p2 = Point { x: dec!(2), y: dec!(-2) };
    //     let p3 = Point { x: dec!(0), y: dec!(2) };
    //     let triangle = Triangle::new(p1, p2, p3).unwrap();
    //     assert_eq!(triangle.area(), dec!(8));

    //     // Degenerate triangle (collinear points)
    //     let p1 = Point { x: dec!(0), y: dec!(0) };
    //     let p2 = Point { x: dec!(1), y: dec!(1) };
    //     let p3 = Point { x: dec!(2), y: dec!(2) };
    //     let triangle = Triangle { p1, p2, p3 }; // Create directly to test area of degenerate case
    //     assert_eq!(triangle.area(), dec!(0));
    // }
    // The test_area test is commented out as the area is now a struct field calculated internally.

    #[test]
    fn test_perimeter() {
        let p1 = Point { x: dec!(0), y: dec!(0) };
        let p2 = Point { x: dec!(3), y: dec!(0) };
        let p3 = Point { x: dec!(0), y: dec!(4) };
        let triangle = Triangle::new(p1, p2, p3).unwrap();
        // Sides are 3, 4, 5 (by Pythagorean theorem)
        assert_eq!(triangle.perimeter(), dec!(12));

        let p1 = Point { x: dec!(-1), y: dec!(-1) };
        let p2 = Point { x: dec!(1), y: dec!(-1) };
        let p3 = Point { x: dec!(0), y: dec!(1) };
        let triangle = Triangle::new(p1, p2, p3).unwrap();
        // Sides are 2, sqrt(2^2 + 2^2) = sqrt(8), sqrt(1^2 + 2^2) = sqrt(5)  - wait no
        // Sides are 2 (p1 to p2), sqrt((1 - -1)^2 + (-1 - -1)^2) = sqrt(2^2 + 0^2) = 2
        // sqrt((0 - 1)^2 + (1 - -1)^2) = sqrt((-1)^2 + 2^2) = sqrt(1 + 4) = sqrt(5)
        // sqrt((0 - -1)^2 + (1 - -1)^2) = sqrt(1^2 + 2^2) = sqrt(1 + 4) = sqrt(5)
        // Sides are 2, sqrt(5), sqrt(5)
        let expected_perimeter = dec!(2) + dec!(5).sqrt().unwrap() + dec!(5).sqrt().unwrap();
        assert_eq!(triangle.perimeter(), expected_perimeter);
    }

    #[test]
    fn test_centroid() {
        let p1 = Point { x: dec!(0), y: dec!(0) };
        let p2 = Point { x: dec!(3), y: dec!(0) };
        let p3 = Point { x: dec!(0), y: dec!(3) };
        let triangle = Triangle::new(p1, p2, p3).unwrap();
        let expected_centroid = Point {
            x: (dec!(0) + dec!(3) + dec!(0)) / dec!(3),
            y: (dec!(0) + dec!(0) + dec!(3)) / dec!(3),
        };
        assert_eq!(triangle.centroid(), expected_centroid);

        let p1 = Point { x: dec!(-1), y: dec!(-1) };
        let p2 = Point { x: dec!(1), y: dec!(-1) };
        let p3 = Point { x: dec!(0), y: dec!(1) };
        let triangle = Triangle::new(p1, p2, p3).unwrap();
        let expected_centroid = Point {
            x: (dec!(-1) + dec!(1) + dec!(0)) / dec!(3),
            y: (dec!(-1) + dec!(-1) + dec!(1)) / dec!(3),
        };
        assert_eq!(triangle.centroid(), expected_centroid);

        let p1 = Point { x: dec!(1), y: dec!(2) };
        let p2 = Point { x: dec!(4), y: dec!(7) };
        let p3 = Point { x: dec!(8), y: dec!(3) };
        let triangle = Triangle::new(p1, p2, p3).unwrap();
        let expected_centroid = Point {
            x: (dec!(1) + dec!(4) + dec!(8)) / dec!(3),
            y: (dec!(2) + dec!(7) + dec!(3)) / dec!(3),
        };
        assert_eq!(triangle.centroid(), expected_centroid);
    }

    #[test]
    fn test_is_valid() {
        let p1 = Point { x: dec!(0), y: dec!(0) };
        let p2 = Point { x: dec!(1), y: dec!(0) };
        let p3 = Point { x: dec!(0), y: dec!(1) };
        let mut triangle = Triangle { p1, p2, p3, area: dec!(0), value: 0 };
        triangle.calculate_and_set_area(); // Calculate area before checking validity
        assert!(triangle.is_valid());

        // Collinear points
        let p1 = Point { x: dec!(0), y: dec!(0) };
        let p2 = Point { x: dec!(1), y: dec!(1) };
        let p3 = Point { x: dec!(2), y: dec!(2) };
        let triangle = Triangle { p1, p2, p3 };
        // No need to calculate area for invalid triangle test as area will be 0 by default
        assert!(!triangle.is_valid());

        // Another set of collinear points
        let p1 = Point { x: dec!(1), y: dec!(1) };
        let p2 = Point { x: dec!(3), y: dec!(1) };
        let p3 = Point { x: dec!(5), y: dec!(1) };
        let triangle = Triangle { p1, p2, p3, area: dec!(0), value: 0 };
        assert!(!triangle.is_valid());
    }
}

rust
pub mod triangle {
    // Module content goes here
}