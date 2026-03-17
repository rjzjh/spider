//! 自动登录并爬取登录后的页面 (修复版)
//! 
//! 【重要】请使用以下命令运行 (必须使用 chrome 特性，不能用 webdriver):
//! cargo run --example webdriver --features "spider/sync spider/chrome spider/chrome_intercept"

extern crate spider;

use std::time::Duration;
// 引入必要的类型
use spider::configuration::{ChromeEventTracker, WaitForIdleNetwork, WebAutomation};
use spider::features::chrome_common::RequestInterceptConfiguration;
use spider::hashbrown::HashMap;
use spider::tokio;
use spider::website::Website;

#[tokio::main]
async fn main() {
    println!("🚀 启动自动化爬虫...");

    // 1. 定义自动化脚本
    let mut automation_scripts = HashMap::new();
    
    // 注意：路径匹配需要精确，确保与服务器路由一致
    let login_path = "/zh/login".to_string();
    
    println!("📝 配置登录脚本 for: {}", login_path);
    
    automation_scripts.insert(
        login_path,
        Vec::from([
            // 修改点 1: 尝试使用 Script 变体，如果编译报错说没有 Script，请改回 Evaluate
            // 在某些版本中是 Evaluate(String), 有些是 Script(String)
            // 如果下面的 Script 报错，请尝试改成 WebAutomation::Evaluate(...)
            WebAutomation::Script(
                r#"document.querySelector('input[name="username"]').value = 'admin';"#.into(),
            ),
            WebAutomation::Script(
                r#"document.querySelector('input[name="password"]').value = '123456';"#.into(),
            ),
            // 点击操作
            WebAutomation::Click("#submitbut2".into()),
            // 等待跳转
            WebAutomation::Wait(3000), 
        ]),
    );

    // 2. 设置 Chrome 事件追踪器
    let mut tracker = ChromeEventTracker::new(true, true);
    tracker.automation = true;

    // 3. 构建 Website 对象
    let start_url = "http://localhost:8081";
    let mut website: Website = Website::new(start_url)
        .with_chrome_intercept(RequestInterceptConfiguration::new(true))
        .with_wait_for_idle_network(Some(WaitForIdleNetwork::new(Some(Duration::from_secs(30)))))
        .with_limit(10)
        .with_event_tracker(Some(tracker))
        .with_automation_scripts(Some(automation_scripts))
        .build()
        .unwrap();

    // 🔥 关键修复：手动添加起始链接，防止队列为空
    website.add_link(format!("{}/zh/login", start_url));
    println!("✅ 已强制添加登录页到队列");

    // 4. 订阅爬取结果
    let mut rx = website.subscribe(16).unwrap();
    
    let handle = tokio::spawn(async move {
        let mut count = 0;
        while let Ok(page) = rx.recv().await {
            count += 1;
            let url = page.get_url();
            println!("\n🕸️ [Page {}] Crawled: {}", count, url);
            
            let html = page.get_html();
            
            // 简单的内容验证
            if html.contains("欢迎") || html.contains("dashboard") || html.contains("logout") || html.contains("admin") {
                println!("   -> ✅ 检测到登录状态！");
            } else {
                println!("   -> ℹ️ 页面内容长度: {} bytes", html.len());
            }
            
            if let Some(title) = extract_title_from_html(&html) {
                println!("   -> 📄 Title: {}", title);
            }
        }
        println!("\n📉 接收通道关闭，共接收 {} 个页面。", count);
    });

    // 5. 开始爬取
    println!("⏳ 开始执行 crawl (包含自动化登录)...");
    let start = tokio::time::Instant::now();
    website.crawl().await;
    let duration = start.elapsed();

    // 等待打印任务完成
    let _ = handle.await;

    // 6. 输出结果
    let links = website.get_all_links_visited().await;
    println!("\n=== 📊 爬取完成统计 ===");
    println!("总访问链接数: {}", links.len());
    println!("耗时: {:?}", duration);

    if links.is_empty() {
        println!("⚠️ 警告: 结果为空。可能原因:");
        println!("   1. Chrome 启动失败 (请检查是否安装了 Chrome/Chromium)。");
        println!("   2. 自动化脚本选择器不匹配 (检查 username/password/submitbut2)。");
        println!("   3. 目标网站 localhost:8081 未运行。");
    } else {
        println!("\n访问过的链接列表:");
        for link in links.iter() {
            println!("- {}", link.as_ref());
        }
    }
}

// 辅助函数：从 HTML 中提取标题
fn extract_title_from_html(html: &str) -> Option<String> {
    const TITLE_START: &str = "<title>";
    const TITLE_END: &str = "</title>";

    if let Some(start) = html.find(TITLE_START) {
        let after_start = &html[start + TITLE_START.len()..];
        if let Some(end) = after_start.find(TITLE_END) {
            return Some(after_start[..end].trim().to_string());
        }
    }
    None
}