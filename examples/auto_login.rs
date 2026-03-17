//! 自动登录并爬取 (Chrome CDP 模式)
//! 
//! 【运行命令】:
//! cargo run --example auto_login --features "spider/sync spider/chrome spider/chrome_intercept"

extern crate spider;

use std::time::Duration;
use spider::configuration::{ChromeEventTracker, WaitForIdleNetwork, WebAutomation};
use spider::features::chrome_common::RequestInterceptConfiguration;
use spider::hashbrown::HashMap;
use spider::tokio;
use spider::website::Website;

#[tokio::main]
async fn main() {
    println!("🚀 [Chrome CDP Mode] 启动自动化爬虫...");

    // 1. 定义自动化脚本
    let mut automation_scripts = HashMap::new();
    let login_path = "/zh/login".to_string();
    
    println!("📝 配置登录脚本 for: {}", login_path);
    
    automation_scripts.insert(
        login_path,
        Vec::from([
            // 填写用户名
            WebAutomation::Script(
                r#"document.querySelector('input[name="username"]').value = 'admin';"#.into(),
            ),
            // 填写密码
            WebAutomation::Script(
                r#"document.querySelector('input[name="password"]').value = '123456';"#.into(),
            ),
            // 点击登录
            WebAutomation::Click("#submitbut2".into()),
            // 等待
            WebAutomation::Wait(3000), 
        ]),
    );

    // 2. 设置追踪器
    let mut tracker = ChromeEventTracker::new(true, true);
    tracker.automation = true;

    // 3. 构建 Website
    let start_url = "http://localhost:8081";
    let mut website: Website = Website::new(start_url)
        .with_chrome_intercept(RequestInterceptConfiguration::new(true))
        .with_wait_for_idle_network(Some(WaitForIdleNetwork::new(Some(Duration::from_secs(30)))))
        .with_limit(10)
        .with_event_tracker(Some(tracker))
        .with_automation_scripts(Some(automation_scripts))
        .build()
        .unwrap();

    // 🔥 关键：强制添加登录页到队列，确保脚本触发
    let login_url = format!("{}/zh/login", start_url);
    website.add_link(login_url.clone());
    println!("✅ 已强制添加链接: {}", login_url);

    // 4. 订阅结果
    let mut rx = website.subscribe(16).unwrap();
    
    let handle = tokio::spawn(async move {
        let mut count = 0;
        while let Ok(page) = rx.recv().await {
            count += 1;
            let url = page.get_url();
            println!("\n🕸️ [Page {}] {}", count, url);
            
            let html = page.get_html();
            if html.contains("欢迎") || html.contains("dashboard") || html.contains("logout") {
                println!("   -> ✅ 检测到登录状态!");
            }
            
            if let Some(title) = extract_title(&html) {
                println!("   -> 📄 Title: {}", title);
            }
        }
        println!("\n📉 接收结束，共 {} 页。", count);
    });

    // 5. 执行
    println!("⏳ 开始爬取 (含自动化登录)...");
    let start = tokio::time::Instant::now();
    website.crawl().await;
    let _ = handle.await;
    
    let links = website.get_all_links_visited().await;
    println!("\n=== 完成 ===");
    println!("总数: {}", links.len());
    println!("耗时: {:?}", start.elapsed());
}

fn extract_title(html: &str) -> Option<String> {
    if let Some(s) = html.find("<title>") {
        if let Some(e) = html[s..].find("</title>") {
            return Some(html[s+7..s+e].trim().to_string());
        }
    }
    None
}