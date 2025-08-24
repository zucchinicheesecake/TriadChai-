use super::triangle::Triangle;
use uuid::Uuid;

#[derive(Debug, PartialEq)]
pub enum TriangleState {
    Genesis,
    Active,
    Subdivided,
    Void,
}

pub struct FractalTriangle {
    pub id: Uuid,
    pub triangle: Triangle,
    pub state: TriangleState,
    pub depth: usize,
    pub parent: Option<Uuid>,
    pub children: Vec<Uuid>,
}

impl FractalTriangle {
    pub fn new(triangle: Triangle, depth: usize, parent: Option<Uuid>) -> Self {
        FractalTriangle {
            id: Uuid::new_v4(),
            triangle,
            state: TriangleState::Active, // Initially Active
            depth,
            parent,
            children: Vec::new(),
        }
    }
}

rust
pub mod fractal {
    // Module contents will go here
}