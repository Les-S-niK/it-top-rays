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
    fn reflect_off_horizontal_surface_flips_vertical_component() {
        let ray = Ray {
            origin: Vec2::new(0.0, 0.0),
            dir: Vec2::new(1.0, -1.0),
            max_distance: 100.0,
        };

        let reflected = ray.reflect(Vec2::new(1.0, -1.0), Vec2::new(0.0, 1.0));

        assert_vec_approx(reflected.dir, Vec2::new(1.0, 1.0));
    }

    #[test]
    fn reflect_off_vertical_surface_flips_horizontal_component() {
        let ray = Ray {
            origin: Vec2::new(0.0, 0.0),
            dir: Vec2::new(1.0, 0.5),
            max_distance: 50.0,
        };

        let reflected = ray.reflect(Vec2::new(1.0, 0.5), Vec2::new(-1.0, 0.0));

        assert_vec_approx(reflected.dir, Vec2::new(-1.0, 0.5));
    }

    #[test]
    fn reflect_keeps_origin_point_and_max_distance() {
        let ray = Ray {
            origin: Vec2::new(1.0, 2.0),
            dir: Vec2::new(1.0, 0.0),
            max_distance: 42.5,
        };
        let point = Vec2::new(5.0, 2.0);

        let reflected = ray.reflect(point, Vec2::new(-1.0, 0.0));

        assert_eq!(reflected.origin, point);
        assert_eq!(reflected.max_distance, 42.5);
    }

    #[test]
    fn reflect_uses_unit_normal_formula() {
        let ray = Ray {
            origin: Vec2::new(0.0, 0.0),
            dir: Vec2::new(1.0, -1.0),
            max_distance: 10.0,
        };
        // Единичная нормаль под 45°.
        let s = std::f64::consts::FRAC_1_SQRT_2;
        let normal = Vec2::new(-s, s);

        let reflected = ray.reflect(Vec2::new(1.0, -1.0), normal);

        // D' = D - 2(D·N)N. D·N = -sqrt(2); D' = (1,-1) + 2*sqrt(2)*(-s,s) = (-1,1).
        assert_vec_approx(reflected.dir, Vec2::new(-1.0, 1.0));
    }

    #[test]
    fn reflect_preserves_direction_length() {
        let ray = Ray {
            origin: Vec2::new(0.0, 0.0),
            dir: Vec2::new(3.0, -4.0),
            max_distance: 100.0,
        };

        let reflected = ray.reflect(Vec2::new(1.0, 0.0), Vec2::new(0.0, 1.0));

        assert_approx(reflected.dir.len(), ray.dir.len());
    }

    #[test]
    fn reflect_twice_with_same_normal_restores_direction() {
        let ray = Ray {
            origin: Vec2::new(-1.0, 0.0),
            dir: Vec2::new(1.0, -2.0),
            max_distance: 10.0,
        };
        let normal = Vec2::new(0.0, 1.0);
        let point = Vec2::new(0.0, 0.0);

        let once = ray.reflect(point, normal);
        let twice = once.reflect(point, normal);

        assert_vec_approx(twice.dir, ray.dir);
        assert_eq!(twice.origin, point);
    }
}
