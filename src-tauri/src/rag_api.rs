//! Optional OpenAI-compatible embeddings + Cohere-style rerank client for
//! note-chat hybrid retrieval. DeepSeek does not expose `/embeddings`, so this
//! is a separate API configuration (SiliconFlow by default).
//!
//! No key is logged. A failed request returns a short error and the caller
//! falls back to BM25; retrieval must never become unusable because a vector
//! provider is down.

use std::sync::OnceLock;
use std::time::Duration;

use reqwest::header::{AUTHORIZATION, CONTENT_TYPE};
use serde::Deserialize;
use serde_json::json;
use tokio_util::sync::CancellationToken;

#[derive(Debug, Clone)]
pub struct RetrievalApiConfig {
    pub base_url: String,
    pub api_key: String,
    pub embedding_model: String,
    pub rerank_model: String,
}

impl RetrievalApiConfig {
    pub fn ready(&self) -> bool {
        !self.base_url.trim().is_empty()
            && !self.api_key.trim().is_empty()
            && !self.embedding_model.trim().is_empty()
            && !self.rerank_model.trim().is_empty()
    }
}

#[derive(Debug, Deserialize)]
struct EmbeddingItem {
    embedding: Vec<f32>,
    index: usize,
}

#[derive(Debug, Deserialize)]
struct EmbeddingResponse {
    data: Vec<EmbeddingItem>,
}

#[derive(Debug, Deserialize)]
struct RerankItem {
    index: usize,
    relevance_score: f32,
}

#[derive(Debug, Deserialize)]
struct RerankResponse {
    results: Vec<RerankItem>,
}

fn client() -> Result<&'static reqwest::Client, String> {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    if let Some(client) = CLIENT.get() {
        return Ok(client);
    }
    let built = reqwest::Client::builder()
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|error| error.to_string())?;
    let _ = CLIENT.set(built);
    CLIENT.get().ok_or_else(|| "无法初始化检索 API 客户端".to_string())
}

fn endpoint(base: &str, path: &str) -> String {
    let base = base.trim().trim_end_matches('/');
    if base.ends_with(path) {
        return base.to_string();
    }
    if base.ends_with("/v1") {
        format!("{base}{path}")
    } else {
        format!("{base}/v1{path}")
    }
}

fn short_error(status: reqwest::StatusCode, body: &str) -> String {
    let body = body.replace(['\n', '\r'], " ");
    let body = if body.chars().count() > 240 {
        format!("{}…", body.chars().take(240).collect::<String>())
    } else {
        body
    };
    format!("检索 API 返回 {status}：{body}")
}

pub async fn embed_texts(
    config: &RetrievalApiConfig,
    texts: &[String],
    token: &CancellationToken,
) -> Result<Vec<Vec<f32>>, String> {
    if texts.is_empty() {
        return Ok(Vec::new());
    }
    let url = endpoint(&config.base_url, "/embeddings");
    let body = json!({
        "model": config.embedding_model,
        "input": texts,
    });
    let request = client()?
        .post(url)
        .header(CONTENT_TYPE, "application/json")
        .header(AUTHORIZATION, format!("Bearer {}", config.api_key.trim()))
        .json(&body)
        .send();
    let response = tokio::select! {
        _ = token.cancelled() => return Err("已取消".into()),
        result = request => result.map_err(|error| format!("检索 API 连接失败：{error}"))?,
    };
    let status = response.status();
    let raw = response.text().await.map_err(|error| error.to_string())?;
    if !status.is_success() {
        return Err(short_error(status, &raw));
    }
    let mut parsed: EmbeddingResponse =
        serde_json::from_str(&raw).map_err(|error| format!("检索 API 返回格式错误：{error}"))?;
    parsed.data.sort_by_key(|item| item.index);
    if parsed.data.len() != texts.len() {
        return Err(format!(
            "检索 API 返回了 {} 条向量，期望 {} 条",
            parsed.data.len(),
            texts.len()
        ));
    }
    if parsed.data.iter().any(|item| item.embedding.is_empty()) {
        return Err("检索 API 返回了空向量".into());
    }
    Ok(parsed.data.into_iter().map(|item| item.embedding).collect())
}

