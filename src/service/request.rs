// use crate::AppEvent;

use reqwest::{Client, header::{HeaderMap, HeaderName, HeaderValue}};
use anyhow::{Result};
use serde_json::Value;
use crate::elements::{request_tab::Methods, response_tab::{Metadata, Response}};
use std::{collections::HashMap, fmt::Write, str::FromStr};
pub struct Request;

impl Request {
    pub async fn make_request(
        url: String,
        headers: HeaderMap,
        body: serde_json::Value,
        method: Methods,
        client: Client
    ) -> Result<Response> {

    
        // Делаем запрос, исходя из текущего метода:
        match method {
           Methods::GET => {
               return Request::get_request(url, headers, client).await;
           } 
           Methods::POST => {
               return Request::post_request(url, headers, body, client).await;
           }

           Methods::PUT => {
              return Request::put_request(url, headers, body, client).await;
           }
           Methods::DELETE => {
              return Request::delete_request(url, headers, body, client).await;
           }
        }
        
    }


    // -- Преобразование заголовков из JSON-строки в тип HeaderMap: --
    pub fn header_convert(raw_headers: String) -> Result<HeaderMap>{
        let raw_headers = raw_headers.trim();
        let pairs: HashMap<String, String> = serde_json::from_str(raw_headers)?;
        let mut headers = HeaderMap::new();
        for (name, value) in pairs {
           headers.insert(HeaderName::try_from(name)?, HeaderValue::try_from(value)?);
        }
       Ok(headers) 
    }

    
    // -- Для преобразования из body строки в JSON -- 
    pub fn body_convert(raw_body: String) -> Result<Option<serde_json::Value>> {
        let trimmed = raw_body.trim();
        if trimmed.is_empty() {
            return Ok(None);
        }
        Ok(Some(serde_json::from_str::<serde_json::Value>(trimmed)?))
    }

    
    // -- МЕТОДЫ ДЛЯ ЗАПРСОВ --
    
    pub async fn get_request(url: String, headers: HeaderMap, client: Client) 
    -> Result<Response> {

        let mut req = client.get(url); 

        if !headers.is_empty() {
            req = req.headers(headers)
        }
        
        let response_server = req.send().await?;
            

        let headers_response = response_server.headers();
        let mut headers_str = String::new();
        for (key, value) in headers_response.iter() {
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


    pub async fn post_request(url: String, headers: HeaderMap, body: serde_json::Value, client: Client)
   -> Result<Response> {
        
        let response_server = client.post(url)
            .headers(headers) 
            .json(&body)
            .send() 
            .await?;
            

        let headers_response = response_server.headers();
        let mut headers_str = String::new();
        for (key, value) in headers_response.iter() {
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

    
    pub async fn put_request(url: String, headers: HeaderMap, body: serde_json::Value, client: Client)
   -> Result<Response> {
        
        let response_server = client.put(url)
            .headers(headers) 
            .send() 
            .await?;
            

        let headers_response = response_server.headers();
        let mut headers_str = String::new();
        for (key, value) in headers_response.iter() {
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

    pub async fn delete_request(url: String, headers: HeaderMap, body: serde_json::Value, client: Client)
   -> Result<Response> {
        
        let response_server = client.delete(url)
            .headers(headers) 
            .send() 
            .await?;
            

        let headers_response = response_server.headers();
        let mut headers_str = String::new();
        for (key, value) in headers_response.iter() {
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
}
