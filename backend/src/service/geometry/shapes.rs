use crate::service::geometry::ray::Ray;
use crate::service::geometry::vec2::Vec2;

/// Допуск на параллельность луча и отрезка: модуль синуса угла между ними (безразмерный).
const PARALLEL_EPS: f64 = 1e-12;

/// Допуск по расстоянию вдоль луча (в единицах сцены, пикселях).
const DISTANCE_EPS: f64 = 1e-9;

/// Допуск по параметру `u` на отрезке: доля его длины (безразмерный).
const SEGMENT_EPS: f64 = 1e-9;

/// Относительный допуск для дискриминанта квадратного уравнения (безразмерный).
const DISCRIMINANT_EPS: f64 = 1e-12;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hit {
    pub t: f64,
    pub point: Vec2,
    pub normal: Vec2,
}

fn cross(a: Vec2, b: Vec2) -> f64 {
    a.x * b.y - a.y * b.x
}

/// Пересечение луча с отрезком `[a, b]`.
///
/// Возвращает ближайшее попадание на расстоянии больше `DISTANCE_EPS` от начала луча;
/// `t` — параметр в исходной параметризации `point = ray.origin + t * ray.dir`.
/// Нормаль единичная, перпендикулярна отрезку и задаётся его направлением `a → b`
/// (левая нормаль), то есть не зависит от направления луча.
pub fn ray_segment(ray: &Ray, a: Vec2, b: Vec2) -> Option<Hit> {
    let dir_len = ray.dir.len();
    if !(dir_len > 0.0 && dir_len.is_finite()) {
        return None;
    }

    let segment = b.sub(a);
    let segment_len = segment.len();
    if !(segment_len > 0.0 && segment_len.is_finite()) {
        return None;
    }

    let dir = ray.dir.scale(1.0 / dir_len);
    let tangent = segment.scale(1.0 / segment_len);

    let sin_angle = cross(dir, tangent);
    if !(sin_angle.abs() > PARALLEL_EPS) {
        return None;
    }

    let to_a = a.sub(ray.origin);
    let distance = cross(to_a, tangent) / sin_angle;
    if !(distance > DISTANCE_EPS) {
        return None;
    }

    let u = cross(to_a, dir) / (segment_len * sin_angle);
    if !(u >= -SEGMENT_EPS && u <= 1.0 + SEGMENT_EPS) {
        return None;
    }

    let point = ray.origin.add(dir.scale(distance));
    let normal = Vec2::new(-tangent.y, tangent.x);

    Some(Hit {
        t: distance / dir_len,
        point,
        normal,
    })
}

