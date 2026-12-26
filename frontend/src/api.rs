use dioxus::prelude::*;
use gloo_net::http::{Request, RequestBuilder, Response};
use gloo_storage::{LocalStorage, Storage};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

const SESSION_KEY: &str = "crm_session";

#[derive(Clone, PartialEq, Deserialize, Serialize)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub role: String,
    pub created_at: String,
}

#[derive(Clone, PartialEq, Deserialize, Serialize)]
pub struct Session {
    pub token: String,
    pub user: User,
}

pub static SESSION: GlobalSignal<Option<Session>> =
    Signal::global(|| LocalStorage::get(SESSION_KEY).ok());

pub fn save_session(session: Session) {
    LocalStorage::set(SESSION_KEY, &session).unwrap();
    *SESSION.write() = Some(session);
}

pub fn clear_session() {
    LocalStorage::delete(SESSION_KEY);
    *SESSION.write() = None;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ApiError {
    pub status: u16,
    pub message: String,
}

#[derive(Deserialize)]
struct ErrorBody {
    pub error: String,
}

fn with_token(builder: RequestBuilder) -> RequestBuilder {
    let token = SESSION.peek().as_ref().map(|s| s.token.clone());

    match token {
        Some(t) => builder.header("Authorization", &format!("Bearer {}", t)),
        None => builder,
    }
}

async fn check(result: Result<Response, gloo_net::Error>) -> Result<Response, ApiError> {
    let response = result.map_err(|_| ApiError {
        status: 0,
        message: "Can't connect to the server".to_string(),
    })?;

    if response.ok() {
        return Ok(response);
    }

    let status = response.status();
    let message = match response.json::<ErrorBody>().await {
        Ok(body) => body.error,
        Err(_) => format!("Request has failed {}", status),
    };

    if status == 401 && SESSION.peek().is_some() {
        clear_session();
    }

    Err(ApiError { status, message })
}

async fn read_json<T: DeserializeOwned>(response: Response) -> Result<T, ApiError> {
    response.json::<T>().await.map_err(|_| ApiError {
        status: 0,
        message: "Invalid response format".to_string(),
    })
}

fn bad_body() -> ApiError {
    ApiError {
        status: 0,
        message: "Could not prepare the request".to_string(),
    }
}

pub async fn get<T: DeserializeOwned>(path: &str) -> Result<T, ApiError> {
    let response = check(with_token(Request::get(path)).send().await).await?;
    read_json(response).await
}

pub async fn get_with<T: DeserializeOwned>(
    path: &str,
    params: &[(&str, &str)],
) -> Result<T, ApiError> {
    let request = with_token(Request::get(path)).query(params.iter().copied());
    let response = check(request.send().await).await?;

    read_json(response).await
}

pub async fn post<B: Serialize, T: DeserializeOwned>(path: &str, body: &B) -> Result<T, ApiError> {
    let request = with_token(Request::post(path))
        .json(&body)
        .map_err(|_| bad_body())?;
    let response = check(request.send().await).await?;

    read_json(response).await
}

pub async fn post_empty<T: DeserializeOwned>(path: &str) -> Result<T, ApiError> {
    let request = with_token(Request::post(path));
    let response = check(request.send().await).await?;

    read_json(response).await
}

pub async fn put<B: Serialize, T: DeserializeOwned>(path: &str, body: B) -> Result<T, ApiError> {
    let request = with_token(Request::put(path))
        .json(&body)
        .map_err(|_| bad_body())?;
    let response = check(request.send().await).await?;

    read_json(response).await
}

pub async fn delete(path: &str) -> Result<(), ApiError> {
    let request = with_token(Request::delete(path));
    check(request.send().await).await?;

    Ok(())
}