pub async fn rerank(
    config: &RetrievalApiConfig,
    query: &str,
    documents: &[String],
    token: &CancellationToken,
) -> Result<Vec<(usize, f32)>, String> {
    if documents.is_empty() {
        return Ok(Vec::new());
    }
    let url = endpoint(&config.base_url, "/rerank");
    let body = json!({
        "model": config.rerank_model,
        "query": query,
        "documents": documents,
        "top_n": documents.len(),
        "return_documents": false,
    });
    let request = client()?
        .post(url)
        .header(CONTENT_TYPE, "application/json")
        .header(AUTHORIZATION, format!("Bearer {}", config.api_key.trim()))
        .json(&body)
        .send();
    let response = tokio::select! {
        _ = token.cancelled() => return Err("已取消".into()),
        result = request => result.map_err(|error| format!("重排 API 连接失败：{error}"))?,
    };
    let status = response.status();
    let raw = response.text().await.map_err(|error| error.to_string())?;
    if !status.is_success() {
        return Err(short_error(status, &raw));
    }
    let parsed: RerankResponse =
        serde_json::from_str(&raw).map_err(|error| format!("重排 API 返回格式错误：{error}"))?;
    let mut results: Vec<(usize, f32)> = parsed
        .results
        .into_iter()
        .filter(|item| item.index < documents.len())
        .map(|item| (item.index, item.relevance_score))
        .collect();
    results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    if results.is_empty() {
        return Err("重排 API 没有返回可用结果".into());
    }
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::{embed_texts, endpoint, rerank, RetrievalApiConfig};
    use axum::extract::Json;
    use axum::routing::post;
    use axum::Router;
    use serde_json::{json, Value};
    use tokio_util::sync::CancellationToken;

    #[test]
    fn endpoints_accept_base_or_full_url() {
        assert_eq!(
            endpoint("https://api.siliconflow.cn/v1", "/embeddings"),
            "https://api.siliconflow.cn/v1/embeddings"
        );
        assert_eq!(
            endpoint("https://api.siliconflow.cn", "/rerank"),
            "https://api.siliconflow.cn/v1/rerank"
        );
        assert_eq!(
            endpoint("https://api.siliconflow.cn/v1/embeddings", "/embeddings"),
            "https://api.siliconflow.cn/v1/embeddings"
        );
    }

    async fn embeddings(Json(body): Json<Value>) -> Json<Value> {
        let inputs = body["input"].as_array().cloned().unwrap_or_default();
        let data: Vec<Value> = inputs
            .iter()
            .enumerate()
            .map(|(index, _)| {
                json!({
                    "object": "embedding",
                    "index": index,
                    "embedding": [1.0, index as f32],
                })
            })
            .collect();
        Json(json!({ "object": "list", "data": data, "usage": { "prompt_tokens": 2 } }))
    }

    async fn rerank_handler(Json(body): Json<Value>) -> Json<Value> {
        assert_eq!(body["model"], "test-reranker");
        assert_eq!(body["query"], "测试");
        let docs = body["documents"].as_array().cloned().unwrap_or_default();
        assert_eq!(docs.len(), 2);
        Json(json!({
            "id": "test",
            "results": [
                { "index": 1, "relevance_score": 0.9 },
                { "index": 0, "relevance_score": 0.2 }
            ],
            "tokens": { "input_tokens": 4, "output_tokens": 0 }
        }))
    }

    #[tokio::test]
    async fn embeddings_and_rerank_use_http_contract() {
        let app = Router::new()
            .route("/v1/embeddings", post(embeddings))
            .route("/v1/rerank", post(rerank_handler));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        let config = RetrievalApiConfig {
            base_url: format!("http://{address}/v1"),
            api_key: "test-key".into(),
            embedding_model: "test-embedding".into(),
            rerank_model: "test-reranker".into(),
        };
        let token = CancellationToken::new();
        let vectors = embed_texts(
            &config,
            &["第一段".into(), "第二段".into()],
            &token,
        )
        .await
        .unwrap();
        assert_eq!(vectors.len(), 2);
        assert_eq!(vectors[1], vec![1.0, 1.0]);

        let ranked = rerank(
            &config,
            "测试",
            &["第一段".into(), "第二段".into()],
            &token,
        )
        .await
        .unwrap();
        assert_eq!(ranked[0].0, 1);
        assert!(ranked[0].1 > ranked[1].1);
    }
}
