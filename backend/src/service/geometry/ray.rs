use crate::service::geometry::vec2::Vec2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ray {
    pub origin: Vec2,
    pub dir: Vec2,
    pub max_distance: f64,
}

impl Ray {
    /// Отражает луч от поверхности в точке `point` с нормалью `normal`:
    /// `D' = D - 2 * (D · N) * N`.
    pub fn reflect(&self, point: Vec2, normal: Vec2) -> Self {
        let dir = self.dir.sub(normal.scale(2.0 * self.dir.dot(normal)));

        Self {
            origin: point,
            dir,
            max_distance: self.max_distance,
        }
    }
}
