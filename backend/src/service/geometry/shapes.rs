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
