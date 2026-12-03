use axum::{
    body::Bytes,
    http::{HeaderMap, StatusCode, header},
    response::Response,
};

pub async fn card_info(headers: HeaderMap) -> Result<Response<String>, StatusCode> {
    let client = reqwest::Client::new();
    let resp = client
        .get("http://localhost:8080/api/info")
        .headers(headers.clone())
        .send()
        .await
        .unwrap();

    let res_headers = resp.headers();
    let respb = Response::builder();
    let resp = respb
        .header(
            header::CONTENT_TYPE,
            res_headers.get(header::CONTENT_TYPE).unwrap(),
        )
        .status(StatusCode::OK)
        .body(resp.text().await.unwrap())
        .unwrap();

    Ok(resp)
}

pub async fn card_scan(headers: HeaderMap, body: Bytes) -> Result<Response<String>, StatusCode> {
    // TODO: error handling
    let client = reqwest::Client::new();
    let resp = client
        .post("http://localhost:8080/api/scan")
        .headers(headers.clone())
        .body(body)
        .send()
        .await
        .unwrap();

    // TODO: stream x-ndjson response from the server
    let res_headers = resp.headers();
    let respb = Response::builder();
    let resp = respb
        .header(
            header::CONTENT_TYPE,
            res_headers.get(header::CONTENT_TYPE).unwrap(),
        )
        .status(StatusCode::OK)
        .body(resp.text().await.unwrap())
        .unwrap();

    Ok(resp)
}
