rust
use crate::core::errors::AddressError;
use std::str::FromStr;

/// Represents a hierarchical address for a triangle within the fractal.
/// The address is a sequence of u32 values, where each value represents the
/// index of the child triangle (0, 1, or 2) at a given level of subdivision.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TriangleAddress(Vec<u32>);

impl TriangleAddress {
    /// Creates a new `TriangleAddress` from a vector of child indices.
    ///
    /// # Arguments
    ///
    /// * `path` - A vector of u32 values representing the path.
    ///
    /// # Returns
    ///
    /// A new `TriangleAddress`.
    ///
    /// # Errors
    ///
    /// Returns an `AddressError::InvalidPath` if any index in the path is greater than 2.
    pub fn new(path: Vec<u32>) -> Result<Self, AddressError> {
        if path.iter().any(|&idx| idx > 2) {
            return Err(AddressError::InvalidPath);
        }
        Ok(TriangleAddress(path))
    }

    /// Returns the depth of the address (the number of levels in the path).
    pub fn depth(&self) -> usize {
        self.0.len()
    }

    /// Returns a reference to the underlying path vector.
    pub fn path(&self) -> &Vec<u32> {
        &self.0
    }

    /// Appends a child index to the address to create a new child address.
    ///
    /// # Arguments
    ///
    /// * `child_index` - The index of the child (0, 1, or 2).
    ///
    /// # Returns
    ///
    /// A new `TriangleAddress` representing the child.
    ///
    /// # Errors
    ///
    /// Returns an `AddressError::InvalidChildIndex` if the child index is greater than 2.
    pub fn child(&self, child_index: u32) -> Result<Self, AddressError> {
        if child_index > 2 {
            return Err(AddressError::InvalidChildIndex);
        }
        let mut new_path = self.0.clone();
        new_path.push(child_index);
        Ok(TriangleAddress(new_path))
    }
}

impl FromStr for TriangleAddress {
    type Err = AddressError;

    /// Parses a string representation of a triangle address (e.g., "0.1.2.0") into a `TriangleAddress`.
    ///
    /// # Arguments
    ///
    /// * `s` - The string to parse.
    ///
    /// # Returns
    ///
    /// A `Result` containing the parsed `TriangleAddress` or an `AddressError` if parsing fails.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            return Ok(TriangleAddress(vec![])); // Represents the genesis triangle
        }
        let path: Result<Vec<u32>, _> = s.split('.').map(|segment| segment.parse::<u32>()).collect();
        match path {
            Ok(path_vec) => {
                if path_vec.iter().any(|&idx| idx > 2) {
                    Err(AddressError::InvalidPathSegment)
                } else {
                    Ok(TriangleAddress(path_vec))
                }
            }
            Err(_) => Err(AddressError::InvalidFormat),
        }
    }
}

impl std::fmt::Display for TriangleAddress {
    /// Formats the `TriangleAddress` as a string (e.g., "0.1.2.0").
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.0.is_empty() {
            write!(f, "") // Represents the genesis triangle
        } else {
            write!(
                f,
                "{}",
                self.0
                    .iter()
                    .map(|&id| id.to_string())
                    .collect::<Vec<String>>()
                    .join(".")
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_triangle_address() {
        let address = TriangleAddress::new(vec![0, 1, 2]).unwrap();
        assert_eq!(address.path(), &vec![0, 1, 2]);
        assert_eq!(address.depth(), 3);
    }

    #[test]
    fn test_new_triangle_address_invalid() {
        let address = TriangleAddress::new(vec![0, 3, 1]);
        assert!(address.is_err());
        assert_eq!(address.unwrap_err(), AddressError::InvalidPath);
    }

    #[test]
    fn test_child_address() {
        let parent = TriangleAddress::new(vec![0, 1]).unwrap();
        let child = parent.child(2).unwrap();
        assert_eq!(child.path(), &vec![0, 1, 2]);
    }

    #[test]
    fn test_child_address_invalid() {
        let parent = TriangleAddress::new(vec![0, 1]).unwrap();
        let child = parent.child(3);
        assert!(child.is_err());
        assert_eq!(child.unwrap_err(), AddressError::InvalidChildIndex);
    }

    #[test]
    fn test_from_str_valid() {
        let address_str = "0.1.2";
        let address = TriangleAddress::from_str(address_str).unwrap();
        assert_eq!(address.path(), &vec![0, 1, 2]);
    }

    #[test]
    fn test_from_str_genesis() {
        let address_str = "";
        let address = TriangleAddress::from_str(address_str).unwrap();
        assert_eq!(address.path(), &vec![]);
    }

    #[test]
    fn test_from_str_invalid_segment() {
        let address_str = "0.4.1";
        let address = TriangleAddress::from_str(address_str);
        assert!(address.is_err());
        assert_eq!(address.unwrap_err(), AddressError::InvalidPathSegment);
    }

    #[test]
    fn test_from_str_invalid_format() {
        let address_str = "0-1-2";
        let address = TriangleAddress::from_str(address_str);
        assert!(address.is_err());
        assert_eq!(address.unwrap_err(), AddressError::InvalidFormat);
    }

    #[test]
    fn test_display() {
        let address = TriangleAddress::new(vec![0, 1, 2]).unwrap();
        assert_eq!(format!("{}", address), "0.1.2");
    }

    #[test]
    fn test_display_genesis() {
        let address = TriangleAddress::new(vec![]).unwrap();
        assert_eq!(format!("{}", address), "");
    }
}