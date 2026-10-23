// use crate::AppEvent;

use crate::elements::response_tab::{Metadata, Response};
use std::fmt::Write;
pub struct Request;

impl Request {
    pub async fn make_request(
        url: String,
    ) -> Result<Response, Box<dyn std::error::Error + Send + Sync>> {
        let response_server = reqwest::get(url).await?;

        let metadata = Metadata {
            code: response_server.status().as_u16(),
            duration: std::time::Duration::from_secs(1),
            size: 10,
        };

        let headers = response_server.headers();
        let mut headers_str = String::new();
        for (key, value) in headers.iter() {
            if let Ok(val_str) = value.to_str() {
                let _ = writeln!(headers_str, "{}: {}", key, val_str);
            }
        }

        // response_server.text().await? тоже может вернуть ошибку, 
        // и она корректно пробросится наверх.
        let response = Response { 
            Metadata: metadata, 
            body: response_server.text().await?, 
            headers: headers_str,
        };
        
        Ok(response)
    }
}

