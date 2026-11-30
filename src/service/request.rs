// use crate::AppEvent;

use reqwest::{Client, header::{HeaderMap, HeaderName, HeaderValue}};
use anyhow::{Result};
use serde_json::Value;
use crate::elements::{request_tab::Methods, response_tab::{Metadata, Response}};
use std::{collections::HashMap, fmt::Write, str::FromStr, time::Instant};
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
    pub fn header_convert(raw_headers: String) -> Result<Option<HeaderMap>>{
        let raw_headers = raw_headers.trim();
        if raw_headers.is_empty() {
            return Ok(None);
        } 
        let pairs: HashMap<String, String> = serde_json::from_str(raw_headers)?;
        let mut headers = HeaderMap::new();
        for (name, value) in pairs {
           headers.insert(HeaderName::try_from(name)?, HeaderValue::try_from(value)?);
        }
       Ok(Some(headers)) 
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
        
        let start_req = Instant::now();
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
            duration: start_req.elapsed(),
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
        
       let mut req = client.post(url);
       if !headers.is_empty() {
           req = req.headers(headers)
       }

       if !body.is_null() {
           req = req.json(&body);
       }
       
       let start_req = Instant::now();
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
            duration: start_req.elapsed(),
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
       
       let mut req = client.put(url);
        
        if !headers.is_empty() {
            req = req.headers(headers);
        }

        if !body.is_null() {
            req = req.json(&body);
        }
        
        let start_req = Instant::now();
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
            duration: start_req.elapsed(),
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
        
       let mut req = client.delete(url);
        if !headers.is_empty() {
            req = req.headers(headers);
        }

        let start_req = Instant::now();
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
            duration: start_req.elapsed(),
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

#[cfg(test)]
mod tests{

use super::*; 

   #[test]
   fn test_headers_convert_check_empty() {
       let empty_string = String::from("");

       let result = Request::header_convert(empty_string).expect("Header вернул ошибку!");
       assert_eq!(result, None);
   }

   
   #[test]
   fn test_headers_convert_value() {
       let text = String::from("test-text");
       let result = Request::header_convert(text);
       assert!(result.is_err())
   }
   
   #[test]
    fn header_convert_returns_headers() {
        let raw = r#"{
            "Content-Type": "application/json",
            "Authorization": "Bearer token"
        }"#;

        let result = Request::header_convert(raw.to_owned())
            .expect("Ожидался успешный результат")
            .expect("Ожидался HeaderMap");

        assert_eq!(
            result.get("content-type").unwrap().to_str().unwrap(),
            "application/json"
        );

        assert_eq!(
            result.get("authorization").unwrap().to_str().unwrap(),
            "Bearer token"
        );

        assert_eq!(result.len(), 2);
    }
}
