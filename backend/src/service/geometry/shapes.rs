use crate::service::geometry::ray::Ray;
use crate::service::geometry::vec2::Vec2;

/// Минимальное значение параметра `t`: попадания с `t <= EPS` игнорируются.
pub const EPS: f64 = 1e-9;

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
/// Возвращает ближайшее попадание с `t > EPS` и единичную нормаль,
/// направленную навстречу лучу.
pub fn ray_segment(ray: &Ray, a: Vec2, b: Vec2) -> Option<Hit> {
    let segment = b.sub(a);
    let denominator = cross(ray.dir, segment);
    if denominator.abs() <= EPS {
        return None;
    }

    let to_a = a.sub(ray.origin);
    let t = cross(to_a, segment) / denominator;
    if t <= EPS {
        return None;
    }

    let u = cross(to_a, ray.dir) / denominator;
    if u < -EPS || u > 1.0 + EPS {
        return None;
    }

    let point = ray.origin.add(ray.dir.scale(t));
    let tangent = segment.scale(1.0 / segment.len());
    let mut normal = Vec2::new(-tangent.y, tangent.x);
    if normal.dot(ray.dir) > 0.0 {
        normal = normal.scale(-1.0);
    }

    Some(Hit { t, point, normal })
}

/// Пересечение луча с окружностью с центром `center` и радиусом `radius`.
/// Возвращает ближайшее попадание с `t > EPS` и нормаль `(P - C) / R`.
pub fn ray_circle(ray: &Ray, center: Vec2, radius: f64) -> Option<Hit> {
    if radius <= 0.0 {
        return None;
    }

    let a = ray.dir.dot(ray.dir);
    if a <= 0.0 {
        return None;
    }

    let oc = ray.origin.sub(center);
    let b = 2.0 * oc.dot(ray.dir);
    let c = oc.dot(oc) - radius * radius;
    let discriminant = b * b - 4.0 * a * c;
    if discriminant < 0.0 {
        return None;
    }

    let sqrt_discriminant = discriminant.sqrt();
    let t1 = (-b - sqrt_discriminant) / (2.0 * a);
    let t2 = (-b + sqrt_discriminant) / (2.0 * a);

    let t = if t1 > EPS {
        t1
    } else if t2 > EPS {
        t2
    } else {
        return None;
    };

    let point = ray.origin.add(ray.dir.scale(t));
    let normal = point.sub(center).scale(1.0 / radius);

    Some(Hit { t, point, normal })
}