/// Пересечение луча с окружностью с центром `center` и радиусом `radius`.
///
/// Возвращает ближайшее попадание на расстоянии больше `DISTANCE_EPS` от начала луча;
/// `t` — параметр в исходной параметризации `point = ray.origin + t * ray.dir`.
/// Нормаль равна `(P - C) / R` и направлена наружу от центра.
pub fn ray_circle(ray: &Ray, center: Vec2, radius: f64) -> Option<Hit> {
    if !(radius > 0.0 && radius.is_finite()) {
        return None;
    }

    let dir_len = ray.dir.len();
    if !(dir_len > 0.0 && dir_len.is_finite()) {
        return None;
    }

    let dir = ray.dir.scale(1.0 / dir_len);
    let oc = ray.origin.sub(center);
    let half_b = oc.dot(dir);
    let c = oc.dot(oc) - radius * radius;
    let discriminant = half_b * half_b - c;

    let scale = half_b * half_b + c.abs();
    let tolerance = DISCRIMINANT_EPS * scale;
    if !(discriminant >= -tolerance) {
        return None;
    }

    let sqrt_discriminant = discriminant.max(0.0).sqrt();

    // Устойчивая формула Виета: q = -b/2 - sign(b/2) * sqrt(D), второй корень — c / q.
    let q = if half_b >= 0.0 {
        -half_b - sqrt_discriminant
    } else {
        -half_b + sqrt_discriminant
    };
    let (t_near, t_far) = if q == 0.0 {
        (0.0, 0.0)
    } else {
        let other_root = c / q;
        if q <= other_root {
            (q, other_root)
        } else {
            (other_root, q)
        }
    };

    let distance = if t_near > DISTANCE_EPS {
        t_near
    } else if t_far > DISTANCE_EPS {
        t_far
    } else {
        return None;
    };

    let point = ray.origin.add(dir.scale(distance));
    let normal = point.sub(center).scale(1.0 / radius);

    Some(Hit {
        t: distance / dir_len,
        point,
        normal,
    })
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

    #[track_caller]
    fn assert_hit_geometry(ray: &Ray, hit: &Hit, expected_point: Vec2, expected_normal: Vec2) {
        // Точка попадания должна лежать на луче в исходной параметризации.
        assert_vec_approx(hit.point, ray.origin.add(ray.dir.scale(hit.t)));
        assert_vec_approx(hit.point, expected_point);
        assert_vec_approx(hit.normal, expected_normal);
    }

    fn ray(origin: Vec2, dir: Vec2) -> Ray {
        Ray {
            origin,
            dir,
            max_distance: f64::INFINITY,
        }
    }

    // -----------------------------------------------------------------------
    // Пересечение луча с отрезком
    // -----------------------------------------------------------------------

    mod segment {
        use super::*;

        #[test]
        fn hits_vertical_segment_perpendicularly() {
            let r = ray(Vec2::new(-5.0, 0.0), Vec2::new(1.0, 0.0));
            let a = Vec2::new(0.0, -1.0);
            let b = Vec2::new(0.0, 1.0);

            let hit = ray_segment(&r, a, b).expect("луч должен пересечь отрезок");

            assert_approx(hit.t, 5.0);
            assert_hit_geometry(&r, &hit, Vec2::new(0.0, 0.0), Vec2::new(-1.0, 0.0));
        }

        #[test]
        fn t_is_parameter_in_original_non_unit_direction() {
            let r = ray(Vec2::new(-5.0, 0.0), Vec2::new(2.0, 0.0));
            let a = Vec2::new(0.0, -1.0);
            let b = Vec2::new(0.0, 1.0);

            let hit = ray_segment(&r, a, b).expect("должно быть попадание");

            // В исходной параметризации point = origin + t * dir: -5 + 2t = 0 => t = 2.5.
            assert_approx(hit.t, 2.5);
            assert_vec_approx(hit.point, Vec2::new(0.0, 0.0));
        }

        #[test]
        fn normal_is_left_normal_of_segment_direction() {
            // Отрезок снизу вверх: касательная (0,1), левая нормаль (-1,0).
            let r = ray(Vec2::new(-5.0, 0.0), Vec2::new(1.0, 0.0));
            let hit_up = ray_segment(&r, Vec2::new(0.0, -1.0), Vec2::new(0.0, 1.0)).unwrap();
            assert_vec_approx(hit_up.normal, Vec2::new(-1.0, 0.0));

            // Тот же отрезок, но направление a → b вниз: касательная (0,-1), нормаль (1,0).
            let hit_down = ray_segment(&r, Vec2::new(0.0, 1.0), Vec2::new(0.0, -1.0)).unwrap();
            assert_vec_approx(hit_down.normal, Vec2::new(1.0, 0.0));
        }

        #[test]
        fn normal_does_not_depend_on_ray_direction() {
            let a = Vec2::new(0.0, -1.0);
            let b = Vec2::new(0.0, 1.0);

            let from_left =
                ray_segment(&ray(Vec2::new(-5.0, 0.0), Vec2::new(1.0, 0.0)), a, b).unwrap();
            let from_right =
                ray_segment(&ray(Vec2::new(5.0, 0.0), Vec2::new(-1.0, 0.0)), a, b).unwrap();

            assert_vec_approx(from_left.normal, from_right.normal);
        }

        #[test]
        fn normal_is_unit_length() {
            let r = ray(Vec2::new(-5.0, 1.0), Vec2::new(1.0, -0.3));
            let a = Vec2::new(0.0, -2.0);
            let b = Vec2::new(0.0, 3.0);

            let hit = ray_segment(&r, a, b).expect("должно быть попадание");

            assert_approx(hit.normal.len(), 1.0);
        }

        #[test]
        fn parallel_ray_returns_none() {
            // Луч и отрезок оба горизонтальны.
            let r = ray(Vec2::new(-5.0, 1.0), Vec2::new(1.0, 0.0));
            let a = Vec2::new(-1.0, 0.0);
            let b = Vec2::new(1.0, 0.0);

            assert_eq!(ray_segment(&r, a, b), None);
        }

        #[test]
        fn collinear_ray_and_segment_return_none() {
            let r = ray(Vec2::new(-5.0, 0.0), Vec2::new(1.0, 0.0));
            let a = Vec2::new(-1.0, 0.0);
            let b = Vec2::new(1.0, 0.0);

            assert_eq!(ray_segment(&r, a, b), None);
        }

        #[test]
        fn segment_not_crossed_by_ray_returns_none() {
            // Луч идёт в +x на высоте y=2, отрезок по x=0 от y=0 до y=1.
            let r = ray(Vec2::new(-5.0, 2.0), Vec2::new(1.0, 0.0));
            let a = Vec2::new(0.0, 0.0);
            let b = Vec2::new(0.0, 1.0);

            assert_eq!(ray_segment(&r, a, b), None);
        }

        #[test]
        fn intersection_before_segment_start_returns_none() {
            // Луч направлен в x=0, но на уровне y=0 проходит мимо отрезка y∈[1,3].
            let r = ray(Vec2::new(-5.0, 0.0), Vec2::new(1.0, 0.0));
            assert_eq!(ray_segment(&r, Vec2::new(0.0, 1.0), Vec2::new(0.0, 3.0)), None);
        }

        #[test]
        fn hit_behind_origin_returns_none() {
            let r = ray(Vec2::new(5.0, 0.0), Vec2::new(1.0, 0.0));
            let a = Vec2::new(0.0, -1.0);
            let b = Vec2::new(0.0, 1.0);

            assert_eq!(ray_segment(&r, a, b), None);
        }

        #[test]
        fn origin_on_segment_returns_none() {
            let r = ray(Vec2::new(0.0, 0.0), Vec2::new(1.0, 0.0));
            let a = Vec2::new(0.0, -1.0);
            let b = Vec2::new(0.0, 1.0);

            // Попадание на расстоянии 0 не считается (нужно > DISTANCE_EPS).
            assert_eq!(ray_segment(&r, a, b), None);
        }

        #[test]
        fn hits_at_segment_start_endpoint() {
            let r = ray(Vec2::new(-5.0, 0.0), Vec2::new(1.0, 0.0));
            let a = Vec2::new(0.0, 0.0);
            let b = Vec2::new(0.0, 5.0);

            let hit = ray_segment(&r, a, b).expect("попадание в конец отрезка допустимо");

            assert_approx(hit.t, 5.0);
            assert_vec_approx(hit.point, a);
        }

        #[test]
        fn hits_at_segment_end_endpoint() {
            let r = ray(Vec2::new(-5.0, 5.0), Vec2::new(1.0, 0.0));
            let a = Vec2::new(0.0, 0.0);
            let b = Vec2::new(0.0, 5.0);

            let hit = ray_segment(&r, a, b).expect("попадание во второй конец отрезка допустимо");

            assert_approx(hit.t, 5.0);
            assert_vec_approx(hit.point, b);
        }

        #[test]
        fn zero_length_segment_returns_none() {
            let r = ray(Vec2::new(-5.0, 0.0), Vec2::new(1.0, 0.0));
            let p = Vec2::new(0.0, 0.0);

            assert_eq!(ray_segment(&r, p, p), None);
        }

        #[test]
        fn zero_direction_returns_none() {
            let r = ray(Vec2::new(-5.0, 0.0), Vec2::new(0.0, 0.0));

            assert_eq!(
                ray_segment(&r, Vec2::new(0.0, -1.0), Vec2::new(0.0, 1.0)),
                None
            );
        }

        #[test]
        fn non_finite_direction_or_segment_returns_none() {
            let bad_ray = ray(Vec2::new(-5.0, 0.0), Vec2::new(f64::NAN, 0.0));
            assert_eq!(
                ray_segment(&bad_ray, Vec2::new(0.0, -1.0), Vec2::new(0.0, 1.0)),
                None
            );

            let good_ray = ray(Vec2::new(-5.0, 0.0), Vec2::new(1.0, 0.0));
            assert_eq!(
                ray_segment(&good_ray, Vec2::new(0.0, 0.0), Vec2::new(f64::INFINITY, 1.0)),
                None
            );
        }

        #[test]
        fn slanted_hit_has_correct_point() {
            // Луч из (-2, 0) в +x, наклонный отрезок из (0, -2) в (4, 2): y = x - 2.
            // Пересечение при y=0 -> x=2, расстояние 4.
            let r = ray(Vec2::new(-2.0, 0.0), Vec2::new(1.0, 0.0));
            let a = Vec2::new(0.0, -2.0);
            let b = Vec2::new(4.0, 2.0);

            let hit = ray_segment(&r, a, b).expect("должно быть попадание");

            assert_approx(hit.t, 4.0);
            assert_vec_approx(hit.point, Vec2::new(2.0, 0.0));

            // Касательная отрезка — (1,1)/sqrt2; левая нормаль — (-1,1)/sqrt2.
            let s = std::f64::consts::FRAC_1_SQRT_2;
            assert_vec_approx(hit.normal, Vec2::new(-s, s));
        }
    }

    // -----------------------------------------------------------------------
    // Пересечение луча с окружностью
    // -----------------------------------------------------------------------

    mod circle {
        use super::*;

        #[test]
        fn direct_hit_returns_near_intersection() {
            let r = ray(Vec2::new(-10.0, 0.0), Vec2::new(1.0, 0.0));
            let center = Vec2::new(0.0, 0.0);

            let hit = ray_circle(&r, center, 5.0).expect("должно быть попадание");

            assert_approx(hit.t, 5.0);
            assert_hit_geometry(&r, &hit, Vec2::new(-5.0, 0.0), Vec2::new(-1.0, 0.0));
        }

        #[test]
        fn normal_points_outward_from_center() {
            let center = Vec2::new(2.0, 3.0);
            let radius = 4.0;
            let r = ray(Vec2::new(2.0, -10.0), Vec2::new(0.0, 1.0));

            let hit = ray_circle(&r, center, radius).expect("должно быть попадание");

            assert_approx(hit.point.x, center.x);
            assert_approx(hit.point.y, center.y - radius);
            assert_vec_approx(hit.normal, Vec2::new(0.0, -1.0));
            assert_approx(hit.normal.len(), 1.0);
        }

        #[test]
        fn t_is_parameter_in_original_non_unit_direction() {
            let r = ray(Vec2::new(-10.0, 0.0), Vec2::new(2.0, 0.0));

            let hit = ray_circle(&r, Vec2::new(0.0, 0.0), 5.0).expect("должно быть попадание");

            // -10 + 2t = -5 => t = 2.5.
            assert_approx(hit.t, 2.5);
            assert_vec_approx(hit.point, Vec2::new(-5.0, 0.0));
        }

        #[test]
        fn origin_inside_circle_returns_far_intersection() {
            let r = ray(Vec2::new(0.0, 0.0), Vec2::new(1.0, 0.0));

            let hit = ray_circle(&r, Vec2::new(0.0, 0.0), 5.0)
                .expect("изнутри должен быть выход");

            assert_approx(hit.t, 5.0);
            assert_vec_approx(hit.point, Vec2::new(5.0, 0.0));
            assert_vec_approx(hit.normal, Vec2::new(1.0, 0.0));
        }

        #[test]
        fn origin_on_circle_surface_moving_inward_hits_far_side() {
            // Начало на поверхности, луч направлен внутрь: ожидается выход с другой стороны (t = 10).
            let r = ray(Vec2::new(-5.0, 0.0), Vec2::new(1.0, 0.0));

            let hit = ray_circle(&r, Vec2::new(0.0, 0.0), 5.0)
                .expect("луч, направленный внутрь из точки на окружности, должен её покинуть");

            assert_approx(hit.t, 10.0);
            assert_vec_approx(hit.point, Vec2::new(5.0, 0.0));
            assert_vec_approx(hit.normal, Vec2::new(1.0, 0.0));
        }

        #[test]
        fn origin_on_circle_surface_moving_outward_returns_none() {
            let r = ray(Vec2::new(-5.0, 0.0), Vec2::new(-1.0, 0.0));

            assert_eq!(ray_circle(&r, Vec2::new(0.0, 0.0), 5.0), None);
        }

        #[test]
        fn ray_missing_circle_returns_none() {
            let r = ray(Vec2::new(-10.0, 6.0), Vec2::new(1.0, 0.0));

            assert_eq!(ray_circle(&r, Vec2::new(0.0, 0.0), 5.0), None);
        }

        #[test]
        fn tangent_ray_touches_circle_once() {
            let r = ray(Vec2::new(-10.0, 5.0), Vec2::new(1.0, 0.0));

            let hit = ray_circle(&r, Vec2::new(0.0, 0.0), 5.0).expect("касание — это попадание");

            assert_approx(hit.t, 10.0);
            assert_vec_approx(hit.point, Vec2::new(0.0, 5.0));
            assert_vec_approx(hit.normal, Vec2::new(0.0, 1.0));
        }

        #[test]
        fn circle_behind_ray_returns_none() {
            let r = ray(Vec2::new(10.0, 0.0), Vec2::new(1.0, 0.0));

            assert_eq!(ray_circle(&r, Vec2::new(0.0, 0.0), 5.0), None);
        }

        #[test]
        fn zero_radius_returns_none() {
            let r = ray(Vec2::new(-10.0, 0.0), Vec2::new(1.0, 0.0));

            assert_eq!(ray_circle(&r, Vec2::new(0.0, 0.0), 0.0), None);
        }

        #[test]
        fn negative_radius_returns_none() {
            let r = ray(Vec2::new(-10.0, 0.0), Vec2::new(1.0, 0.0));

            assert_eq!(ray_circle(&r, Vec2::new(0.0, 0.0), -5.0), None);
        }

        #[test]
        fn non_finite_radius_or_direction_returns_none() {
            let r = ray(Vec2::new(-10.0, 0.0), Vec2::new(1.0, 0.0));
            assert_eq!(ray_circle(&r, Vec2::new(0.0, 0.0), f64::NAN), None);
            assert_eq!(ray_circle(&r, Vec2::new(0.0, 0.0), f64::INFINITY), None);

            let bad_dir = ray(Vec2::new(-10.0, 0.0), Vec2::new(0.0, 0.0));
            assert_eq!(ray_circle(&bad_dir, Vec2::new(0.0, 0.0), 5.0), None);
        }

        #[test]
        fn origin_inside_at_center_uses_far_root_stably() {
            // При c = -r^2 и half_b = 0 корни симметричны: ±5.
            let r = ray(Vec2::new(0.0, 0.0), Vec2::new(0.0, 1.0));

            let hit = ray_circle(&r, Vec2::new(0.0, 0.0), 5.0).expect("должно быть попадание");

            assert_approx(hit.t, 5.0);
            assert_vec_approx(hit.point, Vec2::new(0.0, 5.0));
            assert_vec_approx(hit.normal, Vec2::new(0.0, 1.0));
        }

        #[test]
        fn off_center_origin_hits_expected_point() {
            let r = ray(Vec2::new(0.0, 0.0), Vec2::new(1.0, 0.0));
            let center = Vec2::new(5.0, 0.0);
            let radius = 3.0;

            let hit = ray_circle(&r, center, radius).expect("должно быть попадание");

            // Ближняя точка: x = 5 - 3 = 2.
            assert_approx(hit.t, 2.0);
            assert_vec_approx(hit.point, Vec2::new(2.0, 0.0));
            assert_vec_approx(hit.normal, Vec2::new(-1.0, 0.0));
        }

        #[test]
        fn non_unit_direction_keeps_geometric_point_and_normal() {
            let unit_ray = ray(Vec2::new(-10.0, 3.0), Vec2::new(1.0, 0.0));
            let scaled_ray = ray(Vec2::new(-10.0, 3.0), Vec2::new(7.0, 0.0));
            let center = Vec2::new(0.0, 0.0);

            let h1 = ray_circle(&unit_ray, center, 4.0).expect("попадание");
            let h2 = ray_circle(&scaled_ray, center, 4.0).expect("попадание");

            assert_vec_approx(h1.point, h2.point);
            assert_vec_approx(h1.normal, h2.normal);
            // t во второй параметризации в 7 раз меньше.
            assert_approx(h2.t, h1.t / 7.0);
        }
    }
}
