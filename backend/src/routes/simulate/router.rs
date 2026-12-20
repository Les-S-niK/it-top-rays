use axum::{extract::DefaultBodyLimit, routing::post, Json, Router};
use tower_http::cors::CorsLayer;

use crate::models::simulation::request::SimulationRequest;
use crate::models::simulation::response::SimulationResponse;
use crate::routes::simulate::service;
use crate::routes::simulate::validation::{validate_request, ApiError};

/// Максимальный размер тела запроса — 1 МиБ.
const MAX_BODY_SIZE_BYTES: usize = 1024 * 1024;

pub(crate) async fn get_router() -> Router {
    Router::new()
        .route("/api/simulate", post(simulate))
        .layer(DefaultBodyLimit::max(MAX_BODY_SIZE_BYTES))
        .layer(CorsLayer::permissive())
}

async fn simulate(
    Json(request): Json<SimulationRequest>,
) -> Result<Json<SimulationResponse>, ApiError> {
    validate_request(&request)?;
    Ok(Json(service::simulate(request)))
}

// Контракт POST /api/simulate (проверен по router.rs, validation.rs, models/simulation):
// - Тело: JSON-объект { scene:{width,height}, sources:[{id,x,y}], objects:[...], settings:{...} }.
// - Валидация в validate_request: ошибки 400 JSON {error:{code,message,field?}}, коды validation_error/limit_exceeded.
// - Ошибки извлечения Json: синтаксис 400, неверные типы/пропуски полей 422, Content-Type не JSON 415 (plain text).
// - Успех 200 application/json: {scene, rays:[{sourceId,rayIndex,angle,points,bounces,absorbed,terminationReason}], stats:{...}}.
// - Граница HTTP-слоя: Json-извлечение + validate_request; математика полностью в service::simulate.
#[cfg(test)]
mod tests {
    use std::pin::Pin;

    use axum::body::{Body, BoxBody, HttpBody};
    use axum::extract::FromRequest;
    use axum::http::{header, Request, StatusCode};
    use axum::response::{IntoResponse, Response};
    use serde_json::{json, Value};

    use super::*;

    const JSON_CONTENT_TYPE: &str = "application/json";
    const EPS: f64 = 1e-9;

    /// Отправляет запрос через реальный Json-экстрактор axum и обработчик simulate.
    /// Возвращает уже собранный HTTP-ответ (включая ответы-отказы экстрактора).
    async fn post_simulate_raw(body: impl Into<String>, content_type: Option<&str>) -> Response {
        let mut builder = Request::builder()
            .method("POST")
            .uri("/api/simulate");

        if let Some(content_type) = content_type {
            builder = builder.header(header::CONTENT_TYPE, content_type);
        }

        let request = builder
            .body(Body::from(body.into()))
            .expect("тестовый HTTP-запрос должен собираться");

        match Json::<SimulationRequest>::from_request(request, &()).await {
            Ok(Json(request)) => match simulate(Json(request)).await {
                Ok(response) => response.into_response(),
                Err(error) => error.into_response(),
            },
            Err(rejection) => rejection.into_response(),
        }
    }

    async fn post_simulate(payload: Value) -> Response {
        post_simulate_raw(payload.to_string(), Some(JSON_CONTENT_TYPE)).await
    }

    async fn collect_body(mut body: BoxBody) -> Vec<u8> {
        let mut body = Box::pin(&mut body);
        let mut bytes = Vec::new();

        loop {
            let frame = std::future::poll_fn(|cx| Pin::as_mut(&mut body).poll_data(cx)).await;
            match frame {
                Some(Ok(chunk)) => bytes.extend_from_slice(&chunk),
                Some(Err(error)) => panic!("ошибка чтения тела ответа: {error:?}"),
                None => break,
            }
        }

        bytes
    }

    async fn response_text(response: Response) -> String {
        let bytes = collect_body(response.into_body()).await;
        String::from_utf8(bytes).expect("тело ответа должно быть UTF-8")
    }

    async fn response_json(response: Response) -> Value {
        let bytes = collect_body(response.into_body()).await;
        serde_json::from_slice(&bytes).unwrap_or_else(|error| {
            panic!(
                "тело ответа не является JSON ({error}): {}",
                String::from_utf8_lossy(&bytes)
            )
        })
    }

