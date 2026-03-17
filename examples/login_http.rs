//! HTTP 模式登录示例 - 使用 reqwest 登录后爬取
//! 
//! 目标: http://localhost:8081/login
//! 用户名: admin
//! 密码: 123456
//! 
//! 【运行命令】:
//! cargo run --example login_http --features "spider/sync"

extern crate spider;

use regex::Regex;
use reqwest::{Client, redirect::Policy};
use scraper::{Html, Selector};
use spider::tokio;
use std::collections::HashMap;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🚀 启动 HTTP 登录爬虫...");
    println!("🎯 目标: http://localhost:8081/login");
    println!("👤 用户名: admin");

    let client = Client::builder()
        .redirect(Policy::none())
        .cookie_store(true)
        .build()?;

    let login_page_url = "http://localhost:8081/login";
    
    println!("\n📥 步骤1: 获取登录页面...");
    let resp = client.get(login_page_url).send().await?;
    let login_html = resp.text().await?;
    
    let form_data_token = extract_formdata_token(&login_html);
    match &form_data_token {
        Some(token) => println!("   ✅ 找到 t:formdata token (长度: {})", token.len()),
        None => {
            println!("   ❌ 未找到 t:formdata token");
            return Err("无法获取表单token".into());
        }
    }

    let mut form_params = HashMap::new();
    form_params.insert("userName", "admin".to_string());
    form_params.insert("pwd", "123456".to_string());
    if let Some(token) = &form_data_token {
        form_params.insert("t:formdata", token.clone());
    }
    form_params.insert("submitbut2", "".to_string());

    println!("\n📤 步骤2: 提交登录表单...");
    let login_resp = client
        .post("http://localhost:8081/zh/login.form")
        .form(&form_params)
        .send().await?;
    
    println!("   状态码: {}", login_resp.status());
    let login_result_html = login_resp.text().await?;

    let login_success = !login_result_html.contains("Application Exception") 
        && (login_result_html.contains("logout") 
            || login_result_html.contains("退出")
            || login_result_html.contains("Dashboard")
            || login_result_html.contains("任务管理"));
    
    println!("\n📥 步骤3: 获取登录后首页...");
    let home_resp = client.get("http://localhost:8081/").send().await?;
    let home_html = home_resp.text().await?;
    
    println!("   页面大小: {} bytes", home_html.len());

    println!("\n📄 首页内容分析:");
    let document = Html::parse_document(&home_html);
    
    if let Ok(title_selector) = Selector::parse("title") {
        if let Some(title) = document.select(&title_selector).next() {
            let title_text = title.text().collect::<String>();
            println!("   标题: {}", title_text);
        }
    }

    let final_success = home_html.contains("logout") 
        || home_html.contains("退出") 
        || home_html.contains("admin")
        || home_html.contains("Dashboard")
        || home_html.contains("任务管理")
        || login_success;
    
    println!("\n=== 登录结果 ===");
    if final_success {
        println!("✅ 登录成功!");
    } else {
        println!("❌ 登录可能失败");
    }

    println!("\n首页关键内容:");
    if home_html.contains("任务管理") {
        println!("   - 发现: 任务管理");
    }
    if home_html.contains("logout") || home_html.contains("退出") {
        println!("   - 发现: 退出/登出按钮");
    }
    if home_html.contains("Dashboard") {
        println!("   - 发现: Dashboard");
    }

    println!("\n首页 HTML 预览 (前 1500 字符):");
    println!("{}", &home_html.chars().take(1500).collect::<String>());

    println!("\n=== 完成 ===");
    Ok(())
}

fn extract_formdata_token(html: &str) -> Option<String> {
    let re = Regex::new(r#"value="([^"]+)"\s*name="t:formdata""#).ok()?;
    if let Some(caps) = re.captures(html) {
        return Some(caps[1].to_string());
    }
    let re2 = Regex::new(r#"name="t:formdata"[^>]*value="([^"]+)""#).ok()?;
    let caps = re2.captures(html)?;
    Some(caps[1].to_string())
}
