rust
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GeometricProof {
    pub proof_data: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: Decimal,
    pub y: Decimal,
}

impl Point {
    pub fn new(x: Decimal, y: Decimal) -> Self {
        Point { x, y }
    }

    pub fn distance(&self, other: &Point) -> Decimal {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let distance_squared = dx * dx + dy * dy;
        distance_squared.sqrt().unwrap_or(dec!(0)) // Handle potential square root issues, though unlikely with positive input
    }

    pub fn midpoint(&self, other: &Point) -> Point {
        let mid_x = (self.x + other.x) / dec!(2);
        let mid_y = (self.y + other.y) / dec!(2);
        Point::new(mid_x, mid_y)
    }

    // Determines if a point lies inside a triangle using the barycentric coordinate method.
    // Assumes the triangle vertices are ordered in a consistent manner (e.g., counter-clockwise)
    // for correct orientation checks.
    pub fn triangle_intersection(&self, p1: &Point, p2: &Point, p3: &Point) -> bool {
        let d1 = sign(self, p1, p2);
        let d2 = sign(self, p2, p3);
        let d3 = sign(self, p3, p1);

        let has_neg = (d1 < dec!(0)) || (d2 < dec!(0)) || (d3 < dec!(0));
        let has_pos = (d1 > dec!(0)) || (d2 > dec!(0)) || (d3 > dec!(0));

        !(has_neg && has_pos) // True if no change in sign (point is on one side or boundary)
    }
}

// Helper function for triangle_intersection to determine the sign of the cross product.
fn sign(p1: &Point, p2: &Point, p3: &Point) -> Decimal {
    (p1.x - p3.x) * (p2.y - p3.y) - (p2.x - p3.x) * (p1.y - p3.y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_point_new() {
        let p = Point::new(dec!(1.0), dec!(2.0));
        assert_eq!(p.x, dec!(1.0));
        assert_eq!(p.y, dec!(2.0));
    }

    #[test]
    fn test_distance() {
        let p1 = Point::new(dec!(0.0), dec!(0.0));
        let p2 = Point::new(dec!(3.0), dec!(4.0));
        assert_eq!(p1.distance(&p2), dec!(5.0));

        let p3 = Point::new(dec!(-1.0), dec!(-1.0));
        let p4 = Point::new(dec!(1.0), dec!(1.0));
        assert_eq!(p3.distance(&p4), dec!(2.828427124746190097603377448)); // sqrt(8)
    }

    #[test]
    fn test_midpoint() {
        let p1 = Point::new(dec!(0.0), dec!(0.0));
        let p2 = Point::new(dec!(4.0), dec!(6.0));
        let midpoint = p1.midpoint(&p2);
        assert_eq!(midpoint, Point::new(dec!(2.0), dec!(3.0)));

        let p3 = Point::new(dec!(-1.0), dec!(-1.0));
        let p4 = Point::new(dec!(1.0), dec!(1.0));
        let midpoint2 = p3.midpoint(&p4);
        assert_eq!(midpoint2, Point::new(dec!(0.0), dec!(0.0)));
    }

    #[test]
    fn test_triangle_intersection() {
        let p1 = Point::new(dec!(0.0), dec!(0.0));
        let p2 = Point::new(dec!(10.0), dec!(0.0));
        let p3 = Point::new(dec!(5.0), dec!(10.0));

        let inside_point = Point::new(dec!(5.0), dec!(5.0));
        assert!(inside_point.triangle_intersection(&p1, &p2, &p3));

        let outside_point = Point::new(dec!(11.0), dec!(5.0));
        assert!(!outside_point.triangle_intersection(&p1, &p2, &p3));

        let on_edge_point = Point::new(dec!(5.0), dec!(0.0));
        assert!(on_edge_point.triangle_intersection(&p1, &p2, &p3));
    }
}