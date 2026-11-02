// use crate::AppEvent;

use crate::elements::response_tab::{Metadata, Response};
use std::fmt::Write;
pub struct Request;

impl Request {
    pub async fn make_request(
        url: String,
    ) -> Result<Response, Box<dyn std::error::Error + Send + Sync>> {
        let response_server = reqwest::get(url).await?;


        let headers = response_server.headers();
        let mut headers_str = String::new();
        for (key, value) in headers.iter() {
            if let Ok(val_str) = value.to_str() {
                let _ = writeln!(headers_str, "{}: {}", key, val_str);
            }
        }

        let code = response_server.status().as_u16();
        let body =  response_server.text().await?;
        let total_size = headers_str.len() + body.len();
        
        let metadata = Metadata {
            code: code,
            duration: std::time::Duration::from_millis(0),
            size: total_size,
        };

        let response = Response { 
            Metadata: metadata, 
            body: body, 
            headers: headers_str,
        };
        
        Ok(response)
    }


    pub fn get_request(url: String){
        
    }

}
