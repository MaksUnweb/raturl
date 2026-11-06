// use crate::AppEvent;

use reqwest::{Client, header::{HeaderMap, HeaderName, HeaderValue}};
use anyhow::{Result};
use serde_json::Value;
use crate::elements::{request_tab::Methods, response_tab::{Metadata, Response}};
use std::{fmt::Write, str::FromStr};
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

    // -- Для преобразования из строки в тип HeaderMap: --
    pub fn headers_converting(input_headers: String) -> HeaderMap {
       let mut output: HeaderMap = HeaderMap::new();

       for line in input_headers.lines() {
           if let Some((k, v)) = line.split_once(':') {
               let k = k.trim();
               let v = v.trim();

               if let (Ok(name), Ok(value)) = (HeaderName::from_str(k), HeaderValue::from_str(v)) {
                   output.insert(name, value);
               }
           }
       }
       
       output
    }

    // -- Для преобразования из body строки в JSON -- 
    pub fn body_convert(raw_body: String) -> Result<serde_json::Value> {
        let body: Value = serde_json::from_str(&raw_body.trim())?;
        return Ok(body)
    }

    // -- МЕТОДЫ ДЛЯ ЗАПРСОВ --
    
    pub async fn get_request(url: String, headers: HeaderMap, client: Client) 
    -> Result<Response> {

        let response_server = client.get(url)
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
