//! 本项目由 fileterm 二开而来。
use super::*;

pub(super) struct GistClient {
    client: Client,
    token: String,
    base: String,
}
impl GistClient {
    pub(super) fn new(config: &Config) -> Result<Self, AppError> {
        let token = config
            .token
            .clone()
            .filter(|value| !value.is_empty())
            .ok_or_else(|| error("请先保存具有 gist 权限的 GitHub Token"))?;
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .redirect(reqwest::redirect::Policy::none())
            .user_agent("Kimi-Terminal-Gist-Sync")
            .build()
            .map_err(|e| error(e.to_string()))?;
        Ok(Self {
            client,
            token,
            base: "https://api.github.com".into(),
        })
    }

    pub(super) async fn request(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> Result<Value, AppError> {
        let mut request = self
            .client
            .request(method, format!("{}{path}", self.base))
            .bearer_auth(&self.token)
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28");
        if let Some(body) = body {
            request = request.json(&body);
        }
        let response = request
            .send()
            .await
            .map_err(|e| error(format!("GitHub 请求失败: {}", e.without_url())))?;
        if !response.status().is_success() {
            return Err(error(format!("GitHub HTTP {}：请检查 Token 的 gist 权限、Gist ID 和访问频率 / Check token permissions, ID and rate limit", response.status().as_u16())));
        }
        let bytes = webdav::read_bounded_bundle(response, MAX_BYTES * 2, "GitHub Gist").await?;
        serde_json::from_slice(&bytes).map_err(|_| error("GitHub 返回的 JSON 无效"))
    }

    pub(super) async fn get(&self, id: &str) -> Result<Value, AppError> {
        self.request(Method::GET, &format!("/gists/{}", normalize_id(id)?), None)
            .await
    }

    pub(super) async fn upload(&self, id: &str, content: &str) -> Result<Value, AppError> {
        let body = json!({"description":"Kimi Terminal encrypted configuration", "files":{FILE_NAME:{"content":content}}});
        if id.is_empty() {
            let mut body = body;
            body["public"] = json!(false);
            self.request(Method::POST, "/gists", Some(body)).await
        } else {
            let existing = self.get(id).await?;
            if existing.get("public").and_then(Value::as_bool) != Some(false) {
                return Err(error("请选择 Secret Gist；不向公开 Gist 上传配置"));
            }
            self.request(
                Method::PATCH,
                &format!("/gists/{}", normalize_id(id)?),
                Some(body),
            )
            .await
        }
    }

    pub(super) async fn download(&self, id: &str) -> Result<Vec<u8>, AppError> {
        let gist = self.get(id).await?;
        let file = gist
            .get("files")
            .and_then(|files| files.get(FILE_NAME))
            .ok_or_else(|| error("此 Gist 不包含 Kimi Terminal 配置文件"))?;
        if file.get("truncated").and_then(Value::as_bool) == Some(true) {
            let url = validated_raw_url(
                file.get("raw_url")
                    .and_then(Value::as_str)
                    .unwrap_or_default(),
            )?;
            // Raw content is a separate origin. Never forward the GitHub Token.
            let response = self
                .client
                .get(url)
                .send()
                .await
                .map_err(|e| error(e.without_url().to_string()))?;
            if !response.status().is_success() {
                return Err(error(format!(
                    "Gist 原始文件下载失败: {}",
                    response.status().as_u16()
                )));
            }
            return webdav::read_bounded_bundle(response, MAX_BYTES, "GitHub Gist").await;
        }
        let content = file
            .get("content")
            .and_then(Value::as_str)
            .ok_or_else(|| error("Gist 文件内容为空"))?;
        if content.len() > MAX_BYTES {
            return Err(error("Gist 配置包超过 8 MB 限制"));
        }
        Ok(content.as_bytes().to_vec())
    }
}

pub(super) fn validated_raw_url(value: &str) -> Result<url::Url, AppError> {
    let url = url::Url::parse(value).map_err(|_| error("Gist 原始文件地址无效"))?;
    if url.scheme() != "https"
        || url.host_str() != Some("gist.githubusercontent.com")
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
    {
        return Err(error("Gist 原始文件必须来自 gist.githubusercontent.com"));
    }
    Ok(url)
}

#[cfg(test)]
impl GistClient {
    pub(super) fn test(base: String) -> Self {
        Self {
            client: Client::builder()
                .no_proxy()
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .unwrap(),
            token: "test-token".into(),
            base,
        }
    }
}