    fn content_type(response: &Response) -> Option<String> {
        response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned)
    }

    #[track_caller]
    fn assert_approx(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() <= EPS,
            "expected {expected}, got {actual}"
        );
    }

    #[track_caller]
    fn assert_point(point: &Value, x: f64, y: f64) {
        assert_approx(
            point["x"].as_f64().expect("у точки должно быть x"),
            x,
        );
        assert_approx(
            point["y"].as_f64().expect("у точки должно быть y"),
            y,
        );
    }

    /// Минимальный валидный запрос: один источник, один луч, пустая сцена.
    fn valid_payload() -> Value {
        json!({
            "scene": { "width": 800.0, "height": 600.0 },
            "sources": [ { "id": "src-1", "x": 0.0, "y": 0.0 } ],
            "objects": [],
            "settings": {
                "raysPerSource": 1,
                "reflectionChance": 0.0,
                "maxBounces": 5,
                "maxDistance": 100.0
            }
        })
    }

    fn square_object(id: &str, x: f64, y: f64, size: f64) -> Value {
        json!({ "id": id, "type": "square", "x": x, "y": y, "size": size })
    }

    async fn assert_validation_error(response: Response, expected_field: &str) {
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_eq!(content_type(&response).as_deref(), Some(JSON_CONTENT_TYPE));
        let body = response_json(response).await;
        let error = &body["error"];
        assert_eq!(error["code"], "validation_error");
        assert_eq!(error["field"], expected_field);
        assert!(
            error["message"]
                .as_str()
                .map_or(false, |message| !message.is_empty()),
            "message должен быть непустой строкой: {body}"
        );
    }

    async fn assert_limit_error(response: Response, expected_field: Option<&str>) {
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_eq!(content_type(&response).as_deref(), Some(JSON_CONTENT_TYPE));
        let body = response_json(response).await;
        let error = &body["error"];
        assert_eq!(error["code"], "limit_exceeded");
        match expected_field {
            Some(field) => assert_eq!(error["field"], field),
            None => assert!(
                error.get("field").is_none(),
                "поле field должно отсутствовать: {body}"
            ),
        }
        assert!(
            error["message"]
                .as_str()
                .map_or(false, |message| !message.is_empty()),
            "message должен быть непустой строкой: {body}"
        );
    }

    // -----------------------------------------------------------------------
    // A. Контракт и happy path
    // -----------------------------------------------------------------------

    // Проверяем 200, Content-Type application/json, полную структуру ответа и эталонные значения.
    #[tokio::test]
    async fn simulate_happy_path_returns_200_and_expected_body() {
        let mut payload = valid_payload();
        payload["settings"]["maxDistance"] = json!(10.0);

        let response = post_simulate(payload).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(content_type(&response).as_deref(), Some(JSON_CONTENT_TYPE));

        let body = response_json(response).await;
        assert_eq!(body["scene"]["width"], 800.0);
        assert_eq!(body["scene"]["height"], 600.0);

        let rays = body["rays"].as_array().expect("rays должен быть массивом");
        assert_eq!(rays.len(), 1);
        let ray = &rays[0];
        assert_eq!(ray["sourceId"], "src-1");
        assert_eq!(ray["rayIndex"], 0);
        assert_approx(ray["angle"].as_f64().unwrap(), 0.0);

        let points = ray["points"].as_array().expect("points должен быть массивом");
        assert_eq!(points.len(), 2);
        assert_point(&points[0], 0.0, 0.0);
        assert_point(&points[1], 10.0, 0.0);

        assert_eq!(ray["bounces"], 0);
        assert_eq!(ray["absorbed"], false);
        assert_eq!(ray["terminationReason"], "max_distance");

        let stats = &body["stats"];
        assert_eq!(stats["totalRays"], 1);
        assert_eq!(stats["totalBounces"], 0);
        assert_eq!(stats["totalAbsorbed"], 0);
        assert_eq!(stats["totalTerminatedByLimit"], 1);
        assert!(stats["simulationTimeMs"].as_u64().is_some());
    }

    // Проверяем, что Content-Type с параметром charset также принимается.
    #[tokio::test]
    async fn simulate_accepts_json_content_type_with_charset() {
        let response = post_simulate_raw(
            valid_payload().to_string(),
            Some("application/json; charset=utf-8"),
        )
        .await;

        assert_eq!(response.status(), StatusCode::OK);
        let body = response_json(response).await;
        assert_eq!(body["stats"]["totalRays"], 1);
    }

    // Проверяем значения по умолчанию: maxBounces=5 и maxDistance=5000 при отсутствии полей.
    #[tokio::test]
    async fn simulate_defaults_for_max_bounces_and_max_distance_apply() {
        let mut payload = valid_payload();
        let settings = payload["settings"].as_object_mut().unwrap();
        settings.remove("maxBounces");
        settings.remove("maxDistance");

        // Пустая сцена: луч должен пройти ровно 5000 (дефолтный maxDistance).
        let response = post_simulate(payload.clone()).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = response_json(response).await;
        let points = body["rays"][0]["points"].as_array().unwrap();
        assert_eq!(points.len(), 2);
        assert_point(&points[1], 5000.0, 0.0);
        assert_eq!(body["rays"][0]["terminationReason"], "max_distance");

        // Отражение всегда включено: упрёмся в дефолтный maxBounces=5.
        payload["objects"] = json!([square_object("sq", 0.0, 0.0, 10.0)]);
        payload["sources"] = json!([{ "id": "inside", "x": 5.0, "y": 5.0 }]);
        payload["settings"]["reflectionChance"] = json!(1.0);

        let response = post_simulate(payload).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = response_json(response).await;
        let ray = &body["rays"][0];
        assert_eq!(ray["bounces"], 5);
        assert_eq!(ray["terminationReason"], "max_bounces");
        let points = ray["points"].as_array().unwrap();
        assert_eq!(points.len(), 7);
        assert_point(&points[0], 5.0, 5.0);
        assert_point(&points[1], 10.0, 5.0);
        assert_point(&points[2], 0.0, 5.0);
    }

    // -----------------------------------------------------------------------
    // B. Валидация входа
    // -----------------------------------------------------------------------

    // Пустое JSON-тело отклоняется экстрактором с 422 и сообщением о missing field scene.
    #[tokio::test]
    async fn simulate_empty_body_returns_422_missing_scene() {
        let response = post_simulate_raw("{}", Some(JSON_CONTENT_TYPE)).await;

        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let text = response_text(response).await;
        assert!(
            text.contains("missing field `scene`"),
            "ожидалось сообщение о scene, получено: {text}"
        );
    }

    // Отсутствие каждого обязательного поля (верхнего и вложенного уровня) даёт 422, а не 500.
    #[tokio::test]
    async fn simulate_missing_required_fields_return_422() {
        let mut cases: Vec<(Value, &str)> = Vec::new();

        for field in ["scene", "sources", "objects", "settings"] {
            let mut payload = valid_payload();
            payload.as_object_mut().unwrap().remove(field);
            cases.push((payload, field));
        }

        for field in ["width", "height"] {
            let mut payload = valid_payload();
            payload["scene"].as_object_mut().unwrap().remove(field);
            cases.push((payload, field));
        }

        for field in ["raysPerSource", "reflectionChance"] {
            let mut payload = valid_payload();
            payload["settings"].as_object_mut().unwrap().remove(field);
            cases.push((payload, field));
        }

        for field in ["id", "x", "y"] {
            let mut payload = valid_payload();
            payload["sources"][0].as_object_mut().unwrap().remove(field);
            cases.push((payload, field));
        }

        for (field, mutation) in [
            ("type", None),
            ("id", Some("id")),
            ("x", Some("x")),
            ("y", Some("y")),
            ("size", Some("size")),
        ] {
            let mut payload = valid_payload();
            payload["objects"] = json!([square_object("sq", 10.0, -2.0, 4.0)]);
            match mutation {
                Some(key) => {
                    payload["objects"][0].as_object_mut().unwrap().remove(key);
                }
                None => {
                    payload["objects"][0].as_object_mut().unwrap().remove("type");
                }
            }
            cases.push((payload, field));
        }

        for (payload, field) in cases {
            let response = post_simulate(payload).await;
            assert_eq!(
                response.status(),
                StatusCode::UNPROCESSABLE_ENTITY,
                "поле `{field}` должно давать 422"
            );
            let text = response_text(response).await;
            assert!(
                text.contains(&format!("missing field `{field}`")),
                "для поля `{field}` ожидалось missing field, получено: {text}"
            );
        }
    }

    // null в обязательных полях (включая числовые и id) отклоняется с 422.
    #[tokio::test]
    async fn simulate_null_in_required_field_returns_422() {
        let mut cases: Vec<Value> = Vec::new();

        let mut payload = valid_payload();
        payload["scene"] = Value::Null;
        cases.push(payload);

        let mut payload = valid_payload();
        payload["scene"]["width"] = Value::Null;
        cases.push(payload);

        let mut payload = valid_payload();
        payload["sources"] = Value::Null;
        cases.push(payload);

        let mut payload = valid_payload();
        payload["objects"] = Value::Null;
        cases.push(payload);

        let mut payload = valid_payload();
        payload["settings"] = Value::Null;
        cases.push(payload);

        for field in ["raysPerSource", "reflectionChance"] {
            let mut payload = valid_payload();
            payload["settings"][field] = Value::Null;
            cases.push(payload);
        }

        for field in ["id", "x", "y"] {
            let mut payload = valid_payload();
            payload["sources"][0][field] = Value::Null;
            cases.push(payload);
        }

        let mut payload = valid_payload();
        payload["objects"] = json!([{ "id": "c", "type": "circle", "x": 0.0, "y": 0.0, "radius": null }]);
        cases.push(payload);

        for payload in cases {
            let response = post_simulate(payload).await;
            assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
            let text = response_text(response).await;
            assert!(!text.is_empty(), "тело ошибки не должно быть пустым");
        }
    }

    // Неизвестные/лишние поля игнорируются serde по умолчанию и не ломают запрос.
    #[tokio::test]
    async fn simulate_unknown_fields_are_ignored() {
        let mut payload = valid_payload();
        payload["objects"] = json!([{
            "id": "sq",
            "type": "square",
            "x": 10.0,
            "y": -2.0,
            "size": 4.0,
            "rotation": 45.0
        }]);
        payload["extraTopLevel"] = json!({ "anything": true });
        payload["scene"]["label"] = json!("main");
        payload["sources"][0]["intensity"] = json!(7.5);
        payload["settings"]["unknownSetting"] = json!("ignored");

        let response = post_simulate(payload).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = response_json(response).await;
        assert_eq!(body["stats"]["totalRays"], 1);
        assert_eq!(body["rays"][0]["absorbed"], true);
        assert_eq!(body["rays"][0]["terminationReason"], "absorbed");
        let points = body["rays"][0]["points"].as_array().unwrap();
        assert_point(&points[1], 10.0, 0.0);
    }

    // Синтаксически некорректный JSON даёт 400 и текстовое сообщение парсера.
    #[tokio::test]
    async fn simulate_invalid_json_syntax_returns_400() {
        for raw in ["{ invalid json", "{\"scene\": {", "{\"scene\": }"] {
            let response = post_simulate_raw(raw, Some(JSON_CONTENT_TYPE)).await;
            assert_eq!(response.status(), StatusCode::BAD_REQUEST, "raw: {raw}");
            let text = response_text(response).await;
            assert!(
                text.contains("Failed to parse the request body as JSON"),
                "неожиданное тело ошибки для `{raw}`: {text}"
            );
        }
    }

    // Отсутствующий или не-JSON Content-Type отклоняется с 415.
    #[tokio::test]
    async fn simulate_wrong_content_type_returns_415() {
        for content_type in [None, Some("text/plain"), Some("application/xml")] {
            let response =
                post_simulate_raw(valid_payload().to_string(), content_type).await;
            assert_eq!(
                response.status(),
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "content-type: {content_type:?}"
            );
            let text = response_text(response).await;
            assert!(
                text.contains("Content-Type: application/json"),
                "неожиданное тело ошибки: {text}"
            );
        }
    }

    // -----------------------------------------------------------------------
    // C. Граничные значения
    // -----------------------------------------------------------------------

    // Размеры сцены: 0 и отрицательные запрещены, очень малые/большие положительные допустимы.
    #[tokio::test]
    async fn simulate_scene_dimension_boundaries() {
        let mut payload = valid_payload();
        payload["scene"]["width"] = json!(0.0);
        assert_validation_error(post_simulate(payload).await, "scene.width").await;

        let mut payload = valid_payload();
        payload["scene"]["width"] = json!(-1.0);
        assert_validation_error(post_simulate(payload).await, "scene.width").await;

        let mut payload = valid_payload();
        payload["scene"]["height"] = json!(0.0);
        assert_validation_error(post_simulate(payload).await, "scene.height").await;

        let mut payload = valid_payload();
        payload["scene"]["height"] = json!(-0.5);
        assert_validation_error(post_simulate(payload).await, "scene.height").await;

        let mut payload = valid_payload();
        payload["scene"]["width"] = json!(f64::MIN_POSITIVE);
        payload["scene"]["height"] = json!(1e308);
        let response = post_simulate(payload).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = response_json(response).await;
        assert_eq!(body["scene"]["width"].as_f64().unwrap(), f64::MIN_POSITIVE);
        assert_eq!(body["scene"]["height"].as_f64().unwrap(), 1e308);
    }

    // raysPerSource: 0 запрещён (400), 1 и 1000 допустимы, 1001 превышает лимит.
    #[tokio::test]
    async fn simulate_rays_per_source_boundaries() {
        let mut payload = valid_payload();
        payload["settings"]["raysPerSource"] = json!(0);
        assert_validation_error(post_simulate(payload).await, "settings.raysPerSource").await;

        for rays in [1, 1000] {
            let mut payload = valid_payload();
            payload["settings"]["raysPerSource"] = json!(rays);
            let response = post_simulate(payload).await;
            assert_eq!(response.status(), StatusCode::OK, "raysPerSource={rays}");
            let body = response_json(response).await;
            assert_eq!(body["stats"]["totalRays"], rays as u64);
        }

        let mut payload = valid_payload();
        payload["settings"]["raysPerSource"] = json!(1001);
        assert_limit_error(
            post_simulate(payload).await,
            Some("settings.raysPerSource"),
        )
        .await;

        let mut payload = valid_payload();
        payload["settings"]["raysPerSource"] = json!(-1);
        let response = post_simulate(payload).await;
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

        let mut payload = valid_payload();
        payload["settings"]["raysPerSource"] = json!(4_294_967_296_u64);
        let response = post_simulate(payload).await;
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }

    // Суммарный лимит 10000 лучей: ровно 10000 проходит, 11000 — limit_exceeded без field.
    #[tokio::test]
    async fn simulate_total_rays_limit_boundaries() {
        let sources = |count: usize| -> Value {
            json!((0..count)
                .map(|i| json!({ "id": format!("src-{i}"), "x": 0.0, "y": 0.0 }))
                .collect::<Vec<_>>())
        };

        let mut payload = valid_payload();
        payload["sources"] = sources(10);
        payload["settings"]["raysPerSource"] = json!(1000);
        payload["settings"]["maxDistance"] = json!(1.0);
        let response = post_simulate(payload).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = response_json(response).await;
        assert_eq!(body["stats"]["totalRays"], 10_000);
        assert_eq!(body["rays"].as_array().unwrap().len(), 10_000);

        let mut payload = valid_payload();
        payload["sources"] = sources(11);
        payload["settings"]["raysPerSource"] = json!(1000);
        let response = post_simulate(payload).await;
        assert_limit_error(response, None).await;
    }

    // Количество объектов: 1000 допустимо, 1001 — limit_exceeded по полю objects.
    #[tokio::test]
    async fn simulate_objects_limit_boundaries() {
        let make_objects = |count: usize| -> Value {
            json!((0..count)
                .map(|i| json!({
                    "id": format!("c-{i}"),
                    "type": "circle",
                    "x": 1000.0,
                    "y": 1000.0,
                    "radius": 1.0
                }))
                .collect::<Vec<_>>())
        };

        let mut payload = valid_payload();
        payload["objects"] = make_objects(1000);
        payload["settings"]["maxDistance"] = json!(1.0);
        let response = post_simulate(payload).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = response_json(response).await;
        assert_eq!(body["stats"]["totalRays"], 1);

        let mut payload = valid_payload();
        payload["objects"] = make_objects(1001);
        assert_limit_error(post_simulate(payload).await, Some("objects")).await;
    }

    // reflectionChance: 0 и 1 включительно допустимы, выход за [0,1] — 400.
    #[tokio::test]
    async fn simulate_reflection_chance_boundaries() {
        for chance in [0.0, 0.5, 1.0] {
            let mut payload = valid_payload();
            payload["settings"]["reflectionChance"] = json!(chance);
            let response = post_simulate(payload).await;
            assert_eq!(response.status(), StatusCode::OK, "chance={chance}");
            let body = response_json(response).await;
            assert_eq!(body["stats"]["totalRays"], 1);
        }

        for chance in [-0.0001, 1.0001, 2.0, -1.0] {
            let mut payload = valid_payload();
            payload["settings"]["reflectionChance"] = json!(chance);
            assert_validation_error(post_simulate(payload).await, "settings.reflectionChance").await;
        }
    }

    // maxDistance: >0 и <=100000, границы 0/100000.001 и огромное значение отклоняются.
    #[tokio::test]
    async fn simulate_max_distance_boundaries() {
        let mut payload = valid_payload();
        payload["settings"]["maxDistance"] = json!(0.0);
        assert_validation_error(post_simulate(payload).await, "settings.maxDistance").await;

        let mut payload = valid_payload();
        payload["settings"]["maxDistance"] = json!(-1.0);
        assert_validation_error(post_simulate(payload).await, "settings.maxDistance").await;

        let mut payload = valid_payload();
        payload["settings"]["maxDistance"] = json!(100_000.001);
        assert_validation_error(post_simulate(payload).await, "settings.maxDistance").await;

        let mut payload = valid_payload();
        payload["settings"]["maxDistance"] = json!(f64::MAX);
        assert_validation_error(post_simulate(payload).await, "settings.maxDistance").await;

        let mut payload = valid_payload();
        payload["settings"]["maxDistance"] = json!(100_000.0);
        let response = post_simulate(payload).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = response_json(response).await;
        let points = body["rays"][0]["points"].as_array().unwrap();
        assert_point(&points[1], 100_000.0, 0.0);

        let mut payload = valid_payload();
        payload["settings"]["maxDistance"] = json!(f64::MIN_POSITIVE);
        let response = post_simulate(payload).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = response_json(response).await;
        assert_eq!(body["rays"][0]["terminationReason"], "max_distance");
    }

    // maxBounces: 0 запрещён (400), 1 и u32::MAX допустимы, отрицательные/переполнение — 422.
    #[tokio::test]
    async fn simulate_max_bounces_boundaries() {
        let mut payload = valid_payload();
        payload["settings"]["maxBounces"] = json!(0);
        assert_validation_error(post_simulate(payload).await, "settings.maxBounces").await;

        for bounces in [1_u32, u32::MAX] {
            let mut payload = valid_payload();
            payload["settings"]["maxBounces"] = json!(bounces);
            let response = post_simulate(payload).await;
            assert_eq!(response.status(), StatusCode::OK, "bounces={bounces}");
        }

        for bad in [json!(-1), json!(4_294_967_296_u64)] {
            let mut payload = valid_payload();
            payload["settings"]["maxBounces"] = bad;
            let response = post_simulate(payload).await;
            assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        }
    }

    // Строки не имеют ограничения длины в контракте: пустой и длинный id источника принимаются.
    #[tokio::test]
    async fn simulate_source_id_empty_and_long_strings_are_accepted() {
        let long_id = "a".repeat(10_000);
        for id in ["", long_id.as_str()] {
            let mut payload = valid_payload();
            payload["sources"][0]["id"] = json!(id);
            let response = post_simulate(payload).await;
            assert_eq!(response.status(), StatusCode::OK, "id length={}", id.len());
            let body = response_json(response).await;
            assert_eq!(body["rays"][0]["sourceId"], id);
        }
    }

    // NaN/Infinity не являются валидным JSON; 1e400 вызывает number out of range -> 400.
    #[tokio::test]
    async fn simulate_non_finite_numbers_are_rejected_as_invalid_json() {
        for literal in ["NaN", "Infinity", "-Infinity", "1e400"] {
            let raw = format!(
                "{{\"scene\":{{\"width\":800.0,\"height\":600.0}},\"sources\":[],\"objects\":[],\"settings\":{{\"raysPerSource\":1,\"reflectionChance\":{literal},\"maxBounces\":5,\"maxDistance\":100.0}}}}"
            );
            let response = post_simulate_raw(raw, Some(JSON_CONTENT_TYPE)).await;
            assert_eq!(
                response.status(),
                StatusCode::BAD_REQUEST,
                "literal {literal}"
            );
            let text = response_text(response).await;
            assert!(
                text.contains("Failed to parse the request body as JSON"),
                "literal {literal}, body: {text}"
            );
        }
    }

    // -----------------------------------------------------------------------
    // D. Корректность расчётов (верхний уровень)
    // -----------------------------------------------------------------------

    // Веер из 4 лучей: проверяем углы, индексы, порядок и конечные точки без объектов.
    #[tokio::test]
    async fn simulate_four_ray_fan_has_expected_angles_and_endpoints() {
        let mut payload = valid_payload();
        payload["settings"]["raysPerSource"] = json!(4);
        payload["settings"]["maxDistance"] = json!(10.0);

        let response = post_simulate(payload).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = response_json(response).await;
        let rays = body["rays"].as_array().unwrap();
        assert_eq!(rays.len(), 4);

        let expected_angles = [
            0.0,
            std::f64::consts::FRAC_PI_2,
            std::f64::consts::PI,
            3.0 * std::f64::consts::FRAC_PI_2,
        ];
        let expected_ends = [(10.0, 0.0), (0.0, 10.0), (-10.0, 0.0), (0.0, -10.0)];

        for (index, ray) in rays.iter().enumerate() {
            assert_eq!(ray["rayIndex"], index as u64);
            assert_approx(
                ray["angle"].as_f64().unwrap(),
                expected_angles[index],
            );
            let points = ray["points"].as_array().unwrap();
            assert_eq!(points.len(), 2);
            assert_point(&points[0], 0.0, 0.0);
            assert_point(&points[1], expected_ends[index].0, expected_ends[index].1);
            assert_eq!(ray["terminationReason"], "max_distance");
        }

        assert_eq!(body["stats"]["totalRays"], 4);
        assert_eq!(body["stats"]["totalTerminatedByLimit"], 4);
    }

    // Square поглощает луч в точке входа (x=10), проверяем проброс absorbed/terminationReason.
    #[tokio::test]
    async fn simulate_square_absorbs_ray_at_expected_point() {
        let mut payload = valid_payload();
        payload["objects"] = json!([square_object("sq", 10.0, -2.0, 4.0)]);

        let response = post_simulate(payload).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = response_json(response).await;
        let ray = &body["rays"][0];
        let points = ray["points"].as_array().unwrap();
        assert_eq!(points.len(), 2);
        assert_point(&points[0], 0.0, 0.0);
        assert_point(&points[1], 10.0, 0.0);
        assert_eq!(ray["bounces"], 0);
        assert_eq!(ray["absorbed"], true);
        assert_eq!(ray["terminationReason"], "absorbed");
        assert_eq!(body["stats"]["totalAbsorbed"], 1);
        assert_eq!(body["stats"]["totalTerminatedByLimit"], 0);
    }

    // Circle поглощает луч в ближней точке окружности (x = 10 - 4 = 6).
    #[tokio::test]
    async fn simulate_circle_absorbs_ray_at_expected_point() {
        let mut payload = valid_payload();
        payload["objects"] =
            json!([{ "id": "c", "type": "circle", "x": 10.0, "y": 0.0, "radius": 4.0 }]);

        let response = post_simulate(payload).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = response_json(response).await;
        let ray = &body["rays"][0];
        let points = ray["points"].as_array().unwrap();
        assert_eq!(points.len(), 2);
        assert_point(&points[1], 6.0, 0.0);
        assert_eq!(ray["absorbed"], true);
        assert_eq!(ray["terminationReason"], "absorbed");
    }

    // Triangle orientation=up: луч y=13 пересекает левую грань в x=10.5.
    #[tokio::test]
    async fn simulate_triangle_up_absorbs_ray_at_expected_point() {
        let mut payload = valid_payload();
        payload["sources"][0]["y"] = json!(13.0);
        payload["objects"] = json!([{
            "id": "t",
            "type": "triangle",
            "x": 10.0,
            "y": 10.0,
            "size": 4.0,
            "orientation": "up"
        }]);

        let response = post_simulate(payload).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = response_json(response).await;
        let points = body["rays"][0]["points"].as_array().unwrap();
        assert_eq!(points.len(), 2);
        assert_point(&points[1], 10.5, 13.0);
        assert_eq!(body["rays"][0]["absorbed"], true);
    }

    // Triangle orientation=down: луч y=13 пересекает левую грань в x=11.5.
    #[tokio::test]
    async fn simulate_triangle_down_absorbs_ray_at_expected_point() {
        let mut payload = valid_payload();
        payload["sources"][0]["y"] = json!(13.0);
        payload["objects"] = json!([{
            "id": "t",
            "type": "triangle",
            "x": 10.0,
            "y": 10.0,
            "size": 4.0,
            "orientation": "down"
        }]);

        let response = post_simulate(payload).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = response_json(response).await;
        let points = body["rays"][0]["points"].as_array().unwrap();
        assert_eq!(points.len(), 2);
        assert_point(&points[1], 11.5, 13.0);
        assert_eq!(body["rays"][0]["absorbed"], true);
    }

    // Опущенный orientation у треугольника означает up (serde default).
    #[tokio::test]
    async fn simulate_triangle_default_orientation_is_up() {
        let mut payload = valid_payload();
        payload["sources"][0]["y"] = json!(13.0);
        payload["objects"] = json!([{
            "id": "t",
            "type": "triangle",
            "x": 10.0,
            "y": 10.0,
            "size": 4.0
        }]);

        let response = post_simulate(payload).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = response_json(response).await;
        let points = body["rays"][0]["points"].as_array().unwrap();
        assert_point(&points[1], 10.5, 13.0);
        assert_eq!(body["rays"][0]["absorbed"], true);
    }

    // reflectionChance=1 и maxBounces=2: два отражения, затем остановка по max_bounces.
    #[tokio::test]
    async fn simulate_reflection_one_terminates_at_max_bounces() {
        let mut payload = valid_payload();
        payload["objects"] = json!([square_object("sq", 0.0, 0.0, 10.0)]);
        payload["sources"][0]["x"] = json!(5.0);
        payload["sources"][0]["y"] = json!(5.0);
        payload["settings"]["reflectionChance"] = json!(1.0);
        payload["settings"]["maxBounces"] = json!(2);
        payload["settings"]["maxDistance"] = json!(100.0);

        let response = post_simulate(payload).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = response_json(response).await;
        let ray = &body["rays"][0];
        let points = ray["points"].as_array().unwrap();
        assert_eq!(points.len(), 4);
        assert_point(&points[0], 5.0, 5.0);
        assert_point(&points[1], 10.0, 5.0);
        assert_point(&points[2], 0.0, 5.0);
        assert_point(&points[3], 10.0, 5.0);
        assert_eq!(ray["bounces"], 2);
        assert_eq!(ray["absorbed"], false);
        assert_eq!(ray["terminationReason"], "max_bounces");
        assert_eq!(body["stats"]["totalBounces"], 2);
        assert_eq!(body["stats"]["totalAbsorbed"], 0);
        assert_eq!(body["stats"]["totalTerminatedByLimit"], 1);
    }

    // Из нескольких объектов выбирается ближайший: square (x=5) ближе circle (x=8).
    #[tokio::test]
    async fn simulate_nearest_object_wins_across_types() {
        let mut payload = valid_payload();
        payload["objects"] = json!([
            { "id": "circle-far", "type": "circle", "x": 10.0, "y": 0.0, "radius": 2.0 },
            square_object("square-near", 5.0, -1.0, 2.0)
        ]);

        let response = post_simulate(payload).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = response_json(response).await;
        let points = body["rays"][0]["points"].as_array().unwrap();
        assert_eq!(points.len(), 2);
        assert_point(&points[1], 5.0, 0.0);
    }

    // Порядок лучей: источники в порядке запроса, затем rayIndex; статистика суммируется.
    #[tokio::test]
    async fn simulate_multiple_sources_preserve_order_and_aggregate_stats() {
        let mut payload = valid_payload();
        payload["sources"] = json!([
            { "id": "first", "x": 0.0, "y": 0.0 },
            { "id": "second", "x": 1.0, "y": 0.0 }
        ]);
        payload["settings"]["raysPerSource"] = json!(2);
        payload["settings"]["maxDistance"] = json!(5.0);

        let response = post_simulate(payload).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = response_json(response).await;
        let rays = body["rays"].as_array().unwrap();
        assert_eq!(rays.len(), 4);
        let actual_order: Vec<(String, u64)> = rays
            .iter()
            .map(|ray| {
                (
                    ray["sourceId"].as_str().unwrap().to_owned(),
                    ray["rayIndex"].as_u64().unwrap(),
                )
            })
            .collect();
        assert_eq!(
            actual_order,
            vec![
                ("first".to_string(), 0),
                ("first".to_string(), 1),
                ("second".to_string(), 0),
                ("second".to_string(), 1),
            ]
        );
        // Второй луч каждого источника направлен в -x от x=1/0: проверяем точку конца.
        let points = rays[1]["points"].as_array().unwrap();
        assert_point(&points[0], 0.0, 0.0);
        assert_point(&points[1], -5.0, 0.0);
        let points = rays[3]["points"].as_array().unwrap();
        assert_point(&points[0], 1.0, 0.0);
        assert_point(&points[1], -4.0, 0.0);
        assert_eq!(body["stats"]["totalRays"], 4);
        assert_eq!(body["stats"]["totalTerminatedByLimit"], 4);
    }

    // Смешанные исходы: 1 луч поглощён square, 3 ушли в max_distance; проверяем счётчики stats.
    #[tokio::test]
    async fn simulate_stats_separate_absorbed_and_limited_rays() {
        let mut payload = valid_payload();
        payload["settings"]["raysPerSource"] = json!(4);
        payload["settings"]["maxDistance"] = json!(100.0);
        payload["objects"] = json!([square_object("sq", 5.0, -1.0, 2.0)]);

        let response = post_simulate(payload).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = response_json(response).await;
        let rays = body["rays"].as_array().unwrap();
        assert_eq!(rays.len(), 4);
        assert_eq!(rays[0]["absorbed"], true);
        assert_eq!(rays[0]["terminationReason"], "absorbed");
        for ray in &rays[1..] {
            assert_eq!(ray["absorbed"], false);
            assert_eq!(ray["terminationReason"], "max_distance");
        }
        assert_eq!(body["stats"]["totalRays"], 4);
        assert_eq!(body["stats"]["totalAbsorbed"], 1);
        assert_eq!(body["stats"]["totalTerminatedByLimit"], 3);
        assert_eq!(body["stats"]["totalBounces"], 0);
    }

    // -----------------------------------------------------------------------
    // E. Поведение при ошибках
    // -----------------------------------------------------------------------

    // Неизвестный вариант type/orientation и отсутствие radius у circle дают 422, не 500.
    #[tokio::test]
    async fn simulate_invalid_object_shapes_return_422_not_500() {
        let mut payload = valid_payload();
        payload["objects"] = json!([{
            "id": "x",
            "type": "hexagon",
            "x": 0.0,
            "y": 0.0,
            "size": 1.0
        }]);
        let response = post_simulate(payload).await;
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let text = response_text(response).await;
        assert!(text.contains("unknown variant `hexagon`"), "body: {text}");

        let mut payload = valid_payload();
        payload["objects"] = json!([{
            "id": "t",
            "type": "triangle",
            "x": 0.0,
            "y": 0.0,
            "size": 1.0,
            "orientation": "left"
        }]);
        let response = post_simulate(payload).await;
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let text = response_text(response).await;
        assert!(text.contains("unknown variant `left`"), "body: {text}");

        let mut payload = valid_payload();
        payload["objects"] = json!([{
            "id": "c",
            "type": "circle",
            "x": 0.0,
            "y": 0.0,
            "size": 1.0
        }]);
        let response = post_simulate(payload).await;
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let text = response_text(response).await;
        assert!(text.contains("missing field `radius`"), "body: {text}");
    }

    // Неверные типы полей (строка вместо числа, объект вместо массива) дают 422, не 500.
    #[tokio::test]
    async fn simulate_wrong_field_types_return_422_not_500() {
        let mut cases: Vec<Value> = Vec::new();

        let mut payload = valid_payload();
        payload["settings"]["raysPerSource"] = json!("1");
        cases.push(payload);

        let mut payload = valid_payload();
        payload["sources"][0]["x"] = json!("0");
        cases.push(payload);

        let mut payload = valid_payload();
        payload["sources"] = json!({ "id": "not-array" });
        cases.push(payload);

        let mut payload = valid_payload();
        payload["scene"] = json!({ "width": "800", "height": 600 });
        cases.push(payload);

        for payload in cases {
            let response = post_simulate(payload).await;
            assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
            let text = response_text(response).await;
            assert!(
                text.contains("Failed to deserialize the JSON body into the target type"),
                "body: {text}"
            );
        }
    }

    // Все ошибки validate_request — 400 с JSON-структурой {error:{code,message,field?}}, не 500.
    #[tokio::test]
    async fn simulate_validation_errors_are_400_json_not_500() {
        let mut cases: Vec<(Value, &str)> = Vec::new();

        let mut payload = valid_payload();
        payload["scene"]["width"] = json!(0.0);
        cases.push((payload, "scene.width"));

        let mut payload = valid_payload();
        payload["scene"]["height"] = json!(-1.0);
        cases.push((payload, "scene.height"));

        let mut payload = valid_payload();
        payload["settings"]["raysPerSource"] = json!(0);
        cases.push((payload, "settings.raysPerSource"));

        let mut payload = valid_payload();
        payload["settings"]["reflectionChance"] = json!(1.5);
        cases.push((payload, "settings.reflectionChance"));

        let mut payload = valid_payload();
        payload["settings"]["maxDistance"] = json!(0.0);
        cases.push((payload, "settings.maxDistance"));

        let mut payload = valid_payload();
        payload["settings"]["maxBounces"] = json!(0);
        cases.push((payload, "settings.maxBounces"));

        for (payload, field) in cases {
            let response = post_simulate(payload).await;
            assert_ne!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
            assert_validation_error(response, field).await;
        }
    }

    // Комбинация превышений: сначала проверяется лимит на источник (поле есть), не 500.
    #[tokio::test]
    async fn simulate_combined_limits_return_first_limit_error_with_400() {
        let mut payload = valid_payload();
        payload["sources"] = json!((0..11)
            .map(|i| json!({ "id": format!("s{i}"), "x": 0.0, "y": 0.0 }))
            .collect::<Vec<_>>());
        payload["settings"]["raysPerSource"] = json!(1001);

        let response = post_simulate(payload).await;
        assert_limit_error(response, Some("settings.raysPerSource")).await;
    }
}
