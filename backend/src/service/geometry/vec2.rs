#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Vec2 {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }

    pub fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y)
    }

    pub fn scale(self, scalar: f64) -> Self {
        Self::new(self.x * scalar, self.y * scalar)
    }

    pub fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y
    }

    pub fn len(self) -> f64 {
        self.dot(self).sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f64 = 1e-9;

    #[track_caller]
    fn assert_approx(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() <= EPS,
            "expected {expected}, got {actual} (diff = {})",
            (actual - expected).abs()
        );
    }

    #[track_caller]
    fn assert_vec_approx(actual: Vec2, expected: Vec2) {
        assert_approx(actual.x, expected.x);
        assert_approx(actual.y, expected.y);
    }

    #[test]
    fn new_stores_coordinates() {
        let v = Vec2::new(3.5, -2.25);
        assert_eq!(v.x, 3.5);
        assert_eq!(v.y, -2.25);
    }

    #[test]
    fn add_combines_coordinates() {
        let v = Vec2::new(1.0, 2.0).add(Vec2::new(3.0, -5.0));
        assert_vec_approx(v, Vec2::new(4.0, -3.0));
    }

    #[test]
    fn add_with_zero_is_identity() {
        let v = Vec2::new(-7.0, 11.5);
        assert_vec_approx(v.add(Vec2::new(0.0, 0.0)), v);
    }

    #[test]
    fn sub_subtracts_coordinates() {
        let v = Vec2::new(1.0, 2.0).sub(Vec2::new(3.0, 5.0));
        assert_vec_approx(v, Vec2::new(-2.0, -3.0));
    }

    #[test]
    fn sub_is_anticommutative() {
        let a = Vec2::new(1.5, -4.0);
        let b = Vec2::new(-2.0, 0.5);
        assert_vec_approx(a.sub(b), b.sub(a).scale(-1.0));
    }

    #[test]
    fn scale_multiplies_both_coordinates() {
        let v = Vec2::new(2.0, -3.0);
        assert_vec_approx(v.scale(4.0), Vec2::new(8.0, -12.0));
        assert_vec_approx(v.scale(-0.5), Vec2::new(-1.0, 1.5));
    }

    #[test]
    fn scale_by_zero_gives_zero() {
        assert_eq!(Vec2::new(5.0, -9.0).scale(0.0), Vec2::new(0.0, 0.0));
    }

    #[test]
    fn dot_product_known_values() {
        assert_approx(Vec2::new(1.0, 2.0).dot(Vec2::new(3.0, 4.0)), 11.0);
        assert_approx(Vec2::new(1.0, 0.0).dot(Vec2::new(0.0, 1.0)), 0.0);
        assert_approx(Vec2::new(2.0, 2.0).dot(Vec2::new(-2.0, 2.0)), 0.0);
    }

    #[test]
    fn dot_product_is_symmetric() {
        let a = Vec2::new(-3.0, 7.5);
        let b = Vec2::new(2.0, -1.25);
        assert_approx(a.dot(b), b.dot(a));
    }

    #[test]
    fn dot_with_itself_is_squared_length() {
        let v = Vec2::new(3.0, 4.0);
        assert_approx(v.dot(v), 25.0);
    }

    #[test]
    fn len_matches_pythagorean_triple() {
        assert_approx(Vec2::new(3.0, 4.0).len(), 5.0);
        assert_approx(Vec2::new(-3.0, -4.0).len(), 5.0);
        assert_approx(Vec2::new(5.0, 12.0).len(), 13.0);
    }

    #[test]
    fn len_of_zero_is_zero() {
        assert_eq!(Vec2::new(0.0, 0.0).len(), 0.0);
    }

    #[test]
    fn len_of_unit_axes_is_one() {
        assert_approx(Vec2::new(1.0, 0.0).len(), 1.0);
        assert_approx(Vec2::new(0.0, 1.0).len(), 1.0);
    }
}
