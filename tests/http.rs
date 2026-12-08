use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use serde_json::{Value, json};
use tower::ServiceExt;

#[tokio::test]
async fn api_and_simulator() {
    let router = learningiot::router().await.unwrap();
    for (path, field) in [
        ("health", "runtime"),
        ("slides", "slides"),
        ("components", "items"),
        ("projects", "projects"),
    ] {
        let response = router
            .clone()
            .oneshot(
                Request::get(format!("/api/{path}"))
                    .header("host", "127.0.0.1")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK, "{path}");
        let value: Value =
            serde_json::from_slice(&to_bytes(response.into_body(), 1_000_000).await.unwrap())
                .unwrap();
        assert!(value.get(field).is_some(), "{path}: field {field}");
    }
    let cases: Vec<Value> = serde_json::from_str(include_str!("fixtures/simulator.json")).unwrap();
    for case in cases {
        let expected = &case["expected"];
        let response = router
            .clone()
            .oneshot(
                Request::post("/api/simulate")
                    .header("host", "127.0.0.1")
                    .header("content-type", "application/json")
                    .body(Body::from(case["request"].to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let mut actual: Value =
            serde_json::from_slice(&to_bytes(response.into_body(), 2_000_000).await.unwrap())
                .unwrap();
        assert_eq!(
            status,
            if expected["ok"] == true { 200 } else { 422 },
            "{}: {actual}",
            case["id"]
        );
        assert_eq!(
            actual.as_object_mut().unwrap().remove("engine"),
            Some(json!("rust-sim-v1"))
        );
        if &actual != expected {
            for (key, value) in expected.as_object().unwrap() {
                assert_eq!(&actual[key], value, "{} {key}", case["id"]);
            }
        }
    }
    for (content, status) in [
        ("{".into(), 400),
        ("{}".into(), 400),
        (" ".repeat(65_537), 413),
    ] {
        let response = router
            .clone()
            .oneshot(
                Request::post("/api/simulate")
                    .header("host", "127.0.0.1")
                    .body(Body::from(content))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), status);
    }
}
